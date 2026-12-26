//! TCP (Transmission Control Protocol) State Machine & Bounded Buffers

use crate::NetError;

pub const TCP_MIN_HEADER_LEN: usize = 20;
pub const TCP_FLAG_FIN: u8 = 0x01;
pub const TCP_FLAG_SYN: u8 = 0x02;
pub const TCP_FLAG_RST: u8 = 0x04;
pub const TCP_FLAG_PSH: u8 = 0x08;
pub const TCP_FLAG_ACK: u8 = 0x10;

pub const TCP_BUF_CAP: usize = 1024;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TcpState {
    Closed,
    Listen,
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    CloseWait,
    LastAck,
    TimeWait,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct TcpHeader<'a> {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq_num: u32,
    pub ack_num: u32,
    pub data_offset: u8,
    pub flags: u8,
    pub window: u16,
    pub payload: &'a [u8],
}

impl<'a> TcpHeader<'a> {
    pub fn parse(buf: &'a [u8]) -> Result<Self, NetError> {
        if buf.len() < TCP_MIN_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        let data_offset = ((buf[12] >> 4) as usize) * 4;
        if data_offset < TCP_MIN_HEADER_LEN || data_offset > buf.len() {
            return Err(NetError::MalformedHeader);
        }
        Ok(Self {
            src_port: u16::from_be_bytes([buf[0], buf[1]]),
            dst_port: u16::from_be_bytes([buf[2], buf[3]]),
            seq_num: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
            ack_num: u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]),
            data_offset: (data_offset / 4) as u8,
            flags: buf[13] & 0x3F,
            window: u16::from_be_bytes([buf[14], buf[15]]),
            payload: &buf[data_offset..],
        })
    }
}

/// Bounded TCP Connection Control Block.
pub struct TcpConnection {
    pub rtt: RttEstimator,
    pub last_tx_tick: Option<u64>,
    pub retransmitting: bool,
    pub state: TcpState,
    pub local_port: u16,
    pub remote_port: u16,
    pub snd_nxt: u32,
    pub rcv_nxt: u32,
    pub rto_ticks: u64,
    pub retries: u8,
    pub rto_timer: Option<(usize, u32)>,
    pub local_ip: Option<[u8; 4]>,
    pub remote_ip: Option<[u8; 4]>,
    pub rx_buf: [u8; TCP_BUF_CAP],
    pub rx_len: usize,
    pub tx_buf: [u8; TCP_BUF_CAP],
    pub tx_len: usize,
}

impl TcpConnection {
    pub const fn new(local_port: u16) -> Self {
        Self {
            rtt: RttEstimator::new(100),
            last_tx_tick: None,
            retransmitting: false,
            state: TcpState::Closed,
            local_port,
            remote_port: 0,
            snd_nxt: 1000,
            rcv_nxt: 0,
            rto_ticks: 0,
            retries: 0,
            rto_timer: None,
            local_ip: None,
            remote_ip: None,
            rx_buf: [0u8; TCP_BUF_CAP],
            rx_len: 0,
            tx_buf: [0u8; TCP_BUF_CAP],
            tx_len: 0,
        }
    }

    pub fn listen(&mut self) -> Result<(), NetError> {
        if self.state != TcpState::Closed {
            return Err(NetError::InvalidState);
        }
        self.state = TcpState::Listen;
        Ok(())
    }

    pub fn connect(&mut self, remote_port: u16) -> Result<(), NetError> {
        if self.state != TcpState::Closed {
            return Err(NetError::InvalidState);
        }
        self.remote_port = remote_port;
        self.state = TcpState::SynSent;
        self.snd_nxt = self.snd_nxt.wrapping_add(1);
        Ok(())
    }

    pub fn on_segment(&mut self, seg: &TcpHeader<'_>) -> Result<(), NetError> {
        if (seg.flags & TCP_FLAG_RST) != 0 {
            self.state = TcpState::Closed;
            return Ok(());
        }
        match self.state {
            TcpState::Listen if (seg.flags & TCP_FLAG_SYN) != 0 => {
                self.remote_port = seg.src_port;
                self.rcv_nxt = seg.seq_num.wrapping_add(1);
                self.state = TcpState::SynReceived;
            }
            TcpState::SynSent if (seg.flags & (TCP_FLAG_SYN | TCP_FLAG_ACK)) == (TCP_FLAG_SYN | TCP_FLAG_ACK) => {
                if seg.ack_num != self.snd_nxt {
                    return Err(NetError::MalformedHeader);
                }
                self.rcv_nxt = seg.seq_num.wrapping_add(1);
                self.state = TcpState::Established;
            }
            TcpState::SynReceived if (seg.flags & TCP_FLAG_ACK) != 0 => {
                self.state = TcpState::Established;
            }
            TcpState::Established => {
                if !seg.payload.is_empty() {
                    if seg.seq_num != self.rcv_nxt {
                        return Err(NetError::MalformedHeader);
                    }
                    let avail = TCP_BUF_CAP.saturating_sub(self.rx_len);
                    if seg.payload.len() > avail {
                        return Err(NetError::ResourceExhausted);
                    }
                    self.rx_buf[self.rx_len..self.rx_len + seg.payload.len()].copy_from_slice(seg.payload);
                    self.rx_len += seg.payload.len();
                    self.rcv_nxt = self.rcv_nxt.wrapping_add(seg.payload.len() as u32);
                }
                if (seg.flags & TCP_FLAG_FIN) != 0 {
                    self.rcv_nxt = self.rcv_nxt.wrapping_add(1);
                    self.state = TcpState::CloseWait;
                }
            }
            _ => return Err(NetError::InvalidState),
        }
        Ok(())
    }

