//! Bounded Socket API for UDP and TCP

use crate::tcp::TcpConnection;
use crate::NetError;

pub const MAX_SOCKETS: usize = 8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SocketKind {
    Udp,
    Tcp,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct SocketHandle(pub usize);

struct SocketSlot {
    in_use: bool,
    kind: SocketKind,
    local_port: u16,
    tcp: Option<TcpConnection>,
}

impl SocketSlot {
    const fn empty() -> Self {
        Self {
            in_use: false,
            kind: SocketKind::Udp,
            local_port: 0,
            tcp: None,
        }
    }
}

pub struct SocketTable {
    slots: [SocketSlot; MAX_SOCKETS],
}

impl SocketTable {
    pub const fn new() -> Self {
        Self {
            slots: [const { SocketSlot::empty() }; MAX_SOCKETS],
        }
    }

    pub fn open(&mut self, kind: SocketKind, local_port: u16) -> Result<SocketHandle, NetError> {
        for slot in &self.slots {
            if slot.in_use && slot.kind == kind && slot.local_port == local_port && local_port != 0 {
                return Err(NetError::PortInUse);
            }
        }
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if !slot.in_use {
                slot.in_use = true;
                slot.kind = kind;
                slot.local_port = local_port;
                slot.tcp = if kind == SocketKind::Tcp {
                    Some(TcpConnection::new(local_port))
                } else {
                    None
                };
                return Ok(SocketHandle(idx));
            }
        }
        Err(NetError::ResourceExhausted)
    }

    pub fn close(&mut self, handle: SocketHandle) -> Result<(), NetError> {
        let slot = self.slots.get_mut(handle.0).ok_or(NetError::NotFound)?;
        if !slot.in_use {
            return Err(NetError::NotFound);
        }
        slot.in_use = false;
        slot.local_port = 0;
        slot.tcp = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_socket_table_open_close_and_exhaustion() {
        let mut table = SocketTable::new();
        let h0 = table.open(SocketKind::Udp, 5000).unwrap();
        assert_eq!(table.open(SocketKind::Udp, 5000), Err(NetError::PortInUse));

        for p in 5001..5008 {
            table.open(SocketKind::Tcp, p).unwrap();
        }
        assert_eq!(table.open(SocketKind::Udp, 6000), Err(NetError::ResourceExhausted));

        table.close(h0).unwrap();
        assert!(table.open(SocketKind::Udp, 5000).is_ok());
    }
}
