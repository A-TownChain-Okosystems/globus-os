// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
//! ShivaCore Kernel — MemoryManager Trait Implementation.
//!
//! Verbindet den Boot-Level Heap-Allocator (allocator.rs) mit dem
//! ats1000.rs MemoryManager-Trait. Bietet prozessbezogene
//! Speicherverwaltung mit Capability-Integration.
//!
//! Schichten:
//!   allocator.rs (L0):  Echter Kernel-Heap (linked_list_allocator)
//!   memory_manager.rs (L1): Prozess-Speicher-Regionen + Capability-Gating
//!   ats1000.rs (L2): Trait-Schnittstelle nach aussen
//!
//! MemorySubsystem (L1.5): Verbindet L0 und L1 — nutzt den echten
//! Heap fuer kleine Allokationen, verwaltet Regionen fuer Prozesse.

extern crate alloc;

use alloc::alloc::{Layout, alloc, dealloc};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::ats1000::{MemRegion, MemoryManager, Pid};
use alloc::sync::Arc;

use crate::cap_authority::CapabilityAuthority;
use crate::capability::{CapabilityError, ResourceType, Rights};

// === Konstanten — synchronisiert mit allocator.rs === //
// allocator.rs: HEAP_START = 0x4444_4444_0000, HEAP_SIZE = 100 * 1024
// In Kernel-Mode werden diese aus allocator.rs importiert;
// in Test-Mode (hier) definieren wir sie identisch.
/// Anfang des Kernel-Heaps; derselbe Wert wie im Allocator.
pub const HEAP_START: u64 = 0x_4444_4444_0000;
/// Groesse des Kernel-Heaps, 100 KiB wie im Allocator.
pub const HEAP_SIZE: u64 = 100 * 1024; // 100 KiB — identisch zu allocator.rs
/// Ende des Kernel-Heaps, ausschliesslich.
pub const HEAP_END: u64 = HEAP_START + HEAP_SIZE;
/// Anfang des simulierten Userspace-Bereichs, getrennt vom Kernel-Heap.
pub const USERSPACE_BASE: u64 = 0x_5555_5555_0000; // Getrennt vom Kernel-Heap
/// Groesse des Userspace-Bereichs, 100 MiB.
pub const USERSPACE_MAX: u64 = 100 * 1024 * 1024; // 100 MiB Userspace-Simulation

/// Verwaltete Speicherregion
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocatedRegion {
    /// Anfangsadresse der Region.
    pub addr: u64,
    /// Groesse in Byte.
    pub size: u64,
    /// Prozess, dem die Region gehoert.
    pub owner_pid: Pid,
    /// Kennung der Region; sie vergibt der Verwalter.
    pub region_id: u64,
    /// Quelle der Allokation
    pub source: AllocSource,
}

/// Wo wurde der Speicher allokiert?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocSource {
    /// Kernel-Heap (allocator.rs / linked_list_allocator)
    KernelHeap,
    /// Userspace-Bump (virtuelle Adress-Simulation)
    UserspaceBump,
}

/// Fehler bei Speicheroperationen
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemError {
    /// Der angefragte Bereich passt nicht mehr in den verfuegbaren Raum.
    OutOfMemory,
    /// Die Region ist unbekannt oder gehoert nicht zum Aufrufer.
    InvalidRegion,
    /// Fuer die Operation fehlt die Capability.
    NoCapability,
    /// Die Region wurde bereits freigegeben.
    DoubleFree,
    /// Die Adresse erfuellt die geforderte Ausrichtung nicht.
    InvalidAlignment,
    /// Allokation waere zu gross fuer Kernel-Heap
    HeapOverflow,
    /// Die Capability fuer eine neue Region konnte nicht angelegt werden.
    Capability(CapabilityError),
    /// Der Aufrufer hat eine andere Authority als die injizierte Instanz uebergeben.
    AuthorityMismatch,
    /// Der Region-ID-Zaehler ist erschoepft.
    RegionIdExhausted,
}

/// Kernel Memory Manager — verwaltet Speicherregionen pro Prozess.
/// Nutzt Capability-System fuer Zugriffskontrolle.
///
/// Zwei Allokations-Modi:
///   1. Kernel-Heap (alloc/dealloc): fuer kleine, echte Allokationen
///   2. Userspace-Bump: fuer simulierte Prozess-Regionen
pub struct KernelMemoryManager {
    /// Einzige Capability-Authority fuer alle Pfade dieses MemoryManagers.
    authority: Arc<CapabilityAuthority>,
    /// Naechste virtuelle Adresse fuer Userspace-Bump
    next_addr: AtomicU64,
    /// Alle aktiven Regionen: region_id -> AllocatedRegion
    regions: BTreeMap<u64, AllocatedRegion>,
    /// Zaehler fuer Region-IDs
    next_region_id: AtomicU64,
    /// Gesamter allozierter Speicher (Bytes)
    total_allocated: u64,
    /// Peak-Speichernutzung
    peak_allocated: u64,
    /// Heap-Bruecke: region_id -> raw pointer + layout fuer dealloc
    #[allow(clippy::type_complexity)]
    heap_allocations: BTreeMap<u64, (usize, Layout)>,
    /// Schwelle: Allokationen <= threshold gehen an Kernel-Heap
    /// Allokationen > threshold gehen an Userspace-Bump
    heap_threshold: u64,
}