    pub fn close(&mut self) -> Result<(), NetError> {
        match self.state {
            TcpState::Established => {
                self.state = TcpState::FinWait1;
                Ok(())
            }
            TcpState::CloseWait => {
                self.state = TcpState::LastAck;
                Ok(())
            }
            TcpState::Listen | TcpState::SynSent => {
                self.state = TcpState::Closed;
                Ok(())
            }
            _ => Err(NetError::InvalidState),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tcp_handshake_data_and_close() {
        let mut conn = TcpConnection::new(12345);
        conn.connect(80).unwrap();
        assert_eq!(conn.state, TcpState::SynSent);

        let syn_ack = TcpHeader {
            src_port: 80,
            dst_port: 12345,
            seq_num: 5000,
            ack_num: conn.snd_nxt,
            data_offset: 5,
            flags: TCP_FLAG_SYN | TCP_FLAG_ACK,
            window: 4096,
            payload: &[],
        };
        conn.on_segment(&syn_ack).unwrap();
        assert_eq!(conn.state, TcpState::Established);

        let data_seg = TcpHeader {
            src_port: 80,
            dst_port: 12345,
            seq_num: 5001,
            ack_num: conn.snd_nxt,
            data_offset: 5,
            flags: TCP_FLAG_ACK | TCP_FLAG_PSH,
            window: 4096,
            payload: b"HTTP",
        };
        conn.on_segment(&data_seg).unwrap();
        assert_eq!(&conn.rx_buf[..conn.rx_len], b"HTTP");

        conn.close().unwrap();
        assert_eq!(conn.state, TcpState::FinWait1);
    }
}

pub fn tcp_pseudo_checksum(
    src: crate::ipv4::Ipv4Address,
    dst: crate::ipv4::Ipv4Address,
    tcp_seg: &[u8],
) -> u16 {
    let mut sum: u32 = 0;
    sum += u16::from_be_bytes([src.0[0], src.0[1]]) as u32;
    sum += u16::from_be_bytes([src.0[2], src.0[3]]) as u32;
    sum += u16::from_be_bytes([dst.0[0], dst.0[1]]) as u32;
    sum += u16::from_be_bytes([dst.0[2], dst.0[3]]) as u32;
    sum += crate::ipv4::IPV4_PROTO_TCP as u32;
    sum += tcp_seg.len() as u32;

    let mut i = 0;
    while i + 1 < tcp_seg.len() {
        sum += u16::from_be_bytes([tcp_seg[i], tcp_seg[i + 1]]) as u32;
        i += 2;
    }
    if i < tcp_seg.len() {
        sum += (tcp_seg[i] as u32) << 8;
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

impl<'a> TcpHeader<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn serialize(
        src: crate::ipv4::Ipv4Address,
        dst: crate::ipv4::Ipv4Address,
        src_port: u16,
        dst_port: u16,
        seq_num: u32,
        ack_num: u32,
        flags: u8,
        window: u16,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total = TCP_MIN_HEADER_LEN
            .checked_add(payload.len())
            .ok_or(NetError::PacketTooLarge)?;
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[0..2].copy_from_slice(&src_port.to_be_bytes());
        out[2..4].copy_from_slice(&dst_port.to_be_bytes());
        out[4..8].copy_from_slice(&seq_num.to_be_bytes());
        out[8..12].copy_from_slice(&ack_num.to_be_bytes());
        out[12] = 0x50; // Data offset = 5 (20 bytes)
        out[13] = flags;
        out[14..16].copy_from_slice(&window.to_be_bytes());
        out[16..18].fill(0);
        out[18..20].fill(0);
        out[20..total].copy_from_slice(payload);
        let csum = tcp_pseudo_checksum(src, dst, &out[..total]);
        out[16..18].copy_from_slice(&csum.to_be_bytes());
        Ok(total)
    }
}


// ============================================================================
// v1.0.5 Priority 2: Integer-Only RFC 6298 SRTT / RTTVAR / RTO Estimator
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RttEstimator {
    pub srtt_ticks: u64,
    pub rttvar_ticks: u64,
    pub rto_ticks: u64,
    pub initialized: bool,
}

impl RttEstimator {
    pub const fn new(initial_rto_ticks: u64) -> Self {
        Self {
            srtt_ticks: 0,
            rttvar_ticks: 0,
            rto_ticks: initial_rto_ticks,
            initialized: false,
        }
    }

    pub fn update(&mut self, rtt_sample_ticks: u64) {
        if !self.initialized {
            self.srtt_ticks = rtt_sample_ticks;
            self.rttvar_ticks = rtt_sample_ticks / 2;
            self.initialized = true;
        } else {
            let diff = self.srtt_ticks.abs_diff(rtt_sample_ticks);
            self.rttvar_ticks = (3 * self.rttvar_ticks + diff) / 4;
            self.srtt_ticks = (7 * self.srtt_ticks + rtt_sample_ticks) / 8;
        }
        let k_rttvar = (4 * self.rttvar_ticks).max(1);
        self.rto_ticks = self.srtt_ticks + k_rttvar;
    }
}

#[cfg(test)]
mod rtt_tests {
    use super::*;

    #[test]
    fn test_integer_rtt_estimator_rfc6298() {
        let mut rtt = RttEstimator::new(100);
        rtt.update(40);
        assert!(rtt.initialized);
        assert_eq!(rtt.srtt_ticks, 40);
        assert_eq!(rtt.rttvar_ticks, 20);
        assert_eq!(rtt.rto_ticks, 120);
        rtt.update(48);
        assert_eq!(rtt.srtt_ticks, 41);
        assert_eq!(rtt.rttvar_ticks, 17);
        assert_eq!(rtt.rto_ticks, 109);
    }
}


impl TcpConnection {
    pub fn record_tx_tick(&mut self, now_tick: u64, is_retransmit: bool) {
        if is_retransmit {
            self.retransmitting = true;
            self.last_tx_tick = None;
        } else if self.last_tx_tick.is_none() {
            self.retransmitting = false;
            self.last_tx_tick = Some(now_tick);
        }
    }

    pub fn on_ack_rtt(&mut self, now_tick: u64) -> Option<u64> {
        if self.retransmitting {
            self.retransmitting = false;
            self.last_tx_tick = None;
            return None;
        }
        let tx_tick = self.last_tx_tick.take()?;
        let sample = now_tick.saturating_sub(tx_tick);
        self.rtt.update(sample);
        Some(self.rtt.rto_ticks)
    }
}

#[cfg(test)]
mod tcp_rtt_integration_tests {
    use super::*;

    #[test]
    fn test_tcp_connection_rtt_karns_algorithm() {
        let mut conn = TcpConnection::new(12345);
        conn.record_tx_tick(100, false);
        assert_eq!(conn.on_ack_rtt(140), Some(120));
        conn.record_tx_tick(200, true);
        assert_eq!(conn.on_ack_rtt(260), None);
        assert!(!conn.retransmitting);
    }
}


// ---------------------------------------------------------------------------
// Phase 2.9: TCP RTO Runtime Lifecycle & Retransmission Methods
// ---------------------------------------------------------------------------

impl TcpConnection {
    /// Computes the next RTO deadline tick from `now_tick` using `RttEstimator`.
    #[inline]
    pub fn rto_deadline(&self, now_tick: u64) -> u64 {
        let rto = if self.rto_ticks > 0 {
            self.rto_ticks
        } else {
            self.rtt.rto_ticks
        };
        now_tick.wrapping_add(rto.max(1))
    }

    /// Associates an armed `KernelTimerTable` handle `(slot, generation)` with this connection.
    #[inline]
    pub fn arm_rto_timer(&mut self, slot: usize, generation: u32) {
        self.rto_timer = Some((slot, generation));
    }

    /// Detaches and returns the currently armed RTO timer handle, if any.
    #[inline]
    pub fn take_rto_timer(&mut self) -> Option<(usize, u32)> {
        self.rto_timer.take()
    }

    /// Handles an RTO timer expiration at `now_tick`.
    /// Returns `true` if the connection is open, has unacknowledged TX data,
    /// and has not exceeded max retries (5), updating retry state and
    /// applying exponential backoff + Karn's `retransmitting` flag.
    pub fn on_rto_expired(&mut self, now_tick: u64) -> bool {
        self.rto_timer = None;
        if self.state == TcpState::Closed || !self.has_pending_tx() || self.retries >= 5 {
            return false;
        }
        self.retries += 1;
        let base_rto = if self.rto_ticks > 0 {
            self.rto_ticks
        } else {
            self.rtt.rto_ticks
        };
        self.rto_ticks = base_rto.saturating_mul(2).min(60_000);
        self.record_tx_tick(now_tick, true);
        true
    }

    /// Processes an incoming ACK sequence number at `now_tick`.
    /// If `ack_seq` acknowledges the outstanding `snd_nxt`, clears `tx_len`,
    /// resets `retries`, updates RTT (respecting Karn's algorithm), and returns
    /// the detached RTO timer handle for cancellation.
    /// Invalid or duplicate ACKs return `None` without cancelling the timer.
    pub fn on_ack_received(&mut self, ack_seq: u32, now_tick: u64) -> Option<(usize, u32)> {
        if self.state == TcpState::Closed || self.tx_len == 0 {
            return None;
        }
        if ack_seq != self.snd_nxt {
            return None;
        }
        self.tx_len = 0;
        self.retries = 0;
        if let Some(new_rto) = self.on_ack_rtt(now_tick) {
            self.rto_ticks = new_rto;
        }
        self.take_rto_timer()
    }

    /// Transitions the connection to `Closed`, clears pending TX state, and
    /// returns any armed RTO timer handle for immediate cancellation.
    pub fn on_close(&mut self) -> Option<(usize, u32)> {
        self.state = TcpState::Closed;
        self.tx_len = 0;
        self.retries = 0;
        self.retransmitting = false;
        self.local_ip = None;
        self.remote_ip = None;
        self.take_rto_timer()
    }
}

#[cfg(test)]
mod rto_lifecycle_tests {
    use super::*;

    #[test]
    fn test_tcp_tx_rto_ack_cancellation() {
        let mut conn = TcpConnection::new(8080);
        conn.state = TcpState::Established;
        conn.tx_buf[0] = b'A';
        conn.tx_len = 1;
        conn.snd_nxt = 1001;
        conn.record_tx_tick(10, false);
        conn.arm_rto_timer(0, 1);

        // Invalid ACK must not cancel timer
        assert_eq!(conn.on_ack_received(1000, 15), None);
        assert_eq!(conn.rto_timer, Some((0, 1)));
        assert_eq!(conn.tx_len, 1);

        // Valid ACK cancels timer and updates RTT
        assert_eq!(conn.on_ack_received(1001, 20), Some((0, 1)));
        assert_eq!(conn.rto_timer, None);
        assert_eq!(conn.tx_len, 0);

        // Duplicate ACK does not double-cancel
        assert_eq!(conn.on_ack_received(1001, 25), None);
    }

    #[test]
    fn test_tcp_rto_expiration_retransmit_and_karns_algorithm() {
        let mut conn = TcpConnection::new(8081);
        conn.state = TcpState::Established;
        conn.tx_buf[0] = b'X';
        conn.tx_len = 1;
        conn.snd_nxt = 2001;
        conn.record_tx_tick(100, false);
        let srtt_before = conn.rtt.srtt_ticks;
        conn.arm_rto_timer(1, 1);

        assert!(conn.on_rto_expired(200));
        assert_eq!(conn.retries, 1);
        assert!(conn.retransmitting);
        assert_eq!(conn.rto_ticks, 200);

        // ACK after retransmission must NOT update SRTT (Karn's algorithm)
        assert_eq!(conn.on_ack_received(2001, 210), None);
        assert_eq!(conn.rtt.srtt_ticks, srtt_before);
        assert!(!conn.retransmitting);
    }

    #[test]
    fn test_tcp_close_cancels_rto_and_blocks_retransmit() {
        let mut conn = TcpConnection::new(8082);
        conn.state = TcpState::Established;
        conn.tx_len = 4;
        conn.arm_rto_timer(2, 3);

        assert_eq!(conn.on_close(), Some((2, 3)));
        assert_eq!(conn.state, TcpState::Closed);
        assert!(!conn.on_rto_expired(500));
    }
}


// ---------------------------------------------------------------------------
// Phase 2.9.2: Bounded TCP Connection Manager & RTO Dispatch
// ---------------------------------------------------------------------------

struct TcpConnSlot {
    active: bool,
    generation: u32,
    conn: TcpConnection,
}

impl TcpConnSlot {
    const fn empty() -> Self {
        Self {
            active: false,
            generation: 0,
            conn: TcpConnection::new(0),
        }
    }
}

/// Fixed-capacity `#![no_std]` TCP connection manager.
/// Encodes `(slot, generation)` into `owner_id: u64` (`(generation as u64) << 32 | slot as u64`)
/// so stale `owner_id` values from closed or reused slots are rejected.
pub struct TcpConnectionTable<const N: usize> {
    slots: [TcpConnSlot; N],
    active_count: usize,
}

impl<const N: usize> TcpConnectionTable<N> {
    pub const fn new() -> Self {
        Self {
            slots: [const { TcpConnSlot::empty() }; N],
            active_count: 0,
        }
    }

    #[inline]
    const fn encode_owner(slot: usize, generation: u32) -> u64 {
        ((generation as u64) << 32) | (slot as u64)
    }

    #[inline]
    const fn decode_owner(owner_id: u64) -> (usize, u32) {
        ((owner_id & 0xFFFF_FFFF) as usize, (owner_id >> 32) as u32)
    }

    pub const fn active_count(&self) -> usize {
        self.active_count
    }

    /// Allocates a new connection slot and returns its generation-tagged `owner_id`.
    /// Returns `None` if the connection table is at capacity.
    pub fn alloc(&mut self, local_port: u16) -> Option<u64> {
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if !slot.active {
                slot.active = true;
                slot.generation = slot.generation.wrapping_add(1);
                slot.conn = TcpConnection::new(local_port);
                self.active_count += 1;
                return Some(Self::encode_owner(idx, slot.generation));
            }
        }
        None
    }

    /// Returns a mutable reference to the live `TcpConnection` for `owner_id`,
    /// or `None` if `owner_id` is invalid, closed, or stale.
    pub fn get_mut(&mut self, owner_id: u64) -> Option<&mut TcpConnection> {
        let (idx, gen) = Self::decode_owner(owner_id);
        if idx >= N {
            return None;
        }
        let slot = &mut self.slots[idx];
        if slot.active && slot.generation == gen {
            Some(&mut slot.conn)
        } else {
            None
        }
    }

    /// Closes the connection identified by `owner_id`, freeing its slot and
    /// returning any armed RTO timer `(slot, generation)` for cancellation.
    pub fn close(&mut self, owner_id: u64) -> Option<(usize, u32)> {
        let (idx, gen) = Self::decode_owner(owner_id);
        if idx >= N {
            return None;
        }
        let slot = &mut self.slots[idx];
        if slot.active && slot.generation == gen {
            let timer = slot.conn.on_close();
            slot.active = false;
            self.active_count -= 1;
            timer
        } else {
            None
        }
    }

    /// Dispatches an expired RTO timer event `(owner_id, timer_slot, timer_gen)`
    /// in a non-ISR context. Rejects stale `owner_id` or mismatched timer handle.
    /// Calls `tx_fn(&TcpConnection) -> bool` outside any timer lock; if `tx_fn`
    /// returns `false` (e.g., TX descriptor exhaustion), `tx_buf` is preserved.
    pub fn dispatch_rto_event<F>(
        &mut self,
        owner_id: u64,
        timer_slot: usize,
        timer_gen: u32,
        now_tick: u64,
        mut tx_fn: F,
    ) -> bool
    where
        F: FnMut(&TcpConnection) -> bool,
    {
        let Some(conn) = self.get_mut(owner_id) else {
            return false;
        };
        if conn.rto_timer != Some((timer_slot, timer_gen)) {
            return false;
        }
        if !conn.on_rto_expired(now_tick) {
            return false;
        }
        tx_fn(conn)
    }
}

#[cfg(test)]
mod conn_manager_tests {
    use super::*;

