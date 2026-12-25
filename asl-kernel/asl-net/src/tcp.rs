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
    pub state: TcpState,
    pub local_port: u16,
    pub remote_port: u16,
    pub snd_nxt: u32,
    pub rcv_nxt: u32,
    pub rto_ticks: u64,
    pub retries: u8,
    pub rx_buf: [u8; TCP_BUF_CAP],
    pub rx_len: usize,
    pub tx_buf: [u8; TCP_BUF_CAP],
    pub tx_len: usize,
}

impl TcpConnection {
    pub const fn new(local_port: u16) -> Self {
        Self {
            state: TcpState::Closed,
            local_port,
            remote_port: 0,
            snd_nxt: 1000,
            rcv_nxt: 0,
            rto_ticks: 0,
            retries: 0,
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