impl Default for KernelMemoryManager {
    fn default() -> Self {
        Self::new()
    }
}

impl KernelMemoryManager {
    /// Leerer Verwalter; Regionen beginnen bei Kennung 1, der Bump am Anfang des Bereichs.
    pub fn new() -> Self {
        Self::with_authority(CapabilityAuthority::new_shared())
    }

    /// Erzeugt den MemoryManager mit der kernelweit gemeinsamen Authority.
    pub fn with_authority(authority: Arc<CapabilityAuthority>) -> Self {
        Self {
            authority,
            next_addr: AtomicU64::new(USERSPACE_BASE),
            regions: BTreeMap::new(),
            next_region_id: AtomicU64::new(1),
            total_allocated: 0,
            peak_allocated: 0,
            heap_allocations: BTreeMap::new(),
            heap_threshold: 4096, // <= 4KB -> Kernel-Heap, > 4KB -> Userspace
        }
    }

    /// Referenz auf die injizierte Authority; nur fuer Identitaetsnachweise und Adapter.
    pub fn authority(&self) -> &Arc<CapabilityAuthority> {
        &self.authority
    }

    /// Konfiguriert die Heap-Schwelle
    pub fn with_heap_threshold(mut self, threshold: u64) -> Self {
        self.heap_threshold = threshold;
        self
    }

    /// Allokiert eine Speicherregion fuer einen Prozess.
    /// Vergibt automatisch READ + WRITE + EXEC Capability.
    ///
    /// Routing:
    ///   size <= heap_threshold -> Kernel-Heap (echte alloc::alloc)
    ///   size > heap_threshold  -> Userspace-Bump (virtuelle Adress-Simulation)
    pub fn allocate(
        &mut self,
        caps: &CapabilityAuthority,
        pid: Pid,
        size: u64,
    ) -> Result<AllocatedRegion, MemError> {
        if size == 0 {
            return Err(MemError::InvalidAlignment);
        }

        if caps.identity() != self.authority.identity() {
            return Err(MemError::AuthorityMismatch);
        }
        let new_total = self
            .total_allocated
            .checked_add(size)
            .ok_or(MemError::OutOfMemory)?;
        let region_id = self
            .next_region_id
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |next| {
                next.checked_add(1)
            })
            .map_err(|_| MemError::RegionIdExhausted)?;

        let (addr, source) = if size <= self.heap_threshold {
            // Kernel-Heap: echte Allokation
            let layout = Layout::from_size_align(size as usize, 4096)
                .map_err(|_| MemError::InvalidAlignment)?;

            let ptr = unsafe { alloc(layout) };
            if ptr.is_null() {
                return Err(MemError::HeapOverflow);
            }

            self.heap_allocations
                .insert(region_id, (size as usize, layout));
            (ptr as u64, AllocSource::KernelHeap)
        } else {
            // Userspace-Bump
            let current = self.next_addr.load(Ordering::SeqCst);
            let aligned_addr = current.checked_add(0xFFF).ok_or(MemError::OutOfMemory)? & !0xFFF;
            let next_addr = aligned_addr
                .checked_add(size)
                .ok_or(MemError::OutOfMemory)?;
            let userspace_end = USERSPACE_BASE
                .checked_add(USERSPACE_MAX)
                .ok_or(MemError::OutOfMemory)?;
            if next_addr > userspace_end {
                return Err(MemError::OutOfMemory);
            }
            self.next_addr.store(next_addr, Ordering::SeqCst);
            (aligned_addr, AllocSource::UserspaceBump)
        };

        let region = AllocatedRegion {
            addr,
            size,
            owner_pid: pid,
            region_id,
            source,
        };

        // Capability vor dem Commit der Region vergeben. Bei Fehlern wird
        // eine echte Heap-Allokation freigegeben; ein Bump-Allocator darf
        // lediglich eine ungenutzte Adressluecke behalten.
        if let Err(error) = self.authority.create(
            pid,
            ResourceType::Memory,
            region_id,
            Rights::READ | Rights::WRITE | Rights::EXEC | Rights::DELEGATE,
        ) {
            if source == AllocSource::KernelHeap
                && let Some((_, layout)) = self.heap_allocations.remove(&region_id)
            {
                unsafe {
                    dealloc(addr as *mut u8, layout);
                }
            }
            return Err(MemError::Capability(error));
        }