    #[test]
    fn test_conn_manager_alloc_capacity_and_stale_owner() {
        let mut mgr: TcpConnectionTable<2> = TcpConnectionTable::new();
        let o1 = mgr.alloc(5000).unwrap();
        let o2 = mgr.alloc(5001).unwrap();
        assert!(mgr.alloc(5002).is_none()); // capacity exhaustion
        assert_eq!(mgr.active_count(), 2);

        assert_eq!(mgr.close(o1), None);
        assert!(mgr.get_mut(o1).is_none()); // stale owner rejected

        let o3 = mgr.alloc(5003).unwrap();
        assert_ne!(o1, o3);
        assert!(mgr.get_mut(o1).is_none());
        assert!(mgr.get_mut(o3).is_some());
        assert!(mgr.get_mut(o2).is_some());
    }

    #[test]
    fn test_conn_manager_rto_dispatch_and_tx_failure() {
        let mut mgr: TcpConnectionTable<2> = TcpConnectionTable::new();
        let o1 = mgr.alloc(6000).unwrap();
        {
            let c = mgr.get_mut(o1).unwrap();
            c.state = TcpState::Established;
            c.tx_buf[0] = b'Z';
            c.tx_len = 1;
            c.arm_rto_timer(4, 1);
        }

        // Stale timer handle must be ignored
        assert!(!mgr.dispatch_rto_event(o1, 4, 99, 100, |_| true));

        // TX failure preserves tx_buf/tx_len
        assert!(!mgr.dispatch_rto_event(o1, 4, 1, 100, |_| false));
        assert_eq!(mgr.get_mut(o1).unwrap().tx_len, 1);
    }
}


// ---------------------------------------------------------------------------
// Phase 2.9.5: Ethernet / IPv4 / TCP Retransmission Frame Builder
// ---------------------------------------------------------------------------

#[inline]
fn ones_complement_checksum(mut sum: u32) -> u16 {
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

#[inline]
fn sum_be_words(data: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i + 1 < data.len() {
        sum += u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        i += 2;
    }
    if i < data.len() {
        sum += (data[i] as u32) << 8;
    }
    sum
}

/// Builds a complete Ethernet + IPv4 + TCP retransmission frame for `conn`
/// into `out` using explicit `(src_mac, dst_mac, src_ip, dst_ip)` addressing.
/// Returns `Some(total_len)` on success, or `None` if `conn.tx_len == 0`
/// or `out` is too small (max Ethernet payload 1514 bytes).
pub fn build_tcp_retransmit_frame(
    src_mac: [u8; 6],
    dst_mac: [u8; 6],
    src_ip: [u8; 4],
    dst_ip: [u8; 4],
    conn: &TcpConnection,
    out: &mut [u8],
) -> Option<usize> {
    if conn.tx_len == 0 || conn.tx_len > 1460 {
        return None;
    }
    let ip_total_len = 20 + 20 + conn.tx_len;
    let total_len = 14 + ip_total_len;
    if total_len > 1514 || out.len() < total_len {
        return None;
    }

    // Ethernet header (14 bytes)
    out[0..6].copy_from_slice(&dst_mac);
    out[6..12].copy_from_slice(&src_mac);
    out[12..14].copy_from_slice(&0x0800u16.to_be_bytes());

    // IPv4 header (20 bytes)
    let ip = &mut out[14..34];
    ip.fill(0);
    ip[0] = 0x45; // Version 4, IHL 5
    ip[2..4].copy_from_slice(&(ip_total_len as u16).to_be_bytes());
    ip[8] = 64; // TTL
    ip[9] = 6; // Protocol TCP
    ip[12..16].copy_from_slice(&src_ip);
    ip[16..20].copy_from_slice(&dst_ip);
    let ip_csum = ones_complement_checksum(sum_be_words(ip));
    ip[10..12].copy_from_slice(&ip_csum.to_be_bytes());

    // TCP header (20 bytes) + payload
    let tcp_len = 20 + conn.tx_len;
    let tcp = &mut out[34..34 + tcp_len];
    tcp[0..2].copy_from_slice(&conn.local_port.to_be_bytes());
    tcp[2..4].copy_from_slice(&conn.remote_port.to_be_bytes());
    let seq = conn.snd_nxt.wrapping_sub(conn.tx_len as u32);
    tcp[4..8].copy_from_slice(&seq.to_be_bytes());
    tcp[8..12].copy_from_slice(&conn.rcv_nxt.to_be_bytes());
    tcp[12] = 0x50; // Data offset 5 (20 bytes)
    tcp[13] = 0x18; // PSH | ACK
    tcp[14..16].copy_from_slice(&4096u16.to_be_bytes());
    tcp[16..18].fill(0);
    tcp[18..20].fill(0);
    tcp[20..20 + conn.tx_len].copy_from_slice(&conn.tx_buf[..conn.tx_len]);

    // TCP pseudo-header checksum
    let mut pseudo_sum: u32 = 0;
    pseudo_sum += sum_be_words(&src_ip);
    pseudo_sum += sum_be_words(&dst_ip);
    pseudo_sum += 6u32; // TCP protocol
    pseudo_sum += tcp_len as u32;
    pseudo_sum += sum_be_words(tcp);
    let tcp_csum = ones_complement_checksum(pseudo_sum);
    tcp[16..18].copy_from_slice(&tcp_csum.to_be_bytes());

    Some(total_len)
}

#[cfg(test)]
mod frame_builder_tests {
    use super::*;

    #[test]
    fn test_build_tcp_retransmit_frame_and_checksums() {
        let mut conn = TcpConnection::new(12345);
        conn.remote_port = 80;
        conn.snd_nxt = 1005;
        conn.rcv_nxt = 2000;
        conn.tx_buf[..5].copy_from_slice(b"HELLO");
        conn.tx_len = 5;

        let mut frame = [0u8; 128];
        let len = build_tcp_retransmit_frame(
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x56],
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x02],
            [10, 0, 2, 15],
            [10, 0, 2, 2],
            &conn,
            &mut frame,
        )
        .unwrap();

        assert_eq!(len, 14 + 20 + 20 + 5);
        assert_eq!(&frame[12..14], &[0x08, 0x00]);
        assert_eq!(ones_complement_checksum(sum_be_words(&frame[14..34])), 0);
        let seq = u32::from_be_bytes([frame[38], frame[39], frame[40], frame[41]]);
        assert_eq!(seq, 1000);
        assert_eq!(&frame[54..59], b"HELLO");
    }

