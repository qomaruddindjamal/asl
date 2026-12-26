use asl_net::virtio_net::{DescState, RingLifecycle, VRING_QUEUE_SIZE};

const HDR: usize = 10;
const MAX_PKT: usize = 1514;

#[test]
fn test_rx_lifecycle_and_invalid_transitions() {
    let mut ring = RingLifecycle::new();
    let d = ring.reserve().unwrap();
    assert_eq!(ring.state(d), Some(DescState::Reserved));
    // Premature reclaim while Reserved must fail
    assert!(ring.reclaim(d).is_err());
    // Publish transitions to DeviceOwned
    assert_eq!(ring.publish(d), Ok(0));
    assert_eq!(ring.state(d), Some(DescState::DeviceOwned));
    // Double publish and premature reclaim while DeviceOwned must fail
    assert!(ring.publish(d).is_err());
    assert!(ring.reclaim(d).is_err());
    // Invalid len and invalid ID must fail without mutating state
    assert_eq!(ring.complete_rx(d as u32, HDR as u32, HDR, MAX_PKT), None);
    assert_eq!(ring.complete_rx(256, 64, HDR, MAX_PKT), None);
    assert_eq!(ring.state(d), Some(DescState::DeviceOwned));
    // Valid completion -> Completed -> duplicate rejected
    assert_eq!(ring.complete_rx(d as u32, 64, HDR, MAX_PKT), Some((d, 64)));
    assert_eq!(ring.complete_rx(d as u32, 64, HDR, MAX_PKT), None);
    // Reclaim -> Free -> duplicate reclaim rejected
    assert!(ring.reclaim(d).is_ok());
    assert_eq!(ring.state(d), Some(DescState::Free));
    assert!(ring.reclaim(d).is_err());
}

#[test]
fn test_tx_lifecycle_exhaustion_and_recovery() {
    let mut ring = RingLifecycle::new();
    for i in 0..VRING_QUEUE_SIZE {
        let d = ring.reserve().expect("slot");
        assert_eq!(ring.publish(d), Ok(i));
    }
    // Queue full
    assert!(ring.reserve().is_none());
    // Complete and reclaim out of order
    assert_eq!(ring.complete_tx(255), Some(255));
    assert!(ring.reclaim(255).is_ok());
    // Recover one slot
    let reused = ring.reserve().expect("reused");
    assert_eq!(reused, 255);
}

#[test]
fn test_stress_multiple_full_rotations_and_wrap() {
    let mut ring = RingLifecycle::new();
    for _ in 0..4 {
        for _ in 0..VRING_QUEUE_SIZE {
            let d = ring.reserve().unwrap();
            let _ = ring.publish(d).unwrap();
            assert_eq!(ring.complete_tx(d as u32), Some(d));
            assert!(ring.reclaim(d).is_ok());
        }
    }
    assert_eq!(ring.avail_idx, (4 * VRING_QUEUE_SIZE) as u16);
    assert_eq!(ring.used_idx, (4 * VRING_QUEUE_SIZE) as u16);
}

#[test]
fn test_split_ring_device_complete_and_consume_rx_out_of_order() {
    let mut ring = RingLifecycle::new();
    let d0 = ring.reserve().unwrap();
    let d1 = ring.reserve().unwrap();
    assert_eq!(ring.publish(d0), Ok(0));
    assert_eq!(ring.publish(d1), Ok(1));
    assert_eq!(ring.avail_slot(0), Some(d0));
    assert_eq!(ring.avail_slot(1), Some(d1));

    // Device completes d1 before d0 (out of order)
    assert_eq!(ring.device_complete(d1 as u32, 64), Ok(0));
    // Must stay DeviceOwned until driver consumes
    assert_eq!(ring.state(d1), Some(DescState::DeviceOwned));
    // Duplicate pending completion rejected
    assert!(ring.device_complete(d1 as u32, 64).is_err());
    assert_eq!(ring.device_complete(d0 as u32, 128), Ok(1));
    assert_eq!(ring.device_used_idx, 2);
    assert_eq!(ring.last_used_idx, 0);

    // Consuming preserves device completion order: d1 then d0
    assert_eq!(ring.consume_used_rx(HDR, MAX_PKT), Some((d1, 64)));
    assert_eq!(ring.state(d1), Some(DescState::Completed));
    assert_eq!(ring.consume_used_rx(HDR, MAX_PKT), Some((d0, 128)));
    assert_eq!(ring.state(d0), Some(DescState::Completed));
    // Empty used ring returns None
    assert_eq!(ring.consume_used_rx(HDR, MAX_PKT), None);
    assert!(ring.reclaim(d1).is_ok());
    assert!(ring.reclaim(d0).is_ok());
}

#[test]
fn test_split_ring_tx_zero_len_and_full_used_ring() {
    let mut ring = RingLifecycle::new();
    for _ in 0..VRING_QUEUE_SIZE {
        let d = ring.reserve().unwrap();
        let _ = ring.publish(d).unwrap();
        assert!(ring.device_complete(d as u32, 0).is_ok());
    }
    assert!(ring.reserve().is_none());
    // Consume all TX completions without RX length restriction
    for i in 0..VRING_QUEUE_SIZE {
        assert_eq!(ring.consume_used_tx(), Some(i as u16));
        assert!(ring.reclaim(i as u16).is_ok());
    }
    assert_eq!(ring.consume_used_tx(), None);
}

#[test]
fn test_true_u16_max_wraparound_all_indices() {
    let mut ring = RingLifecycle::new();
    let total = (u16::MAX as usize) + 5; // 65540 iterations: wraps 65535 -> 0 -> 3
    for i in 0..total {
        let d = ring.reserve().unwrap();
        let expected_slot = i % VRING_QUEUE_SIZE;
        assert_eq!(ring.publish(d), Ok(expected_slot));
        assert_eq!(ring.avail_slot(expected_slot), Some(d));
        assert_eq!(ring.device_complete(d as u32, 64), Ok(expected_slot));
        assert_eq!(ring.consume_used_rx(HDR, MAX_PKT), Some((d, 64)));
        assert!(ring.reclaim(d).is_ok());
    }
    assert_eq!(ring.avail_idx, 4);
    assert_eq!(ring.device_used_idx, 4);
    assert_eq!(ring.last_used_idx, 4);
}

#[test]
fn test_full_capacity_and_zero_mutation_on_rejected_ops() {
    let mut ring = RingLifecycle::new();
    for i in 0..VRING_QUEUE_SIZE {
        let d = ring.reserve().unwrap();
        assert_eq!(ring.publish(d), Ok(i));
    }
    // 257th reservation rejected
    assert!(ring.reserve().is_none());
    // Invalid IDs leave indices untouched
    let (a, du, lu) = (ring.avail_idx, ring.device_used_idx, ring.last_used_idx);
    assert!(ring.publish(256).is_err());
    assert!(ring.device_complete(256, 64).is_err());
    assert!(ring.reclaim(256).is_err());
    assert!(ring.reclaim(0).is_err());
    assert_eq!((ring.avail_idx, ring.device_used_idx, ring.last_used_idx), (a, du, lu));
    // Fill used ring with 256 unconsumed completions
    for i in 0..VRING_QUEUE_SIZE {
        assert!(ring.device_complete(i as u32, 64).is_ok());
    }
    // 257th completion rejected
    assert!(ring.device_complete(0, 64).is_err());
    assert_eq!(ring.device_used_idx.wrapping_sub(ring.last_used_idx), VRING_QUEUE_SIZE as u16);
}