        self.total_allocated = new_total;
        if self.total_allocated > self.peak_allocated {
            self.peak_allocated = self.total_allocated;
        }

        self.regions.insert(region_id, region);
        Ok(region)
    }

    /// Gibt eine Speicherregion frei.
    /// Prueft WRITE-Capability und widerruft alle Capabilities.
    /// Bei Kernel-Heap-Regionen: echte dealloc.
    pub fn deallocate(
        &mut self,
        caps: &CapabilityAuthority,
        pid: Pid,
        region_id: u64,
    ) -> Result<(), MemError> {
        if caps.identity() != self.authority.identity() {
            return Err(MemError::AuthorityMismatch);
        }

        let region = self
            .regions
            .get(&region_id)
            .ok_or(MemError::InvalidRegion)?;

        // Capability-Check
        if !self
            .authority
            .check(pid, ResourceType::Memory, region_id, Rights::WRITE)
        {
            return Err(MemError::NoCapability);
        }

        // Bei Kernel-Heap-Regionen: echtes dealloc
        if region.source == AllocSource::KernelHeap
            && let Some((_, layout)) = self.heap_allocations.remove(&region_id)
        {
            // Sichere dealloc: addr war ein echter Heap-Pointer
            let ptr = region.addr as *mut u8;
            unsafe {
                dealloc(ptr, layout);
            }
        }

        let size = region.size;
        self.total_allocated -= size;
        self.regions.remove(&region_id);

        // Capabilities widerrufen
        self.authority
            .revoke_resource(ResourceType::Memory, region_id);

        Ok(())
    }

    /// Liest Speicher (simuliert — gibt die Regions-Info zurueck).
    /// Prueft READ-Capability.
    pub fn read_check(
        &self,
        caps: &CapabilityAuthority,
        pid: Pid,
        region_id: u64,
    ) -> Result<AllocatedRegion, MemError> {
        if caps.identity() != self.authority.identity() {
            return Err(MemError::AuthorityMismatch);
        }
        let region = self
            .regions
            .get(&region_id)
            .ok_or(MemError::InvalidRegion)?;
        if !self
            .authority
            .check(pid, ResourceType::Memory, region_id, Rights::READ)
        {
            return Err(MemError::NoCapability);
        }
        Ok(*region)
    }

    /// Schreibt in eine Kernel-Heap-Region (echter Memory-Write).
    /// Prueft WRITE-Capability.
    pub fn write_check(
        &self,
        caps: &CapabilityAuthority,
        pid: Pid,
        region_id: u64,
    ) -> Result<AllocatedRegion, MemError> {
        if caps.identity() != self.authority.identity() {
            return Err(MemError::AuthorityMismatch);
        }
        let region = self
            .regions
            .get(&region_id)
            .ok_or(MemError::InvalidRegion)?;
        if !self
            .authority
            .check(pid, ResourceType::Memory, region_id, Rights::WRITE)
        {
            return Err(MemError::NoCapability);
        }
        Ok(*region)
    }

    /// Mappt eine physikalische Adresse (mmap — simuliert).
    pub fn mmap(
        &mut self,
        caps: &CapabilityAuthority,
        pid: Pid,
        size: u64,
    ) -> Result<AllocatedRegion, MemError> {
        self.allocate(caps, pid, size)
    }

    /// Statistik
    pub fn stats(&self) -> MemStats {
        MemStats {
            total_allocated: self.total_allocated,
            peak_allocated: self.peak_allocated,
            active_regions: self.regions.len() as u64,
            heap_base: HEAP_START,
            heap_size: HEAP_SIZE,
            heap_end: HEAP_END,
            userspace_base: USERSPACE_BASE,
            heap_allocs: self.heap_allocations.len() as u64,
        }
    }

    /// Liste aller Regionen eines Prozesses
    pub fn regions_for(&self, pid: Pid) -> Vec<AllocatedRegion> {
        self.regions
            .values()
            .filter(|r| r.owner_pid == pid)
            .cloned()
            .collect()
    }

    /// Anzahl aktive Regionen
    pub fn region_count(&self) -> usize {
        self.regions.len()
    }

    /// Prueft, ob der Kernel-Heap für eine gegebene Groesse ausreichen wuerde
    pub fn can_fit_on_heap(&self, size: u64) -> bool {
        size > 0 && size <= self.heap_threshold
    }

    /// Prueft, ob eine Adresse im Kernel-Heap-Bereich liegt
    pub fn is_heap_address(addr: u64) -> bool {
        (HEAP_START..HEAP_END).contains(&addr)
    }

    /// Prueft, ob eine Adresse im Userspace-Bereich liegt
    pub fn is_userspace_address(addr: u64) -> bool {
        (USERSPACE_BASE..USERSPACE_BASE + USERSPACE_MAX).contains(&addr)
    }
}

