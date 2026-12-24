//! Modern VirtIO-net Layer 2 Packet Driver (M-D1)
#![allow(dead_code)]

pub const VIRTIO_NET_MODERN_DEVICE_ID: u16 = 0x1041;
pub const MAX_ETH_FRAME_SIZE: usize = 1514;
pub const VIRTIO_NET_F_MAC: u32 = 1 << 5;
pub const VIRTIO_NET_F_STATUS: u32 = 1 << 16;
pub const VIRTIO_NET_S_LINK_UP: u16 = 1;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct VirtioNetHdr {
    pub flags: u8,
    pub gso_type: u8,
    pub hdr_len: u16,
    pub gso_size: u16,
    pub csum_start: u16,
    pub csum_offset: u16,
    pub num_buffers: u16,
}

const _: () = assert!(core::mem::size_of::<VirtioNetHdr>() == 12);

impl VirtioNetHdr {
    pub const fn zeroed() -> Self {
        Self {
            flags: 0,
            gso_type: 0,
            hdr_len: 0,
            gso_size: 0,
            csum_start: 0,
            csum_offset: 0,
            num_buffers: 0,
        }
    }
}

pub fn validate_mac_non_zero(mac: &[u8; 6]) -> bool {
    mac.iter().any(|&b| b != 0)
}

pub fn build_eth_frame(
    dst: [u8; 6],
    src: [u8; 6],
    ethertype: u16,
    payload: &[u8],
    out: &mut [u8],
) -> Result<usize, &'static str> {
    let total = 14 + payload.len();
    if total < 60 || total > MAX_ETH_FRAME_SIZE || out.len() < total {
        return Err("ERR_VNET_INVALID_FRAME_LEN");
    }
    out[0..6].copy_from_slice(&dst);
    out[6..12].copy_from_slice(&src);
    out[12..14].copy_from_slice(&ethertype.to_be_bytes());
    out[14..total].copy_from_slice(payload);
    Ok(total)
}

pub struct VirtioNetDevice {
    pub mac: [u8; 6],
    pub initialized: bool,
    pub tx_count: u64,
    pub rx_count: u64,
}

impl VirtioNetDevice {
    pub const fn new(mac: [u8; 6]) -> Self {
        Self {
            mac,
            initialized: false,
            tx_count: 0,
            rx_count: 0,
        }
    }

    pub fn send_packet(&mut self, frame: &[u8]) -> Result<(), &'static str> {
        if !self.initialized {
            return Err("ERR_VNET_NOT_INITIALIZED");
        }
        if frame.len() < 14 || frame.len() > MAX_ETH_FRAME_SIZE {
            return Err("ERR_VNET_INVALID_FRAME_LEN");
        }
        self.tx_count += 1;
        Ok(())
    }

    pub fn recv_packet(&mut self, _buf: &mut [u8]) -> Option<usize> {
        if !self.initialized {
            return None;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtio_net_mac_and_frame_validation() {
        let mut nic = VirtioNetDevice::new([0x52, 0x54, 0x00, 0x12, 0x34, 0x56]);
        assert!(nic.send_packet(&[0u8; 64]).is_err());
        nic.initialized = true;
        assert!(nic.send_packet(&[0u8; 10]).is_err());
        assert!(nic.send_packet(&[0u8; 64]).is_ok());
        assert_eq!(nic.tx_count, 1);
    }

    #[test]
    fn test_virtio_net_hdr_size_and_eth_frame_builder() {
        assert_eq!(core::mem::size_of::<VirtioNetHdr>(), 12);
        assert!(!validate_mac_non_zero(&[0u8; 6]));
        assert!(validate_mac_non_zero(&[0x52, 0x54, 0, 0, 0, 1]));

        let mut frame = [0u8; 128];
        let len = build_eth_frame(
            [0xFF; 6],
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x56],
            0x88B5,
            &[0xAAu8; 46],
            &mut frame,
        )
        .unwrap();
        assert_eq!(len, 60);
        assert_eq!(&frame[12..14], &[0x88, 0xB5]);
    }
}
