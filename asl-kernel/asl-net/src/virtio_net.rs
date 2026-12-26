//! VirtIO-Net Driver & Queue Validation (`NetDevice` Implementation)

use crate::{MacAddress, NetDevice, NetError, MAX_PACKET_SIZE};

pub const VIRTIO_NET_HDR_LEN: usize = 12;
pub const VIRTIO_NET_QUEUE_SIZE: usize = 16;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct VirtioNetHdr {
    pub flags: u8,
    pub gso_type: u8,
    pub hdr_len: u16,
    pub gso_size: u16,
    pub csum_start: u16,
    pub csum_offset: u16,
    pub num_buffers: u16,
}

impl VirtioNetHdr {
    pub const fn zeroed() -> Self {
        Self {
            flags: 0,
            gso_type: 0,
            hdr_len: 0,
            gso_size: 0,
            csum_start: 0,
            csum_offset: 0,
            num_buffers: 1,
        }
    }
}

#[derive(Copy, Clone)]
struct QueueSlot {
    occupied: bool,
    len: usize,
    buf: [u8; VIRTIO_NET_HDR_LEN + MAX_PACKET_SIZE],
}

impl QueueSlot {
    const fn empty() -> Self {
        Self {
            occupied: false,
            len: 0,
            buf: [0u8; VIRTIO_NET_HDR_LEN + MAX_PACKET_SIZE],
        }
    }
}

/// VirtIO-Net Device Driver with bounded RX/TX descriptor rings.
pub struct VirtioNetDevice {
    mac: MacAddress,
    driver_ok: bool,
    rx_ring: [QueueSlot; VIRTIO_NET_QUEUE_SIZE],
    tx_ring: [QueueSlot; VIRTIO_NET_QUEUE_SIZE],
    rx_head: usize,
    rx_tail: usize,
    tx_head: usize,
}

impl VirtioNetDevice {
    pub const fn new(mac: MacAddress) -> Self {
        Self {
            mac,
            driver_ok: false,
            rx_ring: [const { QueueSlot::empty() }; VIRTIO_NET_QUEUE_SIZE],
            tx_ring: [const { QueueSlot::empty() }; VIRTIO_NET_QUEUE_SIZE],
            rx_head: 0,
            rx_tail: 0,
            tx_head: 0,
        }
    }

    pub fn set_driver_ok(&mut self, ok: bool) {
        self.driver_ok = ok;
    }

    /// Inject a received frame into the RX ring (used by IRQ/DMA completion or tests).
    pub fn push_rx_frame(&mut self, frame: &[u8]) -> Result<(), NetError> {
        if frame.len() > MAX_PACKET_SIZE {
            return Err(NetError::PacketTooLarge);
        }
        let slot = &mut self.rx_ring[self.rx_tail];
        if slot.occupied {
            return Err(NetError::ResourceExhausted);
        }
        slot.buf[..VIRTIO_NET_HDR_LEN].fill(0);
        slot.buf[VIRTIO_NET_HDR_LEN..VIRTIO_NET_HDR_LEN + frame.len()].copy_from_slice(frame);
        slot.len = frame.len();
        slot.occupied = true;
        self.rx_tail = (self.rx_tail + 1) % VIRTIO_NET_QUEUE_SIZE;
        Ok(())
    }
}

impl VirtioNetDevice {
    /// Explicitly complete and reclaim an occupied software TX staging slot.
    pub fn complete_tx_slot(&mut self, slot_idx: usize) -> Result<(), ()> {
        let slot = self.tx_ring.get_mut(slot_idx).ok_or(())?;
        if !slot.occupied {
            return Err(());
        }
        slot.occupied = false;
        slot.len = 0;
        Ok(())
    }
}

impl NetDevice for VirtioNetDevice {
    fn mac_address(&self) -> MacAddress {
        self.mac
    }

    fn transmit(&mut self, frame: &[u8]) -> Result<(), NetError> {
        if !self.driver_ok {
            return Err(NetError::DeviceNotReady);
        }
        if frame.len() > MAX_PACKET_SIZE {
            return Err(NetError::PacketTooLarge);
        }
        if self.tx_ring[self.tx_head].occupied {
            return Err(NetError::WouldBlock);
        }
        let slot = &mut self.tx_ring[self.tx_head];
        slot.buf[..VIRTIO_NET_HDR_LEN].fill(0);
        slot.buf[VIRTIO_NET_HDR_LEN..VIRTIO_NET_HDR_LEN + frame.len()].copy_from_slice(frame);
        slot.len = frame.len();
        slot.occupied = true;
        self.tx_head = (self.tx_head + 1) % VIRTIO_NET_QUEUE_SIZE;
        Ok(())
    }