/// Memory-Statistik
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemStats {
    /// Summe der belegten Bytes ueber alle Regionen.
    pub total_allocated: u64,
    /// Hoechster Stand von total_allocated.
    pub peak_allocated: u64,
    /// Anzahl der gerade belegten Regionen.
    pub active_regions: u64,
    /// Anfang des Kernel-Heaps.
    pub heap_base: u64,
    /// Groesse des Kernel-Heaps.
    pub heap_size: u64,
    /// Ende des Kernel-Heaps.
    pub heap_end: u64,
    /// Anfang des Userspace-Bereichs.
    pub userspace_base: u64,
    /// Anzahl der gerade laufenden Heap-Allokationen, kein mitlaufender Zaehler.
    pub heap_allocs: u64,
}

// === MemorySubsystem — verbindet L0 (Heap) und L1 (Regions) === //

/// Das vereinte Speicher-Subsystem: Heap-Bruecke + Prozess-Regionen + Caps.
/// Dies ist die Haupt-Schnittstelle, die der Kernel im Init benutzt.
pub struct MemorySubsystem {
    /// Der eigentliche Regionsverwalter.
    pub manager: KernelMemoryManager,
    /// Gemeinsame Capability-Authority fuer alle Speicherrechte.
    pub authority: Arc<CapabilityAuthority>,
}

impl Default for MemorySubsystem {
    fn default() -> Self {
        Self::new(CapabilityAuthority::new_shared())
    }
}

impl MemorySubsystem {
    /// Erzeugt ein neues Speicher-Subsystem.
    /// In Kernel-Mode: wird nach allocator::init_heap() aufgerufen.
    pub fn new(authority: Arc<CapabilityAuthority>) -> Self {
        Self {
            manager: KernelMemoryManager::with_authority(authority.clone()),
            authority,
        }
    }

    /// Kernel-Init-Sequenz: initialisiert Heap + Memory-Subsystem.
    /// In Kernel-Mode wuerde dies allocator::init_heap() aufrufen,
    /// gefolgt von KernelMemoryManager::new().
    ///
    /// # Safety (Kernel-Mode)
    /// Setzt voraus, dass Paging aktiv ist und der physische Speicher
    /// gemapped wurde (memory::init + allocator::init_heap).
    pub fn init_kernel(authority: Arc<CapabilityAuthority>) -> Self {
        // In echter Kernel-Mode:
        //   1. memory::init(physical_memory_offset)  -> OffsetPageTable
        //   2. allocator::init_heap(mapper, frame_alloc)  -> Heap bereit
        //   3. MemorySubsystem::new(CapabilityAuthority::new_shared())  -> Prozess-Regionen + Caps
        //
        // In Test-Mode: Heap ist bereits durch Rust std aktiv.
        Self::new(authority)
    }

    /// Allokiert Speicher fuer einen Prozess
    pub fn allocate(&mut self, pid: Pid, size: u64) -> Result<AllocatedRegion, MemError> {
        self.manager.allocate(&self.authority, pid, size)
    }

    /// Gibt Speicher frei
    pub fn deallocate(&mut self, pid: Pid, region_id: u64) -> Result<(), MemError> {
        self.manager.deallocate(&self.authority, pid, region_id)
    }

    /// Prueft Lesezugriff
    pub fn read_check(&self, pid: Pid, region_id: u64) -> Result<AllocatedRegion, MemError> {
        self.manager.read_check(&self.authority, pid, region_id)
    }

    /// Prueft Schreibzugriff
    pub fn write_check(&self, pid: Pid, region_id: u64) -> Result<AllocatedRegion, MemError> {
        self.manager.write_check(&self.authority, pid, region_id)
    }

    /// Statistik
    pub fn stats(&self) -> MemStats {
        self.manager.stats()
    }

    /// Alle Regionen eines Prozesses
    pub fn regions_for(&self, pid: Pid) -> Vec<AllocatedRegion> {
        self.manager.regions_for(pid)
    }
}

// === ats1000 MemoryManager-Trait-Implementierung (Adapter) === //

impl MemoryManager for KernelMemoryManager {
    fn alloc(&mut self, size: u64, pid: Pid) -> Option<MemRegion> {
        if size == 0 {
            return None;
        }
        let new_total = self.total_allocated.checked_add(size)?;
        let region_id = self
            .next_region_id
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |next| {
                next.checked_add(1)
            })
            .ok()?;

