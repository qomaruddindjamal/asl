use asl_net::tcp::{
    RttEstimator, TcpConnection, TcpConnectionTable, TcpHeader, TcpState, TCP_FLAG_ACK,
    TCP_FLAG_SYN,
};
use core::sync::atomic::{AtomicBool, Ordering};

fn make_seg(src_port: u16, dst_port: u16, seq: u32, ack: u32, flags: u8, payload: &'static [u8]) -> TcpHeader<'static> {
    TcpHeader {
        src_port,
        dst_port,
        seq_num: seq,
        ack_num: ack,
        data_offset: 5,
        flags,
        window: 4096,
        payload,
    }
}

#[test]
fn test_three_way_handshake_and_fin_close() {
    let mut c = TcpConnection::new(40000);
    assert_eq!(c.state, TcpState::Closed);
    c.connect(18080).unwrap();
    assert_eq!(c.state, TcpState::SynSent);
    let syn_ack = make_seg(18080, 40000, 5000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    assert_eq!(c.state, TcpState::Established);
    assert_eq!(c.rcv_nxt, 5001);
    c.close().unwrap();
    assert_eq!(c.state, TcpState::FinWait1);
}

#[test]
fn test_invalid_syn_ack_rejected() {
    let mut c = TcpConnection::new(40000);
    c.connect(18080).unwrap();
    let bad_ack = make_seg(18080, 40000, 5000, c.snd_nxt.wrapping_add(10), TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    let _ = c.on_segment(&bad_ack);
    assert_ne!(c.state, TcpState::Established);
}

#[test]
fn test_u32_seq_wraparound_arithmetic() {
    let base: u32 = u32::MAX - 4;
    let advanced = base.wrapping_add(10);
    assert_eq!(advanced, 5);
    assert_eq!(advanced.wrapping_sub(base), 10);
}

#[test]
fn test_rtt_estimator_and_conn_rto_deadline() {
    let rtt = RttEstimator::new(100);
    assert!(rtt.rto_ticks >= 100);
    let mut c = TcpConnection::new(40000);
    c.connect(18080).unwrap();
    let d0 = c.rto_deadline(100);
    assert!(d0 > 100);
    let _ = c.on_rto_expired(d0);
    let d1 = c.rto_deadline(d0);
    assert!(d1 >= d0);
}

#[test]
fn test_connection_table_simultaneous_and_exhaustion() {
    let mut table: TcpConnectionTable<2> = TcpConnectionTable::new();
    let h1 = table.alloc(40001).expect("slot 1");
    let h2 = table.alloc(40002).expect("slot 2");
    assert_ne!(h1, h2);
    assert!(table.alloc(40003).is_none());
    let _ = table.close(h1);
    assert!(table.get_mut(h1).is_none());
    let h3 = table.alloc(40004).expect("reused slot");
    assert_ne!(h3, h1);
}

#[test]
fn test_poll_reentrancy_guard_releases_on_early_return() {
    static IN_PROGRESS: AtomicBool = AtomicBool::new(false);
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            IN_PROGRESS.store(false, Ordering::Release);
        }
    }
    let try_poll = |early_ret: bool| -> bool {
        if IN_PROGRESS.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            return false;
        }
        let _g = Guard;
        if early_ret {
            return true;
        }
        true
    };
    assert!(try_poll(true));
    assert!(!IN_PROGRESS.load(Ordering::Acquire));
    assert!(try_poll(false));
    assert!(!IN_PROGRESS.load(Ordering::Acquire));
}

#[test]
fn test_duplicate_syn_ack_ignored_when_established() {
    let mut c = TcpConnection::new(40000);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 40000, 5000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    assert_eq!(c.state, TcpState::Established);
    let rcv_before = c.rcv_nxt;
    let _ = c.on_segment(&syn_ack);
    assert_eq!(c.state, TcpState::Established);
    assert_eq!(c.rcv_nxt, rcv_before);
}

#[test]
fn test_duplicate_ack_in_established_stays_stable() {
    let mut c = TcpConnection::new(40000);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 40000, 5000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    let dup_ack = make_seg(18080, 40000, 5001, c.snd_nxt, TCP_FLAG_ACK, &[]);
    let _ = c.on_segment(&dup_ack);
    assert_eq!(c.state, TcpState::Established);
}

#[test]
fn test_unexpected_fin_in_closed_does_not_panic_or_open() {
    let mut c = TcpConnection::new(40000);
    assert_eq!(c.state, TcpState::Closed);
    let fin = make_seg(18080, 40000, 999, 0, asl_net::tcp::TCP_FLAG_FIN | TCP_FLAG_ACK, &[]);
    let _ = c.on_segment(&fin);
    assert_ne!(c.state, TcpState::Established);
}

#[test]
fn test_simultaneous_close_from_fin_wait_1() {
    let mut c = TcpConnection::new(40000);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 40000, 5000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    c.close().unwrap();
    assert_eq!(c.state, TcpState::FinWait1);
    let peer_fin = make_seg(18080, 40000, 5001, c.snd_nxt, asl_net::tcp::TCP_FLAG_FIN, &[]);
    let _ = c.on_segment(&peer_fin);
    assert_ne!(c.state, TcpState::Established);
}

