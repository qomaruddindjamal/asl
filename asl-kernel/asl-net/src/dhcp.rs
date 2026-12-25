//! DHCP Client State Machine, Lease Acquisition, and Renewal

use crate::ipv4::Ipv4Address;
use crate::NetError;

pub const DHCP_CLIENT_PORT: u16 = 68;
pub const DHCP_SERVER_PORT: u16 = 67;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DhcpState {
    Init,
    Selecting,
    Requesting,
    Bound,
    Renewing,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DhcpLease {
    pub assigned_ip: Ipv4Address,
    pub subnet_mask: Ipv4Address,
    pub gateway: Ipv4Address,
    pub server_ip: Ipv4Address,
    pub lease_ticks: u64,
    pub acquired_at_tick: u64,
}

pub struct DhcpClient {
    pub state: DhcpState,
    pub xid: u32,
    pub lease: Option<DhcpLease>,
    pub retry_count: u8,
}

impl DhcpClient {
    pub const fn new(xid: u32) -> Self {
        Self {
            state: DhcpState::Init,
            xid,
            lease: None,
            retry_count: 0,
        }
    }

    pub fn start_discover(&mut self) -> Result<(), NetError> {
        if self.state != DhcpState::Init {
            return Err(NetError::InvalidState);
        }
        self.state = DhcpState::Selecting;
        self.retry_count = 0;
        Ok(())
    }

    pub fn on_offer(&mut self, xid: u32) -> Result<(), NetError> {
        if self.state != DhcpState::Selecting || xid != self.xid {
            return Err(NetError::InvalidState);
        }
        self.state = DhcpState::Requesting;
        Ok(())
    }

    pub fn on_ack(&mut self, xid: u32, lease: DhcpLease) -> Result<(), NetError> {
        if (self.state != DhcpState::Requesting && self.state != DhcpState::Renewing)
            || xid != self.xid
        {
            return Err(NetError::InvalidState);
        }
        self.lease = Some(lease);
        self.state = DhcpState::Bound;
        self.retry_count = 0;
        Ok(())
    }

    pub fn check_lease_tick(&mut self, now_tick: u64) {
        if self.state == DhcpState::Bound {
            if let Some(lease) = self.lease {
                let elapsed = now_tick.saturating_sub(lease.acquired_at_tick);
                if elapsed >= lease.lease_ticks {
                    self.state = DhcpState::Init;
                    self.lease = None;
                } else if elapsed >= lease.lease_ticks / 2 {
                    self.state = DhcpState::Renewing;
                }
            }
        }
    }

    pub fn on_timeout(&mut self, max_retries: u8) -> Result<(), NetError> {
        self.retry_count = self.retry_count.saturating_add(1);
        if self.retry_count > max_retries {
            self.state = DhcpState::Init;
            return Err(NetError::ResourceExhausted);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dhcp_lease_lifecycle_and_timeout() {
        let mut client = DhcpClient::new(0x1234_5678);
        client.start_discover().unwrap();
        assert_eq!(client.state, DhcpState::Selecting);

        client.on_offer(0x1234_5678).unwrap();
        assert_eq!(client.state, DhcpState::Requesting);

        let lease = DhcpLease {
            assigned_ip: Ipv4Address([10, 0, 2, 15]),
            subnet_mask: Ipv4Address([255, 255, 255, 0]),
            gateway: Ipv4Address([10, 0, 2, 2]),
            server_ip: Ipv4Address([10, 0, 2, 2]),
            lease_ticks: 1000,
            acquired_at_tick: 100,
        };
        client.on_ack(0x1234_5678, lease).unwrap();
        assert_eq!(client.state, DhcpState::Bound);

        client.check_lease_tick(600);
        assert_eq!(client.state, DhcpState::Renewing);
    }
}

pub const DHCP_MAGIC_COOKIE: [u8; 4] = [99, 130, 83, 99];
pub const DHCP_MSG_DISCOVER: u8 = 1;
pub const DHCP_MSG_OFFER: u8 = 2;
pub const DHCP_MSG_REQUEST: u8 = 3;
pub const DHCP_MSG_ACK: u8 = 5;
pub const DHCP_MIN_PACKET_LEN: usize = 240;

impl DhcpClient {
    pub fn build_discover(xid: u32, mac: [u8; 6], out: &mut [u8]) -> Result<usize, NetError> {
        let total = 244;
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[..total].fill(0);
        out[0] = 1; // BOOTREQUEST
        out[1] = 1; // Ethernet
        out[2] = 6; // HLEN
        out[4..8].copy_from_slice(&xid.to_be_bytes());
        out[10..12].copy_from_slice(&0x8000u16.to_be_bytes()); // Broadcast flag
        out[28..34].copy_from_slice(&mac);
        out[236..240].copy_from_slice(&DHCP_MAGIC_COOKIE);
        out[240..243].copy_from_slice(&[53, 1, DHCP_MSG_DISCOVER]);
        out[243] = 255; // End
        Ok(total)
    }

    pub fn build_request(
        xid: u32,
        mac: [u8; 6],
        offered_ip: Ipv4Address,
        server_ip: Ipv4Address,
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total = 256;
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[..total].fill(0);
        out[0] = 1;
        out[1] = 1;
        out[2] = 6;
        out[4..8].copy_from_slice(&xid.to_be_bytes());
        out[10..12].copy_from_slice(&0x8000u16.to_be_bytes());
        out[28..34].copy_from_slice(&mac);
        out[236..240].copy_from_slice(&DHCP_MAGIC_COOKIE);
        out[240..243].copy_from_slice(&[53, 1, DHCP_MSG_REQUEST]);
        out[243..249].copy_from_slice(&[50, 4, offered_ip.0[0], offered_ip.0[1], offered_ip.0[2], offered_ip.0[3]]);
        out[249..255].copy_from_slice(&[54, 4, server_ip.0[0], server_ip.0[1], server_ip.0[2], server_ip.0[3]]);
        out[255] = 255;
        Ok(total)
    }

    pub fn parse_reply(expected_xid: u32, buf: &[u8]) -> Result<(u8, DhcpLease), NetError> {
        if buf.len() < DHCP_MIN_PACKET_LEN || buf[0] != 2 {
            return Err(NetError::MalformedHeader);
        }
        let xid = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        if xid != expected_xid || buf[236..240] != DHCP_MAGIC_COOKIE {
            return Err(NetError::InvalidState);
        }
        let assigned_ip = Ipv4Address([buf[16], buf[17], buf[18], buf[19]]);
        let mut server_ip = Ipv4Address([buf[20], buf[21], buf[22], buf[23]]);
        let mut subnet_mask = Ipv4Address([255, 255, 255, 0]);
        let mut gateway = Ipv4Address([0, 0, 0, 0]);
        let mut lease_secs = 3600u64;
        let mut msg_type = 0u8;

        let mut i = 240usize;
        while i < buf.len() {
            let opt = buf[i];
            if opt == 255 {
                break;
            }
            if opt == 0 {
                i += 1;
                continue;
            }
            if i + 1 >= buf.len() {
                break;
            }
            let len = buf[i + 1] as usize;
            if i + 2 + len > buf.len() {
                break;
            }
            let val = &buf[i + 2..i + 2 + len];
            match opt {
                53 if len == 1 => msg_type = val[0],
                1 if len == 4 => subnet_mask = Ipv4Address([val[0], val[1], val[2], val[3]]),
                3 if len >= 4 => gateway = Ipv4Address([val[0], val[1], val[2], val[3]]),
                51 if len == 4 => {
                    lease_secs = u32::from_be_bytes([val[0], val[1], val[2], val[3]]) as u64
                }
                54 if len == 4 => server_ip = Ipv4Address([val[0], val[1], val[2], val[3]]),
                _ => {}
            }
            i += 2 + len;
        }
        if msg_type == 0 {
            return Err(NetError::MalformedHeader);
        }
        Ok((
            msg_type,
            DhcpLease {
                assigned_ip,
                subnet_mask,
                gateway,
                server_ip,
                lease_ticks: lease_secs,
                acquired_at_tick: 0,
            },
        ))
    }
}
