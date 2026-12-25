// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
//! ShivaCore Kernel — Capability-System (Rust).
//!
//! Portiert capabilities.py (Python, 08.07.2026) nach Rust.
//! Jede Ressource (Speicher, IPC-Kanal, Beschleuniger) ist nur ueber eine
//! Capability zugaenglich. Capabilities koennen delegiert werden, aber nur
//! mit Einschraenkung (Attenuation) — niemals mit Erweiterung.
//!
//! Eigenschaften (durch Rusts Ownership/Typsystem erzwungen):
//! - Rechte-Monotonie: delegierte Cap kann nie mehr Rechte haben als das Original
//! - Keine Forge: Capabilities werden vom Kernel erzeugt, nicht von Prozessen
//! - Widerrufbar: free() entzieht alle abgeleiteten Capabilities
//! - Atomic: Erzeugung/Delegation/Widerruf sind atomare Operationen (Spinlock)

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::ops::{BitAnd, BitOr};

/// Ressourcen-Typen im Kernel
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    /// Speicherbereich.
    Memory,
    /// IPC-Kanal.
    IpcChannel,
    /// Beschleuniger.
    Accelerator,
    /// Dateisystem oder eine Datei darin.
    FileSystem,
    /// Netzwerkverbindung.
    Network,
    /// SC-006 REQ-SC006-01: Interrupt-Line, Zugriff nur ueber IRQ-Cap {SUBSCRIBE, ACK}.
    Irq,
    /// SC-006 REQ-SC006-05: Timer, Zugriff nur ueber Timer-Cap {SET_DEADLINE, ACK}.
    Timer,
    /// SC-006 REQ-SC006-08: genau ein Geraet, Zugriff nur ueber Device-Cap {ACCESS}.
    Device,
    /// Die Systemkonsole (Framebuffer + Schrift). Zugriff nur ueber eine
    /// Console-Cap mit Schreibrecht; sie ist der einzige Weg, aus dem Ring 3
    /// Text auf den Bildschirm zu bringen.
    Console,
}

impl ResourceType {
    /// Rechte, die SC-006 fuer diesen Ressourcentyp vorschreibt.
    ///
    /// Fuer die aelteren Typen (Memory, IpcChannel, ...) ist das noch nicht
    /// spezifiziert; dort bleibt der Satz leer und `create_typed` verhaelt sich
    /// wie `create`.
    pub const fn required_rights(self) -> Rights {
        match self {
            ResourceType::Irq => Rights(Rights::SUBSCRIBE.0 | Rights::ACK.0),
            ResourceType::Timer => Rights(Rights::SET_DEADLINE.0 | Rights::ACK.0),
            ResourceType::Device => Rights(Rights::ACCESS.0),
            _ => Rights::NONE,
        }
    }

    /// SC-006-Typ, dessen Rechtesatz erzwungen wird?
    pub const fn has_declared_rights(self) -> bool {
        !self.required_rights().is_empty()
    }
}

/// Zugriffsrechte als Bitfield
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rights(pub u16);

impl Rights {
    /// Kein Recht.
    pub const NONE: Rights = Rights(0);
    /// Lesen.
    pub const READ: Rights = Rights(1);
    /// Schreiben.
    pub const WRITE: Rights = Rights(2);
    /// Ausfuehren.
    pub const EXEC: Rights = Rights(4);
    /// Weitergeben an einen anderen Prozess.
    pub const DELEGATE: Rights = Rights(8);
    /// Observing capability/metadata without mutating (query, list, inspect).
    pub const INSPECT: Rights = Rights(16);
    /// SC-006: IRQ-Line abonnieren.
    pub const SUBSCRIBE: Rights = Rights(32);
    /// SC-006: IRQ/Timer quittieren (Re-Trigger erst nach ACK).
    pub const ACK: Rights = Rights(64);
    /// SC-006: absolute Deadline auf einem Timer setzen.
    pub const SET_DEADLINE: Rights = Rights(128);
    /// SC-006: Zugriff auf genau ein Geraet (MMIO/DMA).
    pub const ACCESS: Rights = Rights(256);
    /// Rechtebit 9: Ressourcen verwalten.
    pub const MANAGE: Rights = Rights(1 << 9);
    /// Rechtebit 10: Prozesse erzeugen.
    pub const SPAWN: Rights = Rights(1 << 10);
    /// Rechtebit 11: Sicherheitsereignisse auditieren.
    pub const AUDIT: Rights = Rights(1 << 11);
    /// Rechtebit 12: kryptografisch signieren.
    pub const SIGN: Rights = Rights(1 << 12);