        let (addr, source) = if size <= self.heap_threshold {
            let layout = Layout::from_size_align(size as usize, 4096).ok()?;
            let ptr = unsafe { alloc(layout) };
            if ptr.is_null() {
                return None;
            }
            self.heap_allocations
                .insert(region_id, (size as usize, layout));
            (ptr as u64, AllocSource::KernelHeap)
        } else {
            let current = self.next_addr.load(Ordering::SeqCst);
            let end = current.checked_add(size)?;
            if end > USERSPACE_BASE.checked_add(USERSPACE_MAX)? {
                return None;
            }
            let aligned = current.checked_add(0xFFF)? & !0xFFF;
            let next = aligned.checked_add(size)?;
            if next > USERSPACE_BASE.checked_add(USERSPACE_MAX)? {
                return None;
            }
            self.next_addr.store(next, Ordering::SeqCst);
            (aligned, AllocSource::UserspaceBump)
        };

        // Auch der ats1000-Adapter muss vor dem Region-Commit eine Capability
        // vergeben. Bei Fehlern wird eine echte Heap-Allokation zurueckgerollt.
        if self
            .authority
            .create(
                pid,
                ResourceType::Memory,
                region_id,
                Rights::READ | Rights::WRITE | Rights::EXEC | Rights::DELEGATE,
            )
            .is_err()
        {
            if source == AllocSource::KernelHeap
                && let Some((_, layout)) = self.heap_allocations.remove(&region_id)
            {
                unsafe {
                    dealloc(addr as *mut u8, layout);
                }
            }
            return None;
        }

        let region = AllocatedRegion {
            addr,
            size,
            owner_pid: pid,
            region_id,
            source,
        };
        self.total_allocated = new_total;
        self.peak_allocated = self.peak_allocated.max(self.total_allocated);
        self.regions.insert(region_id, region);
        Some(MemRegion { addr, size, pid })
    }

    fn free(&mut self, region: MemRegion) -> bool {
        let region_id = self
            .regions
            .iter()
            .find(|(_, r)| r.addr == region.addr && r.owner_pid == region.pid)
            .map(|(id, _)| *id);
        let Some(id) = region_id else { return false };

        let Some(existing) = self.regions.get(&id).copied() else {
            return false;
        };
        if !self
            .authority
            .check(region.pid, ResourceType::Memory, id, Rights::WRITE)
        {
            return false;
        }

        if existing.source == AllocSource::KernelHeap
            && let Some((_, layout)) = self.heap_allocations.remove(&id)
        {
            unsafe {
                dealloc(existing.addr as *mut u8, layout);
            }
        }
        self.total_allocated = self.total_allocated.saturating_sub(existing.size);
        self.regions.remove(&id);
        self.authority.revoke_resource(ResourceType::Memory, id);
        true
    }

    fn mmap(&mut self, addr: u64, size: u64) -> Option<MemRegion> {
        let _ = addr;
        self.alloc(size, Pid(0))
    }
}

// === Integration mit allocator.rs Konstanten === //

/// Validiert, dass die Konstanten mit allocator.rs konsistent sind.
/// Wird beim Kernel-Boot aufgerufen.
pub fn validate_heap_config() -> Result<(), String> {
    // allocator.rs: HEAP_START = 0x_4444_4444_0000, HEAP_SIZE = 100 * 1024
    // memory_manager.rs: HEAP_START = 0x_4444_4444_0000, HEAP_SIZE = 100 * 1024
    if HEAP_START != 0x_4444_4444_0000 {
        return Err(format!(
            "HEAP_START mismatch: 0x{:x} != 0x444444440000",
            HEAP_START
        ));
    }
    if HEAP_SIZE != 100 * 1024 {
        return Err(format!(
            "HEAP_SIZE mismatch: {} != {}",
            HEAP_SIZE,
            100 * 1024
        ));
    }
    if USERSPACE_BASE <= HEAP_END {
        return Err(format!(
            "USERSPACE_BASE (0x{:x}) must be > HEAP_END (0x{:x})",
            USERSPACE_BASE, HEAP_END
        ));
    }
    Ok(())
}