#[test]
fn test_independent_dual_connections_and_stale_handle_after_reuse() {
    let mut table: TcpConnectionTable<2> = TcpConnectionTable::new();
    let h1 = table.alloc(41001).expect("h1");
    let h2 = table.alloc(41002).expect("h2");
    table.get_mut(h1).unwrap().connect(18080).unwrap();
    table.get_mut(h2).unwrap().connect(18081).unwrap();
    let s1 = table.get_mut(h1).unwrap().snd_nxt;
    let s2 = table.get_mut(h2).unwrap().snd_nxt;
    let sa1 = make_seg(18080, 41001, 100, s1, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    table.get_mut(h1).unwrap().on_segment(&sa1).unwrap();
    assert_eq!(table.get_mut(h1).unwrap().state, TcpState::Established);
    assert_eq!(table.get_mut(h2).unwrap().state, TcpState::SynSent);
    assert_eq!(table.get_mut(h2).unwrap().snd_nxt, s2);
    let _ = table.close(h1);
    let h3 = table.alloc(41003).expect("h3");
    assert_ne!(h3, h1);
    assert!(table.get_mut(h1).is_none());
    assert!(table.get_mut(h3).is_some());
}

#[test]
fn test_poll_reentrancy_blocks_competing_entry() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    assert!(BUSY.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok());
    // Competing call while active must fail to acquire
    assert!(BUSY.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err());
    BUSY.store(false, Ordering::Release);
    // Subsequent call after release succeeds
    assert!(BUSY.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok());
    BUSY.store(false, Ordering::Release);
}

#[test]
fn test_out_of_order_segment_does_not_skip_gap() {
    let mut c = TcpConnection::new(42000);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 42000, 1000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    assert_eq!(c.state, TcpState::Established);
    let expected_rcv = c.rcv_nxt;
    // Inject segment ahead of expected sequence number (missing gap)
    let ooo = make_seg(18080, 42000, expected_rcv.wrapping_add(10), c.snd_nxt, TCP_FLAG_ACK, b"GAP");
    let _ = c.on_segment(&ooo);
    assert_eq!(c.rcv_nxt, expected_rcv);
    assert_eq!(c.state, TcpState::Established);
}

#[test]
fn test_timer_event_after_teardown_cannot_resurrect_connection() {
    let mut table: TcpConnectionTable<2> = TcpConnectionTable::new();
    let h = table.alloc(42001).expect("alloc");
    let c = table.get_mut(h).unwrap();
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 42001, 2000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    let _ = table.close(h);
    // Closed handle must not be accessible for timer dispatch
    assert!(table.get_mut(h).is_none());
}

#[test]
fn test_missing_segment_recovery_and_duplicate_rejection() {
    let mut c = TcpConnection::new(43000);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 43000, 1000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    assert_eq!(c.rcv_nxt, 1001);

    // 1. Out-of-order segment (gap at 1001..1005) must be rejected without advancing rcv_nxt
    let ooo = make_seg(18080, 43000, 1005, c.snd_nxt, TCP_FLAG_ACK, b"WORLD");
    assert!(c.on_segment(&ooo).is_err());
    assert_eq!(c.rcv_nxt, 1001);
    assert_eq!(c.rx_len, 0);

    // 2. Missing segment arrives -> accepted, rcv_nxt advances to 1005
    let seg1 = make_seg(18080, 43000, 1001, c.snd_nxt, TCP_FLAG_ACK, b"TEST");
    assert!(c.on_segment(&seg1).is_ok());
    assert_eq!(c.rcv_nxt, 1005);
    assert_eq!(c.rx_len, 4);

    // 3. Duplicate of seg1 must be rejected without duplicating payload
    assert!(c.on_segment(&seg1).is_err());
    assert_eq!(c.rcv_nxt, 1005);
    assert_eq!(c.rx_len, 4);

    // 4. Retransmitted seg2 (now in-order) is accepted
    assert!(c.on_segment(&ooo).is_ok());
    assert_eq!(c.rcv_nxt, 1010);
    assert_eq!(c.rx_len, 9);
}

#[test]
fn test_rx_window_exhaustion_prevents_overflow() {
    let mut c = TcpConnection::new(43001);
    c.connect(18080).unwrap();
    let syn_ack = make_seg(18080, 43001, 2000, c.snd_nxt, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]);
    c.on_segment(&syn_ack).unwrap();
    let rcv0 = c.rcv_nxt;
    // Feed a single chunk larger than TCP_BUF_CAP (512 or 2048); must fail cleanly
    let big = [0xABu8; 4096];
    let seg = TcpHeader {
        src_port: 18080,
        dst_port: 43001,
        seq_num: rcv0,
        ack_num: c.snd_nxt,
        data_offset: 5,
        flags: TCP_FLAG_ACK,
        window: 4096,
        payload: &big,
    };
    assert_eq!(c.on_segment(&seg), Err(asl_net::NetError::ResourceExhausted));
    assert_eq!(c.rcv_nxt, rcv0);
    assert_eq!(c.rx_len, 0);
}