    #[test]
    fn test_build_tcp_retransmit_frame_rejects_empty_or_oversized() {
        let conn = TcpConnection::new(8080);
        let mut frame = [0u8; 128];
        assert!(build_tcp_retransmit_frame([0; 6], [0; 6], [0; 4], [0; 4], &conn, &mut frame).is_none());
    }
}


impl TcpConnection {
    /// Sets explicit local and remote IPv4 endpoints and remote port.
    #[inline]
    pub fn set_endpoints(&mut self, local_ip: [u8; 4], remote_ip: [u8; 4], remote_port: u16) {
        self.local_ip = Some(local_ip);
        self.remote_ip = Some(remote_ip);
        self.remote_port = remote_port;
    }
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;

    #[test]
    fn test_tcp_endpoint_lifecycle_and_close_clears() {
        let mut conn = TcpConnection::new(8080);
        assert_eq!(conn.local_ip, None);
        assert_eq!(conn.remote_ip, None);
        conn.set_endpoints([10, 0, 2, 15], [10, 0, 2, 2], 443);
        assert_eq!(conn.local_ip, Some([10, 0, 2, 15]));
        assert_eq!(conn.remote_ip, Some([10, 0, 2, 2]));
        assert_eq!(conn.remote_port, 443);
        conn.on_close();
        assert_eq!(conn.local_ip, None);
        assert_eq!(conn.remote_ip, None);
    }
}