/// Kernel-Boot-Meldung fuer das Speicher-Subsystem
pub fn boot_log() -> String {
    format!(
        "ShivaCore Memory Subsystem:\n  Kernel-Heap:  0x{:x} - 0x{:x} ({} KiB)\n  Userspace:    0x{:x} - 0x{:x} ({} MiB)\n  Heap-Threshold: {} bytes\n  Bridge: linked_list_allocator <-> KernelMemoryManager",
        HEAP_START,
        HEAP_END,
        HEAP_SIZE / 1024,
        USERSPACE_BASE,
        USERSPACE_BASE + USERSPACE_MAX,
        USERSPACE_MAX / (1024 * 1024),
        4096
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pid(n: u32) -> Pid {
        Pid(n)
    }

    // === Basis-Tests === //

    #[test]
    fn test_allocate_kernel_heap() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 256).unwrap(); // <= 4096 -> Kernel-Heap
        assert_eq!(r.size, 256);
        assert_eq!(r.source, AllocSource::KernelHeap);
        assert!(r.addr != 0); // Adresse ist nicht 0
    }

    #[test]
    fn test_allocate_userspace_bump() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 8192).unwrap(); // > 4096 -> Userspace
        assert_eq!(r.source, AllocSource::UserspaceBump);
        assert!(r.addr >= USERSPACE_BASE);
    }

    #[test]
    fn test_allocate_creates_capability() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 4096).unwrap();
        assert!(caps.check(pid(1), ResourceType::Memory, r.region_id, Rights::READ));
        assert!(caps.check(pid(1), ResourceType::Memory, r.region_id, Rights::WRITE));
        assert!(caps.check(pid(1), ResourceType::Memory, r.region_id, Rights::EXEC));
    }

    #[test]
    fn test_deallocate_kernel_heap() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 512).unwrap();
        assert_eq!(r.source, AllocSource::KernelHeap);

        mm.deallocate(&caps, pid(1), r.region_id).unwrap();

        // Cap widerrufen
        assert!(!caps.check(pid(1), ResourceType::Memory, r.region_id, Rights::WRITE));
        // Region weg
        assert_eq!(mm.region_count(), 0);
    }

    #[test]
    fn test_deallocate_userspace() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 8192).unwrap();
        assert_eq!(r.source, AllocSource::UserspaceBump);

        mm.deallocate(&caps, pid(1), r.region_id).unwrap();
        assert_eq!(mm.region_count(), 0);
    }

    #[test]
    fn test_deallocate_without_cap_rejected() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 4096).unwrap();
        assert_eq!(
            mm.deallocate(&caps, pid(2), r.region_id),
            Err(MemError::NoCapability)
        );
    }

    #[test]
    fn test_deallocate_invalid_region() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        assert_eq!(
            mm.deallocate(&caps, pid(1), 999),
            Err(MemError::InvalidRegion)
        );
    }

    #[test]
    fn test_multiple_allocations_unique() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        let r1 = mm.allocate(&caps, pid(1), 4096).unwrap();
        let r2 = mm.allocate(&caps, pid(1), 4096).unwrap();
        let r3 = mm.allocate(&caps, pid(2), 4096).unwrap();

        assert_ne!(r1.addr, r2.addr);
        assert_ne!(r2.addr, r3.addr);
    }

    #[test]
    fn test_read_check_without_cap_rejected() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 4096).unwrap();

        assert!(mm.read_check(&caps, pid(1), r.region_id).is_ok());
        assert_eq!(
            mm.read_check(&caps, pid(2), r.region_id),
            Err(MemError::NoCapability)
        );
    }

    #[test]
    fn test_write_check_without_cap_rejected() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        let r = mm.allocate(&caps, pid(1), 2048).unwrap();

        assert!(mm.write_check(&caps, pid(1), r.region_id).is_ok());
        assert_eq!(
            mm.write_check(&caps, pid(2), r.region_id),
            Err(MemError::NoCapability)
        );
    }

    #[test]
    fn test_stats_tracking() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        mm.allocate(&caps, pid(1), 4096).unwrap();
        mm.allocate(&caps, pid(1), 8192).unwrap();
        mm.allocate(&caps, pid(2), 4096).unwrap();

        let s = mm.stats();
        assert_eq!(s.total_allocated, 16384);
        assert_eq!(s.active_regions, 3);
        assert_eq!(s.peak_allocated, 16384);
        assert!(s.heap_allocs >= 1); // Mindestens eine Heap-Allokation
    }

    #[test]
    fn test_stats_peak_after_free() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        let r = mm.allocate(&caps, pid(1), 8192).unwrap();
        let s1 = mm.stats();
        assert_eq!(s1.peak_allocated, 8192);

        mm.deallocate(&caps, pid(1), r.region_id).unwrap();
        let s2 = mm.stats();
        assert_eq!(s2.total_allocated, 0);
        assert_eq!(s2.peak_allocated, 8192);
    }

    #[test]
    fn test_regions_for_pid() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        mm.allocate(&caps, pid(1), 4096).unwrap();
        mm.allocate(&caps, pid(1), 8192).unwrap();
        mm.allocate(&caps, pid(2), 4096).unwrap();

        assert_eq!(mm.regions_for(pid(1)).len(), 2);
        assert_eq!(mm.regions_for(pid(2)).len(), 1);
    }

    #[test]
    fn test_manager_rejects_foreign_authority() {
        let mut mm = KernelMemoryManager::new();
        let foreign = CapabilityAuthority::new_shared();
        assert_eq!(
            mm.allocate(&foreign, pid(1), 128),
            Err(MemError::AuthorityMismatch),
        );
        assert_eq!(mm.region_count(), 0);
        assert_eq!(foreign.count(), 0);
    }

    #[test]
    fn read_and_write_reject_a_foreign_authority() {
        let mut mm = KernelMemoryManager::new();
        let authority = mm.authority().clone();
        let foreign = CapabilityAuthority::new_shared();
        let region = mm.allocate(&authority, pid(31), 128).unwrap();

        assert_eq!(
            mm.read_check(&foreign, pid(31), region.region_id),
            Err(MemError::AuthorityMismatch)
        );
        assert_eq!(
            mm.write_check(&foreign, pid(31), region.region_id),
            Err(MemError::AuthorityMismatch)
        );
        assert_eq!(
            mm.deallocate(&foreign, pid(31), region.region_id),
            Err(MemError::AuthorityMismatch)
        );
        assert_eq!(
            mm.region_count(),
            1,
            "denied operations must not mutate regions"
        );
        assert_eq!(
            authority.count_for(pid(31)),
            1,
            "the owner capability must remain live"
        );
    }

    #[test]
    fn test_zero_size_rejected() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();
        assert_eq!(
            mm.allocate(&caps, pid(1), 0),
            Err(MemError::InvalidAlignment)
        );
    }

    // === ats1000 Trait-Tests === //

    #[test]
    fn test_ats1000_alloc_free_heap() {
        let mut mm = KernelMemoryManager::new();
        let r = mm.alloc(256, pid(1)).unwrap();
        assert_eq!(r.size, 256);
        let region_id = mm.regions_for(pid(1))[0].region_id;
        assert!(
            mm.authority()
                .check(pid(1), ResourceType::Memory, region_id, Rights::WRITE,)
        );
        assert!(mm.free(r));
        assert!(
            !mm.authority()
                .check(pid(1), ResourceType::Memory, region_id, Rights::WRITE,)
        );
        assert!(!mm.free(r)); // Double-free
    }

    #[test]
    fn test_ats1000_alloc_free_userspace() {
        let mut mm = KernelMemoryManager::new();
        let r = mm.alloc(8192, pid(1)).unwrap(); // Userspace
        assert!(mm.free(r));
    }

    #[test]
    fn test_ats1000_mmap() {
        let mut mm = KernelMemoryManager::new();
        let r = MemoryManager::mmap(&mut mm, 0x5000, 4096).unwrap();
        assert_eq!(r.size, 4096);
    }

    // === Heap-Bridge-Tests === //

    #[test]
    fn test_heap_allocation_is_real() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        // Kleine Allokation -> Kernel-Heap (echte alloc::alloc)
        let r = mm.allocate(&caps, pid(1), 128).unwrap();
        assert_eq!(r.source, AllocSource::KernelHeap);

        // Adresse sollte im echten Heap-Bereich liegen (nicht Userspace)
        assert!(!KernelMemoryManager::is_userspace_address(r.addr));
    }

    #[test]
    fn test_heap_threshold_routing() {
        let mut mm = KernelMemoryManager::new().with_heap_threshold(2048);
        let caps = mm.authority().clone();

        let r1 = mm.allocate(&caps, pid(1), 2048).unwrap();
        assert_eq!(r1.source, AllocSource::KernelHeap); // <= 2048

        let r2 = mm.allocate(&caps, pid(1), 2049).unwrap();
        assert_eq!(r2.source, AllocSource::UserspaceBump); // > 2048
    }

    #[test]
    fn test_heap_dealloc_frees_memory() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        // Allokiere + deallokiere mehrfach — sollte nicht OOM gehen
        for _ in 0..100 {
            let r = mm.allocate(&caps, pid(1), 256).unwrap();
            mm.deallocate(&caps, pid(1), r.region_id).unwrap();
        }

        let s = mm.stats();
        assert_eq!(s.total_allocated, 0);
        assert_eq!(s.active_regions, 0);
    }

    #[test]
    fn test_mixed_heap_and_userspace() {
        let mut mm = KernelMemoryManager::new();
        let caps = mm.authority().clone();

        let heap_r = mm.allocate(&caps, pid(1), 1024).unwrap(); // Heap
        let user_r = mm.allocate(&caps, pid(1), 65536).unwrap(); // Userspace
        let heap_r2 = mm.allocate(&caps, pid(2), 2048).unwrap(); // Heap

        assert_eq!(heap_r.source, AllocSource::KernelHeap);
        assert_eq!(user_r.source, AllocSource::UserspaceBump);
        assert_eq!(heap_r2.source, AllocSource::KernelHeap);

        // Alle freigeben
        mm.deallocate(&caps, pid(1), heap_r.region_id).unwrap();
        mm.deallocate(&caps, pid(1), user_r.region_id).unwrap();
        mm.deallocate(&caps, pid(2), heap_r2.region_id).unwrap();

        assert_eq!(mm.region_count(), 0);
    }

    // === Konstanten-Validierung === //

    #[test]
    fn test_validate_heap_config() {
        assert!(validate_heap_config().is_ok());
    }

    #[test]
    fn test_constants_match_allocator() {
        // Muss identisch zu allocator.rs sein
        assert_eq!(HEAP_START, 0x_4444_4444_0000);
        assert_eq!(HEAP_SIZE, 100 * 1024);
        assert_eq!(HEAP_END, HEAP_START + HEAP_SIZE);
        // Userspace muss ausserhalb des Kernel-Heaps liegen
        const { assert!(USERSPACE_BASE > HEAP_END) };
    }

    #[test]
    fn test_is_heap_address() {
        assert!(KernelMemoryManager::is_heap_address(HEAP_START));
        assert!(KernelMemoryManager::is_heap_address(HEAP_START + 1000));
        assert!(KernelMemoryManager::is_heap_address(HEAP_END - 1));
        assert!(!KernelMemoryManager::is_heap_address(HEAP_END));
        assert!(!KernelMemoryManager::is_heap_address(0));
    }

    #[test]
    fn test_is_userspace_address() {
        assert!(KernelMemoryManager::is_userspace_address(USERSPACE_BASE));
        assert!(KernelMemoryManager::is_userspace_address(
            USERSPACE_BASE + 1000
        ));
        assert!(!KernelMemoryManager::is_userspace_address(HEAP_START));
    }

    #[test]
    fn test_can_fit_on_heap() {
        let mm = KernelMemoryManager::new();
        assert!(mm.can_fit_on_heap(4096));
        assert!(mm.can_fit_on_heap(1));
        assert!(!mm.can_fit_on_heap(4097));
        assert!(!mm.can_fit_on_heap(0));
    }

    // === MemorySubsystem-Tests === //

    #[test]
    fn test_subsystem_init() {
        let ms = MemorySubsystem::new(CapabilityAuthority::new_shared());
        let s = ms.stats();
        assert_eq!(s.total_allocated, 0);
        assert_eq!(s.active_regions, 0);
    }

    #[test]
    fn test_subsystem_allocate_deallocate() {
        let mut ms = MemorySubsystem::new(CapabilityAuthority::new_shared());
        let r = ms.allocate(pid(1), 1024).unwrap();
        assert_eq!(r.source, AllocSource::KernelHeap);
        assert_eq!(ms.stats().active_regions, 1);

        ms.deallocate(pid(1), r.region_id).unwrap();
    }

    #[test]
    fn test_subsystem_multiple_processes() {
        let mut ms = MemorySubsystem::new(CapabilityAuthority::new_shared());

        ms.allocate(pid(1), 1024).unwrap();
        ms.allocate(pid(1), 2048).unwrap();
        ms.allocate(pid(2), 1024).unwrap();
        ms.allocate(pid(3), 4096).unwrap();

        assert_eq!(ms.regions_for(pid(1)).len(), 2);
        assert_eq!(ms.regions_for(pid(2)).len(), 1);
        assert_eq!(ms.regions_for(pid(3)).len(), 1);
        assert_eq!(ms.regions_for(pid(4)).len(), 0);
    }

    #[test]
    fn test_subsystem_isolation() {
        let mut ms = MemorySubsystem::new(CapabilityAuthority::new_shared());
        let r1 = ms.allocate(pid(1), 1024).unwrap();

        // pid(2) kann nicht auf pid(1)s Region zugreifen
        assert_eq!(
            ms.read_check(pid(2), r1.region_id),
            Err(MemError::NoCapability)
        );
        assert_eq!(
            ms.write_check(pid(2), r1.region_id),
            Err(MemError::NoCapability)
        );
    }

    // === Boot-Log === //

    #[test]
    fn test_boot_log() {
        let log = boot_log();
        assert!(log.contains("ShivaCore Memory Subsystem"));
        assert!(log.contains("Kernel-Heap"));
        assert!(log.contains("Userspace"));
        assert!(log.contains("linked_list_allocator"));
    }
}