    /// Versionsmaske fuer das historische Rechtevokabular (Bits 0 bis 8).
    pub const LEGACY_ALL: Rights = Rights(0x01FF);
    /// Aktuelle SSOT-Maske (Bits 0 bis 12).
    pub const CURRENT_ALL: Rights = Rights(0x1FFF);

    /// True, wenn dieser Satz alle Rechte des anderen enthaelt.
    pub fn has(self, other: Rights) -> bool {
        (self.0 & other.0) == other.0
    }
    /// Validiert ein Rechtebitfeld ohne unbekannte Bits stillschweigend abzuschneiden.
    pub fn try_from_bits(bits: u16) -> Result<Rights, RightsError> {
        if bits & !Self::CURRENT_ALL.bits() != 0 {
            return Err(RightsError::UnknownBits);
        }
        Ok(Rights(bits))
    }
    /// Der Satz als Zahl.
    pub fn bits(self) -> u16 {
        self.0
    }
    /// True, wenn kein Recht gesetzt ist.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Rights {
    type Output = Rights;
    fn bitor(self, rhs: Rights) -> Rights {
        Rights(self.0 | rhs.0)
    }
}

impl BitAnd for Rights {
    type Output = Rights;
    fn bitand(self, rhs: Rights) -> Rights {
        Rights(self.0 & rhs.0)
    }
}

/// Fehler bei der Dekodierung eines Rechtebitfelds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightsError {
    /// Mindestens ein nicht definiertes Rechtebit ist gesetzt.
    UnknownBits,
    /// Ein fuer den Vorgang erforderliches Recht fehlt.
    MissingRequiredRight,
    /// Ein Recht ist fuer den angefragten Ressourcentyp nicht zulaessig.
    DisallowedRight,
}

/// Eindeutige Capability-ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CapId(pub u64);

/// Pid wird aus ats1000 re-exportiert (einheitlicher Typ)
pub use crate::ats1000::Pid;

/// Eine Capability — das Herzstueck des Sicherheitsmodells
#[derive(Debug, Clone)]
pub struct Capability {
    /// Kennung der Capability.
    pub id: CapId,
    /// Art der Ressource.
    pub resource_type: ResourceType,
    /// Kennung der Ressource; ihre Bedeutung haengt an der Art.
    pub resource_id: u64,
    /// Rechte, die diese Capability verleiht.
    pub rights: Rights,
    /// Prozess, dem die Capability gehoert.
    pub owner: Pid,
    /// Eltern-Capability, falls delegiert. None = vom Kernel direkt erzeugt.
    pub parent: Option<CapId>,
}

/// Fehler bei Capability-Operationen
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityError {
    /// Keine Capability mit dieser Kennung.
    NotFound,
    /// Die Capability gehoert einem anderen Prozess.
    NotOwner,
    /// Zum Weitergeben fehlt das Recht.
    NoDelegateRight,
    /// Die angefragten Rechte gehen ueber den zugelassenen Satz hinaus.
    RightsExceeded,
    /// Ein Rechtebitfeld enthaelt unbekannte Bits.
    InvalidRights,
    /// Das angefragte Kindrecht ist nach S-4 nicht delegierbar.
    NonDelegableRight,
}

/// Capability-Tabelle — Kernel-intern, geschuetzt durch Spinlock
#[derive(Clone)]
pub struct CapabilityTable {
    caps: BTreeMap<CapId, Capability>,
    by_pid: BTreeMap<Pid, Vec<CapId>>,
    next_id: u64,
}

impl Default for CapabilityTable {
    fn default() -> Self {
        Self::new()
    }
}