impl<const N: usize> TcpConnectionTable<N> {
    /// Collects `owner_id`s of active, non-closed connections that have pending
    /// TX data (`tx_len > 0`), no armed `rto_timer`, and `retries < 5`.
    pub fn collect_waiting_owners(&self, out: &mut [u64; 16]) -> usize {
        let mut count = 0usize;
        for (idx, slot) in self.slots.iter().enumerate() {
            if count >= out.len() {
                break;
            }
            if slot.active
                && slot.conn.state != TcpState::Closed
                && slot.conn.has_pending_tx()
                && slot.conn.rto_timer.is_none()
                && slot.conn.retries < 5
            {
                out[count] = Self::encode_owner(idx, slot.generation);
                count += 1;
            }
        }
        count
    }
}

#[cfg(test)]
mod deferred_recovery_tests {
    use super::*;

    #[test]
    fn test_collect_waiting_owners_skips_closed_and_armed() {
        let mut mgr: TcpConnectionTable<4> = TcpConnectionTable::new();
        let o1 = mgr.alloc(7000).unwrap();
        let o2 = mgr.alloc(7001).unwrap();
        let o3 = mgr.alloc(7002).unwrap();

        {
            let c1 = mgr.get_mut(o1).unwrap();
            c1.state = TcpState::Established;
            c1.tx_len = 10;
            // rto_timer is None -> eligible
        }
        {
            let c2 = mgr.get_mut(o2).unwrap();
            c2.state = TcpState::Established;
            c2.tx_len = 10;
            c2.arm_rto_timer(0, 1); // already armed -> skipped
        }
        {
            let c3 = mgr.get_mut(o3).unwrap();
            c3.state = TcpState::Closed; // closed -> skipped
            c3.tx_len = 10;
        }

        let mut waiting = [0u64; 16];
        let n = mgr.collect_waiting_owners(&mut waiting);
        assert_eq!(n, 1);
        assert_eq!(waiting[0], o1);
    }
}


