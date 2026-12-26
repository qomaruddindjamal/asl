use asl_net::virtio_net::{next_ring_slot, validate_rx_completion, VRING_QUEUE_SIZE};

const HDR: usize = 10;
const MAX_PKT: usize = 1514;

#[test] fn t01_ring_slot_zero() { assert_eq!(next_ring_slot(0), 0); }
#[test] fn t02_ring_slot_normal() { assert_eq!(next_ring_slot(42), 42); }
#[test] fn t03_ring_slot_255() { assert_eq!(next_ring_slot(255), 255); }
#[test] fn t04_ring_slot_256_wraps() { assert_eq!(next_ring_slot(256), 0); }
#[test] fn t05_ring_slot_u16_max_wraps() { assert_eq!(next_ring_slot(u16::MAX), (u16::MAX as usize) % VRING_QUEUE_SIZE); }
#[test] fn t06_valid_desc_id() { assert_eq!(validate_rx_completion(5, 64, HDR, MAX_PKT), Some((5, 64))); }
#[test] fn t07_valid_desc_id_255() { assert_eq!(validate_rx_completion(255, 64, HDR, MAX_PKT), Some((255, 64))); }
#[test] fn t08_invalid_desc_id_256() { assert_eq!(validate_rx_completion(256, 64, HDR, MAX_PKT), None); }
#[test] fn t09_invalid_desc_id_u32_max() { assert_eq!(validate_rx_completion(u32::MAX, 64, HDR, MAX_PKT), None); }
#[test] fn t10_len_equal_hdr_rejected() { assert_eq!(validate_rx_completion(0, HDR as u32, HDR, MAX_PKT), None); }
#[test] fn t11_len_min_valid() { assert_eq!(validate_rx_completion(0, (HDR + 1) as u32, HDR, MAX_PKT), Some((0, HDR + 1))); }
#[test] fn t12_len_max_valid() { assert_eq!(validate_rx_completion(0, (HDR + MAX_PKT) as u32, HDR, MAX_PKT), Some((0, HDR + MAX_PKT))); }
#[test] fn t13_len_exceeds_max_rejected() { assert_eq!(validate_rx_completion(0, (HDR + MAX_PKT + 1) as u32, HDR, MAX_PKT), None); }
#[test] fn t14_len_zero_rejected() { assert_eq!(validate_rx_completion(0, 0, HDR, MAX_PKT), None); }
#[test] fn t15_hdr_plus_max_overflow_rejected() { assert_eq!(validate_rx_completion(0, 64, usize::MAX, 1), None); }
