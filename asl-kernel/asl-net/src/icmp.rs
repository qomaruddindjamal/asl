//! ICMP (Internet Control Message Protocol) Echo Request/Reply

use crate::{internet_checksum, NetError};

pub const ICMP_MIN_LEN: usize = 8;
pub const ICMP_ECHO_REPLY: u8 = 0;
pub const ICMP_ECHO_REQUEST: u8 = 8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IcmpPacket<'a> {
    pub msg_type: u8,
    pub code: u8,
    pub checksum: u16,
    pub identifier: u16,
    pub sequence: u16,
    pub payload: &'a [u8],
}

impl<'a> IcmpPacket<'a> {
    pub fn parse(buf: &'a [u8]) -> Result<Self, NetError> {
        if buf.len() < ICMP_MIN_LEN {
            return Err(NetError::BufferTooSmall);
        }
        if internet_checksum(buf) != 0 {
            return Err(NetError::InvalidChecksum);
        }
        Ok(Self {
            msg_type: buf[0],
            code: buf[1],
            checksum: u16::from_be_bytes([buf[2], buf[3]]),
            identifier: u16::from_be_bytes([buf[4], buf[5]]),
            sequence: u16::from_be_bytes([buf[6], buf[7]]),
            payload: &buf[ICMP_MIN_LEN..],
        })
    }

    pub fn serialize_echo(
        msg_type: u8,
        identifier: u16,
        sequence: u16,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total = ICMP_MIN_LEN.checked_add(payload.len()).ok_or(NetError::PacketTooLarge)?;
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[0] = msg_type;
        out[1] = 0;
        out[2..4].copy_from_slice(&[0, 0]);
        out[4..6].copy_from_slice(&identifier.to_be_bytes());
        out[6..8].copy_from_slice(&sequence.to_be_bytes());
        out[8..total].copy_from_slice(payload);
        let csum = internet_checksum(&out[..total]);
        out[2..4].copy_from_slice(&csum.to_be_bytes());
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icmp_echo_roundtrip() {
        let mut buf = [0u8; 32];
        let len = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 42, 1, b"ping", &mut buf).unwrap();
        let pkt = IcmpPacket::parse(&buf[..len]).unwrap();
        assert_eq!(pkt.msg_type, ICMP_ECHO_REQUEST);
        assert_eq!(pkt.identifier, 42);
        assert_eq!(pkt.sequence, 1);
        assert_eq!(pkt.payload, b"ping");
    }
}

// -----------------------------------------------------------------------------
// V107-NET-HARDEN-001 (Phase N.2): Bounded-Memory Ping Command & Statistics
// -----------------------------------------------------------------------------

pub const PING_DEFAULT_COUNT: u32 = 20;
pub const PING_STOP_CTRL_X: u8 = 0x18;
pub const PING_STOP_CTRL_C: u8 = 0x03;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PingMode {
    Count(u32),
    Continuous,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PingCommand {
    pub target_ip: [u8; 4],
    pub mode: PingMode,
}

/// Parse an IPv4 dotted-quad string strictly (`0..=255`, no leading/trailing garbage).
pub fn parse_ipv4_str(s: &str) -> Option<[u8; 4]> {
    let mut out = [0u8; 4];
    let mut idx = 0usize;
    for part in s.split('.') {
        if idx >= 4 || part.is_empty() || part.len() > 3 {
            return None;
        }
        let mut val: u16 = 0;
        for b in part.bytes() {
            if !b.is_ascii_digit() {
                return None;
            }
            val = val * 10 + (b - b'0') as u16;
        }
        if val > 255 {
            return None;
        }
        out[idx] = val as u8;
        idx += 1;
    }
    if idx == 4 { Some(out) } else { None }
}

/// Parse `ping <IPv4>`, `ping -c <N> <IPv4>`, or `ping -t <IPv4>`.
pub fn parse_ping_command(args: &str) -> Result<PingCommand, &'static str> {
    let mut parts = args.split_ascii_whitespace();
    let first = parts.next().ok_or("usage: ping [-c N | -t] <IPv4>")?;
    match first {
        "-t" => {
            let ip_str = parts.next().ok_or("missing target IPv4")?;
            if parts.next().is_some() {
                return Err("too many arguments");
            }
            let target_ip = parse_ipv4_str(ip_str).ok_or("invalid IPv4 address")?;
            Ok(PingCommand {
                target_ip,
                mode: PingMode::Continuous,
            })
        }
        "-c" => {
            let cnt_str = parts.next().ok_or("missing count after -c")?;
            let ip_str = parts.next().ok_or("missing target IPv4")?;
            if parts.next().is_some() {
                return Err("too many arguments");
            }
            let mut count: u32 = 0;
            if cnt_str.is_empty() {
                return Err("invalid packet count");
            }
            for b in cnt_str.bytes() {
                if !b.is_ascii_digit() {
                    return Err("invalid packet count");
                }
                count = count
                    .checked_mul(10)
                    .and_then(|v| v.checked_add((b - b'0') as u32))
                    .ok_or("packet count overflow")?;
            }
            if count == 0 {
                return Err("packet count must be >= 1");
            }
            let target_ip = parse_ipv4_str(ip_str).ok_or("invalid IPv4 address")?;
            Ok(PingCommand {
                target_ip,
                mode: PingMode::Count(count),
            })
        }
        ip_str => {
            if parts.next().is_some() {
                return Err("too many arguments");
            }
            let target_ip = parse_ipv4_str(ip_str).ok_or("invalid IPv4 address")?;
            Ok(PingCommand {
                target_ip,
                mode: PingMode::Count(PING_DEFAULT_COUNT),
            })
        }
    }
}