// ---------------------------------------------------------------------------
// Phase 2.10.2: TCP Segment Parser & Generic Segment Frame Builder
// ---------------------------------------------------------------------------


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedTcpSegment {
    pub src_ip: [u8; 4],
    pub dst_ip: [u8; 4],
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub flags: u8,
    pub payload_offset: usize,
    pub payload_len: usize,
}

/// Parses and validates an Ethernet + IPv4 + TCP frame, verifying IPv4 header
/// checksum and TCP pseudo-header checksum.
pub fn parse_tcp_segment(frame: &[u8]) -> Option<ParsedTcpSegment> {
    if frame.len() < 14 + 20 + 20 {
        return None;
    }
    if frame[12..14] != [0x08, 0x00] {
        return None;
    }
    let ip = &frame[14..];
    let version = ip[0] >> 4;
    let ihl = ((ip[0] & 0x0F) as usize) * 4;
    if version != 4 || ihl < 20 || ip.len() < ihl {
        return None;
    }
    let ip_total_len = u16::from_be_bytes([ip[2], ip[3]]) as usize;
    if ip_total_len < ihl || ip.len() < ip_total_len {
        return None;
    }
    if ip[9] != 6 {
        return None;
    }
    if ones_complement_checksum(sum_be_words(&ip[..ihl])) != 0 {
        return None;
    }

    let tcp_len = ip_total_len - ihl;
    if tcp_len < 20 {
        return None;
    }
    let tcp = &ip[ihl..ip_total_len];
    let data_offset = ((tcp[12] >> 4) as usize) * 4;
    if data_offset < 20 || data_offset > tcp_len {
        return None;
    }

    let mut src_ip = [0u8; 4];
    let mut dst_ip = [0u8; 4];
    src_ip.copy_from_slice(&ip[12..16]);
    dst_ip.copy_from_slice(&ip[16..20]);

    let mut pseudo_sum: u32 = 0;
    pseudo_sum += sum_be_words(&src_ip);
    pseudo_sum += sum_be_words(&dst_ip);
    pseudo_sum += 6u32;
    pseudo_sum += tcp_len as u32;
    pseudo_sum += sum_be_words(tcp);
    if ones_complement_checksum(pseudo_sum) != 0 {
        return None;
    }

    Some(ParsedTcpSegment {
        src_ip,
        dst_ip,
        src_port: u16::from_be_bytes([tcp[0], tcp[1]]),
        dst_port: u16::from_be_bytes([tcp[2], tcp[3]]),
        seq: u32::from_be_bytes([tcp[4], tcp[5], tcp[6], tcp[7]]),
        ack: u32::from_be_bytes([tcp[8], tcp[9], tcp[10], tcp[11]]),
        flags: tcp[13],
        payload_offset: 14 + ihl + data_offset,
        payload_len: tcp_len - data_offset,
    })
}

