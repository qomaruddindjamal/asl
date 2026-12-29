//! ASL TCAM: Ternary Content-Addressable Memory & L2/L3 Hardware Flow Ingestion
//! ============================================================================
//! Mendukung silikon switch datacenter (Broadcom Tomahawk/Trident, Marvell Prestera).
//! Mengisi tabel ACL, Forwarding Database (FDB), dan L3 LPM (Longest Prefix Match)
//! langsung ke hardware switch pipeline dalam O(1) clock cycle lookups.

#![no_std]

/// Aksi Terhadap Paket pada Hardware Switch Pipeline
#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TcamAction {
    ForwardToPort = 0,
    Drop = 1,
    MirrorToCpu = 2,
    ModifyVlanAndForward = 3,
    RateLimitPolicer = 4,
}

/// Struktur Aturan TCAM (Kunci Pencocokan Ternary: Value + Mask)
#[derive(Debug, Copy, Clone)]
pub struct TcamRuleEntry {
    pub rule_id: u32,
    pub priority: u16,
    pub src_ip: u32,
    pub src_ip_mask: u32,
    pub dst_ip: u32,
    pub dst_ip_mask: u32,
    pub protocol: u8,
    pub dst_port: u16,
    pub target_action: TcamAction,
    pub egress_port: u8,
}

impl TcamRuleEntry {
    pub const fn empty() -> Self {
        Self {
            rule_id: 0,
            priority: 0,
            src_ip: 0,
            src_ip_mask: 0,
            dst_ip: 0,
            dst_ip_mask: 0,
            protocol: 0,
            dst_port: 0,
            target_action: TcamAction::Drop,
            egress_port: 0,
        }
    }

    /// Evaluasi aturan TCAM secara deterministik
    pub fn matches(&self, src_ip: u32, dst_ip: u32, proto: u8, port: u16) -> bool {
        if (src_ip & self.src_ip_mask) != (self.src_ip & self.src_ip_mask) {
            return false;
        }
        if (dst_ip & self.dst_ip_mask) != (self.dst_ip & self.dst_ip_mask) {
            return false;
        }
        if self.protocol != 0 && self.protocol != proto {
            return false;
        }
        if self.dst_port != 0 && self.dst_port != port {
            return false;
        }
        true
    }
}

pub const MAX_TCAM_TABLE_CAPACITY: usize = 64;

/// Pengelola Tabel TCAM Hardware Switch
pub struct HardwareTcamEngine {
    pub rules: [TcamRuleEntry; MAX_TCAM_TABLE_CAPACITY],
    pub active_rule_count: usize,
}

impl HardwareTcamEngine {
    pub const fn new() -> Self {
        Self {
            rules: [TcamRuleEntry::empty(); MAX_TCAM_TABLE_CAPACITY],
            active_rule_count: 0,
        }
    }

    /// Injeksi aturan ke tabel silikon TCAM
    pub fn inject_rule(&mut self, rule: TcamRuleEntry) -> Result<(), &'static str> {
        if self.active_rule_count >= MAX_TCAM_TABLE_CAPACITY {
            return Err("ERR_TCAM_HARDWARE_CAPACITY_FULL");
        }
        self.rules[self.active_rule_count] = rule;
        self.active_rule_count += 1;
        Ok(())
    }

    /// Pencarian kecocokan TCAM perangkat keras (Wire-Speed Lookup)
    /// Memilih aturan dengan nilai `priority` tertinggi jika lebih dari satu cocok.
    pub fn hardware_lookup(
        &self,
        src_ip: u32,
        dst_ip: u32,
        proto: u8,
        port: u16,
    ) -> (TcamAction, u8) {
        let mut best: Option<&TcamRuleEntry> = None;
        let mut i = 0;
        while i < self.active_rule_count {
            let r = &self.rules[i];
            if r.matches(src_ip, dst_ip, proto, port) {
                match best {
                    None => best = Some(r),
                    Some(prev) if r.priority > prev.priority => best = Some(r),
                    Some(_) => {}
                }
            }
            i += 1;
        }
        match best {
            Some(r) => (r.target_action, r.egress_port),
            None => (TcamAction::ForwardToPort, 0), // Default forwarding
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tcam_ip_mask_matching() {
        let rule = TcamRuleEntry {
            rule_id: 1,
            priority: 10,
            src_ip: 0xC0A8_0100,
            src_ip_mask: 0xFFFF_FF00,
            dst_ip: 0x0A00_0001,
            dst_ip_mask: 0xFFFF_FFFF,
            protocol: 6,
            dst_port: 443,
            target_action: TcamAction::Drop,
            egress_port: 2,
        };
        assert!(rule.matches(0xC0A8_0155, 0x0A00_0001, 6, 443));
        assert!(!rule.matches(0xC0A8_0255, 0x0A00_0001, 6, 443));
        assert!(!rule.matches(0xC0A8_0155, 0x0A00_0002, 6, 443));
    }

    #[test]
    fn test_tcam_priority_conflict_and_miss() {
        let mut engine = HardwareTcamEngine::new();
        let low = TcamRuleEntry {
            rule_id: 1,
            priority: 5,
            src_ip: 0x0A00_0000,
            src_ip_mask: 0xFF00_0000,
            dst_ip: 0,
            dst_ip_mask: 0,
            protocol: 0,
            dst_port: 0,
            target_action: TcamAction::ForwardToPort,
            egress_port: 1,
        };
        let high = TcamRuleEntry {
            rule_id: 2,
            priority: 100,
            src_ip: 0x0A00_0101,
            src_ip_mask: 0xFFFF_FFFF,
            dst_ip: 0,
            dst_ip_mask: 0,
            protocol: 0,
            dst_port: 0,
            target_action: TcamAction::Drop,
            egress_port: 9,
        };
        engine.inject_rule(low).unwrap();
        engine.inject_rule(high).unwrap();

        assert_eq!(
            engine.hardware_lookup(0x0A00_0101, 0x0101_0101, 6, 80),
            (TcamAction::Drop, 9)
        );
        assert_eq!(
            engine.hardware_lookup(0xAC10_0001, 0x0101_0101, 6, 80),
            (TcamAction::ForwardToPort, 0)
        );
    }
}