/// Returns `true` for approved continuous-ping cancellation bytes (`CTRL+X` or `CTRL+C`).
pub const fn is_ping_stop_byte(b: u8) -> bool {
    b == PING_STOP_CTRL_X || b == PING_STOP_CTRL_C
}

/// Fixed-size incremental ping statistics (O(1) memory, safe for unbounded `-t` monitoring).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct PingStats {
    pub transmitted: u64,
    pub received: u64,
    pub min_rtt_ms: u64,
    pub max_rtt_ms: u64,
    pub sum_rtt_ms: u64,
}

impl PingStats {
    pub const fn new() -> Self {
        Self {
            transmitted: 0,
            received: 0,
            min_rtt_ms: u64::MAX,
            max_rtt_ms: 0,
            sum_rtt_ms: 0,
        }
    }

    pub fn record_tx(&mut self) {
        self.transmitted = self.transmitted.saturating_add(1);
    }

    pub fn record_rx(&mut self, rtt_ms: u64) {
        self.received = self.received.saturating_add(1);
        if rtt_ms < self.min_rtt_ms {
            self.min_rtt_ms = rtt_ms;
        }
        if rtt_ms > self.max_rtt_ms {
            self.max_rtt_ms = rtt_ms;
        }
        self.sum_rtt_ms = self.sum_rtt_ms.saturating_add(rtt_ms);
    }

    pub fn loss_percent(&self) -> u64 {
        if self.transmitted == 0 {
            return 0;
        }
        let lost = self.transmitted.saturating_sub(self.received);
        (lost.saturating_mul(100)) / self.transmitted
    }

    pub fn avg_rtt_ms(&self) -> u64 {
        if self.received == 0 {
            0
        } else {
            self.sum_rtt_ms / self.received
        }
    }

    pub fn effective_min_rtt_ms(&self) -> u64 {
        if self.received == 0 { 0 } else { self.min_rtt_ms }
    }
}

#[cfg(test)]
mod v107_ping_tests {
    use super::*;

    #[test]
    fn test_parse_ping_command_variants_and_errors() {
        assert_eq!(
            parse_ping_command("8.8.8.8"),
            Ok(PingCommand {
                target_ip: [8, 8, 8, 8],
                mode: PingMode::Count(20),
            })
        );
        assert_eq!(
            parse_ping_command("-c 20 10.0.2.2"),
            Ok(PingCommand {
                target_ip: [10, 0, 2, 2],
                mode: PingMode::Count(20),
            })
        );
        assert_eq!(
            parse_ping_command("-t 8.8.8.8"),
            Ok(PingCommand {
                target_ip: [8, 8, 8, 8],
                mode: PingMode::Continuous,
            })
        );
        assert!(parse_ping_command("").is_err());
        assert!(parse_ping_command("-c 0 8.8.8.8").is_err());
        assert!(parse_ping_command("999.1.1.1").is_err());
        assert!(parse_ping_command("-t 8.8.8.8 extra").is_err());
    }

    #[test]
    fn test_ping_stats_and_stop_bytes() {
        let mut s = PingStats::new();
        assert_eq!(s.loss_percent(), 0);
        assert_eq!(s.effective_min_rtt_ms(), 0);
        s.record_tx();
        s.record_rx(24);
        s.record_tx();
        s.record_rx(20);
        s.record_tx();
        s.record_tx(); // 2 lost out of 4 = 50%
        assert_eq!(s.loss_percent(), 50);
        assert_eq!(s.effective_min_rtt_ms(), 20);
        assert_eq!(s.max_rtt_ms, 24);
        assert_eq!(s.avg_rtt_ms(), 22);
        assert!(is_ping_stop_byte(PING_STOP_CTRL_X));
        assert!(is_ping_stop_byte(PING_STOP_CTRL_C));
        assert!(!is_ping_stop_byte(b'x'));
    }
}