impl CapabilityTable {
    /// Leere Tabelle; Kennungen beginnen bei 1.
    pub const fn new() -> Self {
        Self {
            caps: BTreeMap::new(),
            by_pid: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Erzeugt eine Capability nach strikter Rechtevalidierung.
    pub fn try_create(
        &mut self,
        pid: Pid,
        resource_type: ResourceType,
        resource_id: u64,
        rights: Rights,
    ) -> Result<CapId, CapabilityError> {
        let rights =
            Rights::try_from_bits(rights.bits()).map_err(|_| CapabilityError::InvalidRights)?;
        let id = CapId(self.next_id);
        self.next_id += 1;
        let cap = Capability {
            id,
            resource_type,
            resource_id,
            rights,
            owner: pid,
            parent: None,
        };
        self.caps.insert(id, cap);
        self.by_pid.entry(pid).or_default().push(id);
        Ok(id)
    }

    /// Kompatibilitaetswrapper fuer vertrauenswuerdige Kernel-Aufrufer.
    /// Nicht fuer ungepruefte Rechtewerte verwenden; dort try_create nutzen.
    pub fn create(
        &mut self,
        pid: Pid,
        resource_type: ResourceType,
        resource_id: u64,
        rights: Rights,
    ) -> CapId {
        self.try_create(pid, resource_type, resource_id, rights)
            .expect("Capability-Erzeugung mit ungueltigen Rechtebits")
    }

    /// Delegiert eine Capability an einen anderen Prozess.
    /// Rechte koennen nur EINGESCHRAENKT werden (Attenuation).
    pub fn delegate(
        &mut self,
        source_pid: Pid,
        source_cap: CapId,
        target_pid: Pid,
        attenuated_rights: Rights,
    ) -> Result<CapId, CapabilityError> {
        let attenuated_rights = Rights::try_from_bits(attenuated_rights.bits())
            .map_err(|_| CapabilityError::InvalidRights)?;
        let parent_cap = self
            .caps
            .get(&source_cap)
            .ok_or(CapabilityError::NotFound)?
            .clone();
        if parent_cap.owner != source_pid {
            return Err(CapabilityError::NotOwner);
        }
        if !parent_cap.rights.has(Rights::DELEGATE) {
            return Err(CapabilityError::NoDelegateRight);
        }
        if (attenuated_rights.0 & !parent_cap.rights.0) != 0 {
            return Err(CapabilityError::RightsExceeded);
        }
        // S-4: DELEGATE wird nicht weitergereicht; MANAGE/AUDIT sind
        // nicht delegierbar. SIGN bleibt ohne explizite Policy gesperrt.
        let forbidden = Rights::DELEGATE | Rights::MANAGE | Rights::AUDIT | Rights::SIGN;
        if (attenuated_rights.0 & forbidden.0) != 0 {
            return Err(CapabilityError::NonDelegableRight);
        }
        let id = CapId(self.next_id);
        self.next_id += 1;
        let child = Capability {
            id,
            resource_type: parent_cap.resource_type,
            resource_id: parent_cap.resource_id,
            rights: attenuated_rights,
            owner: target_pid,
            parent: Some(source_cap),
        };
        self.caps.insert(id, child);
        self.by_pid.entry(target_pid).or_default().push(id);
        Ok(id)
    }

    /// Prueft, ob ein Prozess eine bestimmte Capability mit den geforderten Rechten besitzt.
    pub fn check(
        &self,
        pid: Pid,
        resource_type: ResourceType,
        resource_id: u64,
        required: Rights,
    ) -> bool {
        self.by_pid
            .get(&pid)
            .map(|caps| {
                caps.iter().any(|&cap_id| {
                    if let Some(cap) = self.caps.get(&cap_id) {
                        cap.resource_type == resource_type
                            && cap.resource_id == resource_id
                            && cap.rights.has(required)
                    } else {
                        false
                    }
                })
            })
            .unwrap_or(false)
    }

    /// Check capability by cap_id only (any resource type).
    pub fn check_any(&self, pid: Pid, cap_id: u64, required: Rights) -> bool {
        self.caps
            .get(&CapId(cap_id))
            .map(|cap| cap.owner == pid && cap.rights.has(required))
            .unwrap_or(false)
    }

    /// Wie `create`, erzwingt aber den SC-006-Rechtesatz des Ressourcentyps.
    ///
    /// Der Kernel vergibt fuer IRQ/Timer/Device genau den von SC-006
    /// vorgeschriebenen Rechtesatz. Ein IRQ-Cap mit READ oder ein Device-Cap
    /// mit WRITE wird abgelehnt (RightsExceeded), statt ein zu weites Cap zu
    /// erzeugen; ein Teil-Satz wird auf den vollen Satz ergaenzt.
    pub fn create_typed(
        &mut self,
        owner: Pid,
        resource_type: ResourceType,
        resource_id: u64,
        rights: Rights,
    ) -> Result<CapId, CapabilityError> {
        // Typen ohne spezifizierten Satz verhalten sich wie `create`.
        if !resource_type.has_declared_rights() {
            return self.try_create(owner, resource_type, resource_id, rights);
        }
        // SC-006 setzt den Rechtesatz fest: der Kernel vergibt genau diesen Satz.
        // Angefragte Rechte ausserhalb des Satzes werden abgelehnt, nicht
        // stillschweigend beschnitten.
        let required = resource_type.required_rights();
        if (rights.0 & !required.0) != 0 {
            return Err(CapabilityError::RightsExceeded);
        }
        self.try_create(owner, resource_type, resource_id, required)
    }

    /// Die Capability zu einer Kennung.
    pub fn get(&self, id: CapId) -> Option<&Capability> {
        self.caps.get(&id)
    }

    /// Widerruft eine Capability und alle davon abgeleiteten (rekursiv).
    pub fn revoke(&mut self, cap_id: CapId) {
        let mut to_remove = Vec::new();
        self.collect_descendants(cap_id, &mut to_remove);
        for id in &to_remove {
            self.caps.remove(id);
        }
        for pid_caps in self.by_pid.values_mut() {
            pid_caps.retain(|c| !to_remove.contains(c));
        }
    }

    fn collect_descendants(&self, cap_id: CapId, out: &mut Vec<CapId>) {
        out.push(cap_id);
        for (id, cap) in &self.caps {
            if cap.parent == Some(cap_id) {
                self.collect_descendants(*id, out);
            }
        }
    }

    /// Widerruft **alle** Capabilities eines Prozesses, einschliesslich der
    /// delegierten Nachfahren (die einem anderen Prozess gehoeren koennen).
    ///
    /// Das ist der Baustein fuer das Exit-Cleanup: ein beendeter Prozess darf
    /// keine gueltigen Rechte hinterlassen. Rueckgabe ist die Anzahl der
    /// tatsaechlich entfernten Capabilities, damit der Aufrufer das nicht aus
    /// einer Differenz raten muss.
    pub fn revoke_all_for(&mut self, pid: Pid) -> usize {
        let owned: Vec<CapId> = self.by_pid.remove(&pid).unwrap_or_default();
        let mut to_remove: Vec<CapId> = Vec::new();
        for cap_id in owned {
            if !self.caps.contains_key(&cap_id) {
                continue;
            }
            let mut descendants = Vec::new();
            self.collect_descendants(cap_id, &mut descendants);
            for id in descendants {
                if !to_remove.contains(&id) {
                    to_remove.push(id);
                }
            }
        }
        let removed = to_remove.len();
        for id in &to_remove {
            self.caps.remove(id);
        }
        for pid_caps in self.by_pid.values_mut() {
            pid_caps.retain(|c| !to_remove.contains(c));
        }
        removed
    }

    /// Anzahl der Capabilities eines Prozesses.
    pub fn count_for(&self, pid: Pid) -> usize {
        self.by_pid.get(&pid).map(|c| c.len()).unwrap_or(0)
    }

    /// Alle Capabilities eines Prozesses.
    pub fn list_for(&self, pid: Pid) -> Vec<&Capability> {
        self.by_pid
            .get(&pid)
            .map(|caps| caps.iter().filter_map(|id| self.caps.get(id)).collect())
            .unwrap_or_default()
    }

    /// Anzahl der Capabilities in der Tabelle.
    pub fn count(&self) -> usize {
        self.caps.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pid(n: u32) -> Pid {
        Pid(n)
    }

    #[test]
    fn try_create_rejects_unknown_rights_without_mutating_table() {
        let mut table = CapabilityTable::new();
        assert_eq!(
            table.try_create(pid(1), ResourceType::Memory, 0x1000, Rights(0x2000)),
            Err(CapabilityError::InvalidRights)
        );
        assert_eq!(table.count(), 0);
        assert_eq!(table.count_for(pid(1)), 0);
    }

    #[test]
    fn test_create_and_check() {
        let mut table = CapabilityTable::new();
        let cap = table.create(
            pid(1),
            ResourceType::Memory,
            0x1000,
            Rights::READ | Rights::WRITE,
        );
        assert!(cap.0 > 0);
        assert!(table.check(pid(1), ResourceType::Memory, 0x1000, Rights::READ));
        assert!(table.check(pid(1), ResourceType::Memory, 0x1000, Rights::WRITE));
        assert!(!table.check(pid(1), ResourceType::Memory, 0x1000, Rights::EXEC));
        assert!(!table.check(pid(2), ResourceType::Memory, 0x1000, Rights::READ));
    }

    #[test]
    fn test_delegate_attenuation() {
        let mut table = CapabilityTable::new();
        let parent = table.create(
            pid(1),
            ResourceType::IpcChannel,
            42,
            Rights::READ | Rights::WRITE | Rights::DELEGATE,
        );
        let child = table
            .delegate(pid(1), parent, pid(2), Rights::READ)
            .unwrap();
        assert!(table.check(pid(2), ResourceType::IpcChannel, 42, Rights::READ));
        assert!(!table.check(pid(2), ResourceType::IpcChannel, 42, Rights::WRITE));
    }

    #[test]
    fn test_delegate_rejects_rights_expansion() {
        let mut table = CapabilityTable::new();
        let parent = table.create(
            pid(1),
            ResourceType::Memory,
            0,
            Rights::READ | Rights::DELEGATE,
        );
        let result = table.delegate(pid(1), parent, pid(2), Rights::READ | Rights::WRITE);
        assert_eq!(result, Err(CapabilityError::RightsExceeded));
    }

    #[test]
    fn test_delegate_requires_delegate_right() {
        let mut table = CapabilityTable::new();
        let parent = table.create(
            pid(1),
            ResourceType::Memory,
            0,
            Rights::READ | Rights::WRITE,
        );
        let result = table.delegate(pid(1), parent, pid(2), Rights::READ);
        assert_eq!(result, Err(CapabilityError::NoDelegateRight));
    }

    #[test]
    fn test_delegate_wrong_owner() {
        let mut table = CapabilityTable::new();
        let parent = table.create(pid(1), ResourceType::Memory, 0, Rights::READ);
        let result = table.delegate(pid(2), parent, pid(3), Rights::READ);
        assert_eq!(result, Err(CapabilityError::NotOwner));
    }

    #[test]
    fn delegate_rejects_non_delegable_rights() {
        let mut table = CapabilityTable::new();
        let parent = table.create(
            pid(1),
            ResourceType::Memory,
            7,
            Rights::READ | Rights::DELEGATE | Rights::MANAGE | Rights::AUDIT | Rights::SIGN,
        );
        for forbidden in [
            Rights::DELEGATE,
            Rights::MANAGE,
            Rights::AUDIT,
            Rights::SIGN,
        ] {
            assert_eq!(
                table.delegate(pid(1), parent, pid(2), forbidden),
                Err(CapabilityError::NonDelegableRight)
            );
        }
    }

    #[test]
    fn test_revoke_cascade() {
        let mut table = CapabilityTable::new();
        let root = table.create(
            pid(1),
            ResourceType::Memory,
            0,
            Rights::READ | Rights::DELEGATE,
        );
        let child = table.delegate(pid(1), root, pid(2), Rights::READ).unwrap();
        assert!(table.check(pid(1), ResourceType::Memory, 0, Rights::READ));
        assert!(table.check(pid(2), ResourceType::Memory, 0, Rights::READ));
        table.revoke(root);
        assert!(!table.check(pid(1), ResourceType::Memory, 0, Rights::READ));
        assert!(!table.check(pid(2), ResourceType::Memory, 0, Rights::READ));
        assert_eq!(table.count(), 0);
    }

    #[test]
    fn test_list_for_process() {
        let mut table = CapabilityTable::new();
        table.create(pid(1), ResourceType::Memory, 0, Rights::READ);
        table.create(pid(1), ResourceType::IpcChannel, 5, Rights::WRITE);
        table.create(pid(2), ResourceType::Memory, 1, Rights::READ);
        let pid1_caps = table.list_for(pid(1));
        assert_eq!(pid1_caps.len(), 2);
        let pid2_caps = table.list_for(pid(2));
        assert_eq!(pid2_caps.len(), 1);
    }

    #[test]
    fn test_rights_operations() {
        let r = Rights::READ | Rights::WRITE;
        assert!(r.has(Rights::READ));
        assert!(r.has(Rights::WRITE));
        assert!(!r.has(Rights::EXEC));
        assert!(!Rights::NONE.has(Rights::READ));
        assert!(
            (Rights::READ | Rights::WRITE | Rights::EXEC | Rights::DELEGATE)
                .has(Rights::READ | Rights::WRITE | Rights::EXEC | Rights::DELEGATE)
        );
    }

    #[test]
    fn rights_bitfield_accepts_all_defined_bits_and_rejects_unknown_bits() {
        let expected = [
            (Rights::READ, 0x0001),
            (Rights::WRITE, 0x0002),
            (Rights::EXEC, 0x0004),
            (Rights::DELEGATE, 0x0008),
            (Rights::INSPECT, 0x0010),
            (Rights::SUBSCRIBE, 0x0020),
            (Rights::ACK, 0x0040),
            (Rights::SET_DEADLINE, 0x0080),
            (Rights::ACCESS, 0x0100),
            (Rights::MANAGE, 0x0200),
            (Rights::SPAWN, 0x0400),
            (Rights::AUDIT, 0x0800),
            (Rights::SIGN, 0x1000),
        ];
        for (right, bits) in expected {
            assert_eq!(right.bits(), bits);
            assert_eq!(Rights::try_from_bits(bits).unwrap(), right);
        }
        assert_eq!(Rights::LEGACY_ALL.bits(), 0x01FF);
        assert_eq!(Rights::CURRENT_ALL.bits(), 0x1FFF);
        assert_eq!(Rights::try_from_bits(0).unwrap(), Rights::NONE);
        assert_eq!(Rights::try_from_bits(0x01FF).unwrap(), Rights::LEGACY_ALL);
        assert_eq!(Rights::try_from_bits(0x1FFF).unwrap(), Rights::CURRENT_ALL);
        assert_eq!(Rights::try_from_bits(0x2000), Err(RightsError::UnknownBits));
        assert_eq!(Rights::try_from_bits(0xFFFF), Err(RightsError::UnknownBits));
    }
}

#[cfg(test)]
mod sc006_types {
    use super::*;

    fn pid(n: u32) -> Pid {
        Pid(n)
    }

    #[test]
    fn irq_cap_gets_subscribe_and_ack() {
        let mut t = CapabilityTable::new();
        let id = t
            .create_typed(pid(1), ResourceType::Irq, 9, Rights::SUBSCRIBE)
            .expect("IRQ-Cap");
        assert_eq!(
            t.get(id).map(|c| c.rights),
            Some(Rights::SUBSCRIBE | Rights::ACK)
        );
    }

    #[test]
    fn timer_cap_gets_set_deadline_and_ack() {
        let mut t = CapabilityTable::new();
        let id = t
            .create_typed(pid(1), ResourceType::Timer, 0, Rights::ACK)
            .expect("Timer-Cap");
        assert_eq!(
            t.get(id).map(|c| c.rights),
            Some(Rights::SET_DEADLINE | Rights::ACK)
        );
    }

    #[test]
    fn device_cap_gets_access() {
        let mut t = CapabilityTable::new();
        let id = t
            .create_typed(pid(1), ResourceType::Device, 0x1f, Rights::ACCESS)
            .expect("Device-Cap");
        assert_eq!(t.get(id).map(|c| c.rights), Some(Rights::ACCESS));
    }

    #[test]
    fn irq_cap_without_ack_is_rejected() {
        let mut t = CapabilityTable::new();
        assert!(matches!(
            t.create_typed(pid(1), ResourceType::Irq, 9, Rights::READ),
            Err(CapabilityError::RightsExceeded)
        ));
        assert_eq!(t.count(), 0, "abgelehntes Cap darf nicht entstehen");
    }

    #[test]
    fn device_cap_rejects_read_only() {
        let mut t = CapabilityTable::new();
        assert!(matches!(
            t.create_typed(pid(1), ResourceType::Device, 0x1f, Rights::READ),
            Err(CapabilityError::RightsExceeded)
        ));
    }

    #[test]
    fn legacy_types_keep_untouched_behaviour() {
        let mut t = CapabilityTable::new();
        let id = t
            .create_typed(pid(1), ResourceType::Memory, 0x4000, Rights::READ)
            .expect("Memory-Cap");
        assert_eq!(t.get(id).map(|c| c.rights), Some(Rights::READ));
    }

    #[test]
    fn current_rights_mask_round_trips_without_truncation() {
        let all = Rights::try_from_bits(0x1FFF).unwrap();
        assert_eq!(all, Rights::CURRENT_ALL);
        assert!(all.has(
            Rights::READ
                | Rights::WRITE
                | Rights::EXEC
                | Rights::DELEGATE
                | Rights::INSPECT
                | Rights::SUBSCRIBE
                | Rights::ACK
                | Rights::SET_DEADLINE
                | Rights::ACCESS
                | Rights::MANAGE
                | Rights::SPAWN
                | Rights::AUDIT
                | Rights::SIGN
        ));
        assert_eq!(
            Rights::try_from_bits(u16::MAX),
            Err(RightsError::UnknownBits)
        );
    }

    #[test]
    fn revoke_all_for_removes_owner_and_descendants() {
        let mut t = CapabilityTable::new();
        let a = t.create(
            Pid(1),
            ResourceType::IpcChannel,
            7,
            Rights::READ | Rights::DELEGATE,
        );
        let b = t.create(Pid(1), ResourceType::IpcChannel, 8, Rights::READ);
        let child = t
            .delegate(Pid(1), a, Pid(2), Rights::READ)
            .expect("delegate an PID 2");
        assert_eq!(t.count_for(Pid(1)), 2);
        assert_eq!(t.count_for(Pid(2)), 1);

        let removed = t.revoke_all_for(Pid(1));
        assert_eq!(removed, 3, "eigene Caps plus delegierter Nachfahre");
        assert_eq!(t.count_for(Pid(1)), 0);
        assert_eq!(t.count_for(Pid(2)), 0);
        assert!(t.get(a).is_none());
        assert!(t.get(b).is_none());
        assert!(t.get(child).is_none());
    }

    #[test]
    fn revoke_all_for_leaves_other_pids_untouched() {
        let mut t = CapabilityTable::new();
        let own = t.create(Pid(3), ResourceType::IpcChannel, 9, Rights::READ);
        let foreign = t.create(Pid(4), ResourceType::IpcChannel, 9, Rights::READ);
        assert_eq!(t.revoke_all_for(Pid(3)), 1);
        assert!(t.get(own).is_none());
        assert!(t.get(foreign).is_some());
        assert_eq!(t.count_for(Pid(4)), 1);
    }

    #[test]
    fn revoke_all_for_unknown_pid_is_noop() {
        let mut t = CapabilityTable::new();
        let _ = t.create(Pid(5), ResourceType::IpcChannel, 1, Rights::READ);
        assert_eq!(t.revoke_all_for(Pid(6)), 0);
        assert_eq!(t.count_for(Pid(5)), 1);
    }
}
