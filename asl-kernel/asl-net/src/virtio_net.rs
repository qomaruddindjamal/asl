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