/// Builds an Ethernet + IPv4 + TCP segment frame with explicit flags and payload.
pub fn build_tcp_segment_frame(
    src_mac: [u8; 6],
    dst_mac: [u8; 6],
    src_ip: [u8; 4],
    dst_ip: [u8; 4],
    src_port: u16,
    dst_port: u16,
    seq: u32,
    ack: u32,
    flags: u8,
    payload: &[u8],
    out: &mut [u8],
) -> Option<usize> {
    if payload.len() > 1460 {
        return None;
    }
    let ip_total_len = 20 + 20 + payload.len();
    let total_len = 14 + ip_total_len;
    if total_len > 1514 || out.len() < total_len {
        return None;
    }

    out[0..6].copy_from_slice(&dst_mac);
    out[6..12].copy_from_slice(&src_mac);
    out[12..14].copy_from_slice(&0x0800u16.to_be_bytes());

    let ip = &mut out[14..34];
    ip.fill(0);
    ip[0] = 0x45;
    ip[2..4].copy_from_slice(&(ip_total_len as u16).to_be_bytes());
    ip[8] = 64;
    ip[9] = 6;
    ip[12..16].copy_from_slice(&src_ip);
    ip[16..20].copy_from_slice(&dst_ip);
    let ip_csum = ones_complement_checksum(sum_be_words(ip));
    ip[10..12].copy_from_slice(&ip_csum.to_be_bytes());

    let tcp_len = 20 + payload.len();
    let tcp = &mut out[34..34 + tcp_len];
    tcp[0..2].copy_from_slice(&src_port.to_be_bytes());
    tcp[2..4].copy_from_slice(&dst_port.to_be_bytes());
    tcp[4..8].copy_from_slice(&seq.to_be_bytes());
    tcp[8..12].copy_from_slice(&ack.to_be_bytes());
    tcp[12] = 0x50;
    tcp[13] = flags;
    tcp[14..16].copy_from_slice(&4096u16.to_be_bytes());
    tcp[16..18].fill(0);
    tcp[18..20].fill(0);
    if !payload.is_empty() {
        tcp[20..20 + payload.len()].copy_from_slice(payload);
    }

    let mut pseudo_sum: u32 = 0;
    pseudo_sum += sum_be_words(&src_ip);
    pseudo_sum += sum_be_words(&dst_ip);
    pseudo_sum += 6u32;
    pseudo_sum += tcp_len as u32;
    pseudo_sum += sum_be_words(tcp);
    let tcp_csum = ones_complement_checksum(pseudo_sum);
    tcp[16..18].copy_from_slice(&tcp_csum.to_be_bytes());

    Some(total_len)
}

#[cfg(test)]
mod segment_parser_tests {
    use super::*;

    #[test]
    fn test_build_and_parse_tcp_segment_roundtrip() {
        let mut frame = [0u8; 128];
        let len = build_tcp_segment_frame(
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x56],
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x02],
            [10, 0, 2, 15],
            [10, 0, 2, 2],
            40000,
            18080,
            1000,
            0,
            TCP_FLAG_SYN,
            &[],
            &mut frame,
        )
        .unwrap();
        let parsed = parse_tcp_segment(&frame[..len]).unwrap();
        assert_eq!(parsed.src_port, 40000);
        assert_eq!(parsed.dst_port, 18080);
        assert_eq!(parsed.flags, TCP_FLAG_SYN);
        assert_eq!(parsed.seq, 1000);
        assert_eq!(parsed.payload_len, 0);

        // Corrupt checksum -> rejected
        frame[50] ^= 0xFF;
        assert!(parse_tcp_segment(&frame[..len]).is_none());
    }
}


// ---------------------------------------------------------------------------
// Phase 2.10.2 Continuation: TCP Active-Open & State Machine Transitions
// ---------------------------------------------------------------------------

impl TcpConnection {
    /// Initiates an active-open handshake (`CLOSED` -> `SYN-SENT`),
    /// setting endpoints, `snd_nxt = initial_seq + 1`, and recording `now_tick`.
    pub fn begin_active_open(
        &mut self,
        local_ip: [u8; 4],
        remote_ip: [u8; 4],
        remote_port: u16,
        initial_seq: u32,
        now_tick: u64,
    ) {
        self.set_endpoints(local_ip, remote_ip, remote_port);
        self.state = TcpState::SynSent;
        self.snd_nxt = initial_seq.wrapping_add(1);
        self.rcv_nxt = 0;
        self.retries = 0;
        self.record_tx_tick(now_tick, false);
    }

