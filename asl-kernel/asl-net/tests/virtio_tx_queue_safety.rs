use asl_net::MacAddress;
use asl_net::virtio_net::{VirtioNetDevice, VIRTIO_NET_QUEUE_SIZE};
use asl_net::{NetDevice, NetError};

fn ready_dev() -> VirtioNetDevice {
    let mut dev = VirtioNetDevice::new(MacAddress([0x52, 0x54, 0x00, 0x12, 0x34, 0x56]));
    dev.set_driver_ok(true);
    dev
}

#[test]
fn test_tx_queue_rejects_17th_and_recovers_after_completion() {
    let mut dev = ready_dev();
    for i in 0..VIRTIO_NET_QUEUE_SIZE {
        assert_eq!(dev.transmit(&[i as u8; 4]), Ok(()));
    }
    // 17th submit must fail cleanly without overwriting slot 0
    assert_eq!(dev.transmit(&[0xFF; 4]), Err(NetError::WouldBlock));
    // Invalid slot and duplicate completion rejected
    assert!(dev.complete_tx_slot(VIRTIO_NET_QUEUE_SIZE).is_err());
    assert_eq!(dev.complete_tx_slot(0), Ok(()));
    assert!(dev.complete_tx_slot(0).is_err());
    // After releasing slot 0, submit succeeds again
    assert_eq!(dev.transmit(&[0xAA; 4]), Ok(()));
    // Full again
    assert_eq!(dev.transmit(&[0xBB; 4]), Err(NetError::WouldBlock));
}

#[test]
fn test_tx_queue_repeated_fill_drain_cycles() {
    let mut dev = ready_dev();
    for cycle in 0..3u8 {
        for i in 0..VIRTIO_NET_QUEUE_SIZE {
            assert_eq!(dev.transmit(&[cycle, i as u8]), Ok(()));
        }
        assert_eq!(dev.transmit(&[0xEE]), Err(NetError::WouldBlock));
        for i in 0..VIRTIO_NET_QUEUE_SIZE {
            assert_eq!(dev.complete_tx_slot(i), Ok(()));
        }
    }
}

#[test]
fn test_rx_queue_exhaustion_preserves_existing_16_frames() {
    let mut dev = ready_dev();
    for i in 0..VIRTIO_NET_QUEUE_SIZE {
        assert_eq!(dev.push_rx_frame(&[i as u8; 4]), Ok(()));
    }
    // 17th push must be rejected cleanly
    assert_eq!(dev.push_rx_frame(&[0xFF; 4]), Err(NetError::ResourceExhausted));
    // All 16 frames remain byte-for-byte intact in FIFO order
    let mut out = [0u8; 64];
    for i in 0..VIRTIO_NET_QUEUE_SIZE {
        let n = dev.receive(&mut out).unwrap();
        assert_eq!(n, 4);
        assert_eq!(&out[..4], &[i as u8; 4]);
    }
    assert_eq!(dev.receive(&mut out), Err(NetError::WouldBlock));
}

#[test]
fn test_rx_queue_fifo_ordering() {
    let mut dev = ready_dev();
    let payloads: [&[u8]; 3] = [b"alpha", b"bravo-2", b"charlie-3"];
    for p in payloads {
        assert_eq!(dev.push_rx_frame(p), Ok(()));
    }
    let mut out = [0u8; 64];
    for expected in payloads {
        let n = dev.receive(&mut out).unwrap();
        assert_eq!(&out[..n], expected);
    }
}

#[test]
fn test_rx_buffer_too_small_preserves_slot_ownership() {
    let mut dev = ready_dev();
    assert_eq!(dev.push_rx_frame(b"HELLO-WORLD"), Ok(()));
    let mut tiny = [0u8; 4];
    assert_eq!(dev.receive(&mut tiny), Err(NetError::BufferTooSmall));
    // Slot must still hold the intact frame for a subsequent sufficient receive
    let mut full = [0u8; 64];
    let n = dev.receive(&mut full).unwrap();
    assert_eq!(&full[..n], b"HELLO-WORLD");
    assert_eq!(dev.receive(&mut full), Err(NetError::WouldBlock));
}

#[test]
fn test_rx_queue_repeated_fill_drain_cycles() {
    let mut dev = ready_dev();
    let mut out = [0u8; 64];
    for cycle in 0..4u8 {
        for i in 0..VIRTIO_NET_QUEUE_SIZE {
            assert_eq!(dev.push_rx_frame(&[cycle, i as u8]), Ok(()));
        }
        assert_eq!(dev.push_rx_frame(&[0xEE]), Err(NetError::ResourceExhausted));
        for i in 0..VIRTIO_NET_QUEUE_SIZE {
            let n = dev.receive(&mut out).unwrap();
            assert_eq!(&out[..n], &[cycle, i as u8]);
        }
        assert_eq!(dev.receive(&mut out), Err(NetError::WouldBlock));
    }
}