    fn receive(&mut self, out: &mut [u8]) -> Result<usize, NetError> {
        if !self.driver_ok {
            return Err(NetError::DeviceNotReady);
        }
        let slot = &mut self.rx_ring[self.rx_head];
        if !slot.occupied {
            return Err(NetError::WouldBlock);
        }
        if out.len() < slot.len {
            return Err(NetError::BufferTooSmall);
        }
        let len = slot.len;
        out[..len].copy_from_slice(&slot.buf[VIRTIO_NET_HDR_LEN..VIRTIO_NET_HDR_LEN + len]);
        slot.occupied = false;
        slot.len = 0;
        self.rx_head = (self.rx_head + 1) % VIRTIO_NET_QUEUE_SIZE;
        Ok(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtio_net_rx_tx_and_unready_guard() {
        let mut dev = VirtioNetDevice::new(MacAddress([0x52, 0x54, 0x00, 0x12, 0x34, 0x56]));
        assert_eq!(dev.transmit(&[0u8; 64]), Err(NetError::DeviceNotReady));

        dev.set_driver_ok(true);
        dev.transmit(&[0xAA; 64]).unwrap();

        dev.push_rx_frame(&[0xBB; 60]).unwrap();
        let mut out = [0u8; MAX_PACKET_SIZE];
        let n = dev.receive(&mut out).unwrap();
        assert_eq!(n, 60);
        assert_eq!(&out[..60], &[0xBB; 60]);
        assert_eq!(dev.receive(&mut out), Err(NetError::WouldBlock));
    }
}

/// VirtIO legacy ring size assumed by the boot-probe and runtime ring helpers.
pub const VRING_QUEUE_SIZE: usize = 256;

/// Overflow-safe validation of a VirtIO-Net RX used-ring completion entry.
#[inline]
pub fn validate_rx_completion(
    id: u32,
    len: u32,
    hdr_len: usize,
    max_pkt: usize,
) -> Option<(u16, usize)> {
    let rid = id as usize;
    let rlen = len as usize;
    let max_len = hdr_len.checked_add(max_pkt)?;
    if rid < VRING_QUEUE_SIZE && rlen > hdr_len && rlen <= max_len {
        Some((rid as u16, rlen))
    } else {
        None
    }
}

/// Modulo-`VRING_QUEUE_SIZE` ring slot index helper.
#[inline]
pub fn next_ring_slot(idx: u16) -> usize {
    (idx as usize) % VRING_QUEUE_SIZE
}

/// Explicit ownership state of a VirtIO virtqueue descriptor slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescState {
    Free,
    Reserved,
    DeviceOwned,
    Completed,
}

/// VirtIO used-ring element (`id` = descriptor head ID, `len` = bytes written).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsedElement {
    pub id: u32,
    pub len: u32,
}

impl UsedElement {
    pub const EMPTY: Self = Self { id: 0, len: 0 };
}

/// Pure `#![no_std]`, zero-heap, zero-`unsafe` split-ring lifecycle tracker.
pub struct RingLifecycle {
    states: [DescState; VRING_QUEUE_SIZE],
    avail_ring: [u16; VRING_QUEUE_SIZE],
    used_ring: [UsedElement; VRING_QUEUE_SIZE],
    in_used_ring: [bool; VRING_QUEUE_SIZE],
    pub avail_idx: u16,
    pub device_used_idx: u16,
    pub last_used_idx: u16,
    pub used_idx: u16,
}

impl RingLifecycle {
    pub const fn new() -> Self {
        Self {
            states: [DescState::Free; VRING_QUEUE_SIZE],
            avail_ring: [0; VRING_QUEUE_SIZE],
            used_ring: [UsedElement::EMPTY; VRING_QUEUE_SIZE],
            in_used_ring: [false; VRING_QUEUE_SIZE],
            avail_idx: 0,
            device_used_idx: 0,
            last_used_idx: 0,
            used_idx: 0,
        }
    }

    pub fn state(&self, id: u16) -> Option<DescState> {
        self.states.get(id as usize).copied()
    }

    pub fn avail_slot(&self, slot: usize) -> Option<u16> {
        self.avail_ring.get(slot).copied()
    }