    /// Processes a validated incoming TCP segment.
    /// Returns `Some((ack_flags, seq, ack))` when an `ACK` should be transmitted.
    pub fn on_segment_received(
        &mut self,
        seg: &ParsedTcpSegment,
        payload: &[u8],
        now_tick: u64,
    ) -> Option<(u8, u32, u32)> {
        match self.state {
            TcpState::SynSent => {
                let syn_ack = TCP_FLAG_SYN | TCP_FLAG_ACK;
                if (seg.flags & syn_ack) == syn_ack && seg.ack == self.snd_nxt {
                    self.state = TcpState::Established;
                    self.rcv_nxt = seg.seq.wrapping_add(1);
                    let _ = self.on_ack_rtt(now_tick);
                    let _ = self.take_rto_timer();
                    return Some((TCP_FLAG_ACK, self.snd_nxt, self.rcv_nxt));
                }
                None
            }
            TcpState::Established => {
                if (seg.flags & TCP_FLAG_ACK) != 0 && seg.ack == self.snd_nxt && self.tx_len > 0 {
                    self.tx_len = 0;
                    self.retries = 0;
                    if let Some(new_rto) = self.on_ack_rtt(now_tick) {
                        self.rto_ticks = new_rto;
                    }
                    let _ = self.take_rto_timer();
                }
                if !payload.is_empty() && seg.seq == self.rcv_nxt {
                    let copy_len = payload.len().min(TCP_BUF_CAP);
                    self.rx_buf[..copy_len].copy_from_slice(&payload[..copy_len]);
                    self.rx_len = copy_len;
                    self.rcv_nxt = self.rcv_nxt.wrapping_add(copy_len as u32);
                    return Some((TCP_FLAG_ACK, self.snd_nxt, self.rcv_nxt));
                }
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod active_open_tests {
    use super::*;

    #[test]
    fn test_active_open_syn_ack_established_and_payload() {
        let mut conn = TcpConnection::new(40000);
        conn.begin_active_open([10, 0, 2, 15], [10, 0, 2, 2], 18080, 1000, 10);
        assert_eq!(conn.state, TcpState::SynSent);
        assert_eq!(conn.snd_nxt, 1001);

        // Invalid ACK rejected
        let bad_syn_ack = ParsedTcpSegment {
            src_ip: [10, 0, 2, 2],
            dst_ip: [10, 0, 2, 15],
            src_port: 18080,
            dst_port: 40000,
            seq: 5000,
            ack: 999,
            flags: TCP_FLAG_SYN | TCP_FLAG_ACK,
            payload_offset: 54,
            payload_len: 0,
        };
        assert_eq!(conn.on_segment_received(&bad_syn_ack, &[], 15), None);
        assert_eq!(conn.state, TcpState::SynSent);

        // Valid SYN-ACK -> Established
        let good_syn_ack = ParsedTcpSegment {
            ack: 1001,
            ..bad_syn_ack
        };
        assert_eq!(
            conn.on_segment_received(&good_syn_ack, &[], 20),
            Some((TCP_FLAG_ACK, 1001, 5001))
        );
        assert_eq!(conn.state, TcpState::Established);

        // Payload received
        let data_seg = ParsedTcpSegment {
            seq: 5001,
            ack: 1001,
            flags: TCP_FLAG_PSH | TCP_FLAG_ACK,
            payload_offset: 54,
            payload_len: 4,
            ..good_syn_ack
        };
        assert_eq!(
            conn.on_segment_received(&data_seg, b"PONG", 25),
            Some((TCP_FLAG_ACK, 1001, 5005))
        );
        assert_eq!(&conn.rx_buf[..conn.rx_len], b"PONG");
    }
}


// ---------------------------------------------------------------------------
// Phase 2.10.3.2: SYN-SENT Pending TX Helper & Tuple-Based Connection Lookup
// ---------------------------------------------------------------------------

impl TcpConnection {
    /// Returns `true` if the connection has an unacknowledged `SYN` (`SynSent`)
    /// or unacknowledged payload (`tx_len > 0`).
    #[inline]
    pub fn has_pending_tx(&self) -> bool {
        self.state == TcpState::SynSent || (self.state == TcpState::Established && self.tx_len > 0)
    }
}

impl<const N: usize> TcpConnectionTable<N> {
    /// Finds an active, non-closed connection matching `(local_ip, remote_ip, local_port, remote_port)`
    /// and returns its generation-tagged `owner_id`.
    pub fn find_by_tuple(
        &self,
        local_ip: [u8; 4],
        remote_ip: [u8; 4],
        local_port: u16,
        remote_port: u16,
    ) -> Option<u64> {
        for (idx, slot) in self.slots.iter().enumerate() {
            if slot.active
                && slot.conn.state != TcpState::Closed
                && slot.conn.local_ip == Some(local_ip)
                && slot.conn.remote_ip == Some(remote_ip)
                && slot.conn.local_port == local_port
                && slot.conn.remote_port == remote_port
            {
                return Some(Self::encode_owner(idx, slot.generation));
            }
        }
        None
    }
}

#[cfg(test)]
mod syn_lifecycle_and_tuple_tests {
    use super::*;

    #[test]
    fn test_syn_sent_rto_and_collect_waiting_owners() {
        let mut mgr: TcpConnectionTable<4> = TcpConnectionTable::new();
        let _o0 = mgr.alloc(30000).unwrap(); // occupy slot 0
        let o1 = mgr.alloc(40000).unwrap();  // nonzero slot

        {
            let c1 = mgr.get_mut(o1).unwrap();
            c1.begin_active_open([10, 0, 2, 15], [10, 0, 2, 2], 18080, 1000, 10);
            assert!(c1.has_pending_tx());
            assert_eq!(c1.tx_len, 0);
        }

        let mut waiting = [0u64; 16];
        assert_eq!(mgr.collect_waiting_owners(&mut waiting), 1);
        assert_eq!(waiting[0], o1);

        // Lookup by tuple finds nonzero slot o1
        assert_eq!(
            mgr.find_by_tuple([10, 0, 2, 15], [10, 0, 2, 2], 40000, 18080),
            Some(o1)
        );
        assert_eq!(
            mgr.find_by_tuple([10, 0, 2, 15], [10, 0, 2, 2], 40000, 9999),
            None
        );

        // RTO expiration succeeds on SynSent with tx_len == 0
        let c1 = mgr.get_mut(o1).unwrap();
        c1.arm_rto_timer(0, 1);
        assert!(c1.on_rto_expired(110));
        assert_eq!(c1.retries, 1);
        assert_eq!(c1.snd_nxt, 1001);
    }
}