    pub fn reserve(&mut self) -> Option<u16> {
        for i in 0..VRING_QUEUE_SIZE {
            if self.states[i] == DescState::Free {
                self.states[i] = DescState::Reserved;
                return Some(i as u16);
            }
        }
        None
    }

    pub fn publish(&mut self, id: u16) -> Result<usize, ()> {
        let s = self.states.get_mut(id as usize).ok_or(())?;
        if *s != DescState::Reserved {
            return Err(());
        }
        let slot = next_ring_slot(self.avail_idx);
        self.avail_ring[slot] = id;
        *s = DescState::DeviceOwned;
        self.avail_idx = self.avail_idx.wrapping_add(1);
        Ok(slot)
    }

    /// Device produces a completion entry into `used_ring` without changing `states[id]`
    /// to `Completed` or advancing `last_used_idx`.
    pub fn device_complete(&mut self, id: u32, len: u32) -> Result<usize, ()> {
        let rid = id as usize;
        if rid >= VRING_QUEUE_SIZE {
            return Err(());
        }
        if self.states[rid] != DescState::DeviceOwned || self.in_used_ring[rid] {
            return Err(());
        }
        if self.device_used_idx.wrapping_sub(self.last_used_idx) >= VRING_QUEUE_SIZE as u16 {
            return Err(());
        }
        let slot = next_ring_slot(self.device_used_idx);
        self.used_ring[slot] = UsedElement { id, len };
        self.in_used_ring[rid] = true;
        self.device_used_idx = self.device_used_idx.wrapping_add(1);
        Ok(slot)
    }

    /// Driver consumes the next used-ring RX completion entry.
    pub fn consume_used_rx(&mut self, hdr_len: usize, max_pkt: usize) -> Option<(u16, usize)> {
        if self.device_used_idx == self.last_used_idx {
            return None;
        }
        let slot = next_ring_slot(self.last_used_idx);
        let elem = self.used_ring[slot];
        let rid = elem.id as usize;
        if rid >= VRING_QUEUE_SIZE || !self.in_used_ring[rid] || self.states[rid] != DescState::DeviceOwned {
            return None;
        }
        let (vid, rlen) = validate_rx_completion(elem.id, elem.len, hdr_len, max_pkt)?;
        self.in_used_ring[rid] = false;
        self.states[rid] = DescState::Completed;
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        self.used_idx = self.last_used_idx;
        Some((vid, rlen))
    }

    /// Driver consumes the next used-ring TX completion entry.
    pub fn consume_used_tx(&mut self) -> Option<u16> {
        if self.device_used_idx == self.last_used_idx {
            return None;
        }
        let slot = next_ring_slot(self.last_used_idx);
        let elem = self.used_ring[slot];
        let rid = elem.id as usize;
        if rid >= VRING_QUEUE_SIZE || !self.in_used_ring[rid] || self.states[rid] != DescState::DeviceOwned {
            return None;
        }
        self.in_used_ring[rid] = false;
        self.states[rid] = DescState::Completed;
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        self.used_idx = self.last_used_idx;
        Some(rid as u16)
    }

    pub fn complete_rx(&mut self, id: u32, len: u32, hdr_len: usize, max_pkt: usize) -> Option<(u16, usize)> {
        let (rid, rlen) = validate_rx_completion(id, len, hdr_len, max_pkt)?;
        let s = self.states.get_mut(rid as usize)?;
        if *s != DescState::DeviceOwned || self.in_used_ring[rid as usize] {
            return None;
        }
        *s = DescState::Completed;
        self.used_idx = self.used_idx.wrapping_add(1);
        self.device_used_idx = self.device_used_idx.wrapping_add(1);
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        Some((rid, rlen))
    }

    pub fn complete_tx(&mut self, id: u32) -> Option<u16> {
        let rid = id as usize;
        if rid >= VRING_QUEUE_SIZE {
            return None;
        }
        let s = self.states.get_mut(rid)?;
        if *s != DescState::DeviceOwned || self.in_used_ring[rid] {
            return None;
        }
        *s = DescState::Completed;
        self.used_idx = self.used_idx.wrapping_add(1);
        self.device_used_idx = self.device_used_idx.wrapping_add(1);
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        Some(rid as u16)
    }

    pub fn reclaim(&mut self, id: u16) -> Result<(), ()> {
        let s = self.states.get_mut(id as usize).ok_or(())?;
        if *s != DescState::Completed {
            return Err(());
        }
        *s = DescState::Free;
        Ok(())
    }
}
