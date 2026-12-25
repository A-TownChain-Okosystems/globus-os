//! Registry and synchronized two-phase lifetime contract for physical MMIO mappings.
//!
//! The registry serializes metadata operations. The architecture-specific
//! backend must reserve first, perform PTE removal and TLB invalidation, then
//! commit the reservation. On backend failure it must abort the reservation.

use alloc::vec::Vec;
use spin::Mutex;

use crate::mmio::{MMIO_GRANULE, MmioCachePolicy, MmioMappingGeometry};

/// Opaque identity for one registered MMIO mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MmioMappingHandle(u64);

impl MmioMappingHandle {
    /// Stable identifier useful for diagnostics.
    pub const fn id(self) -> u64 {
        self.0
    }
}

/// Lifecycle or consistency failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioRegistryError {
    /// The requested physical range is empty or overflows the address space.
    InvalidGeometry,
    /// An overlapping mapping uses a different cache policy.
    CachePolicyConflict,
    /// The mapping or an overlapping mapping is currently reserved for unmapping.
    UnmapInProgress,
    /// The supplied mapping handle is not present in the registry.
    UnknownHandle,
    /// The mapping still has active users and cannot be unmapped.
    ActiveUsers,
    /// An attempt was made to release a mapping with no active references.
    ReferenceUnderflow,
    /// A handle or reservation identifier could not be incremented safely.
    CounterOverflow,
    /// The reservation token is stale, mismatched, or no longer valid.
    InvalidReservation,
}

/// Physical pages that are no longer covered after a committed unregister.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmioUnmapPlan {
    pages: Vec<u64>,
}

impl MmioUnmapPlan {
    /// Page bases no longer covered by any registered mapping.
    pub fn pages(&self) -> &[u64] {
        &self.pages
    }
    /// True when another registered mapping still owns every page.
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
}

/// Capability proving that an unmap operation owns an exclusive reservation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmioUnmapReservation {
    handle: MmioMappingHandle,
    reservation_id: u64,
    plan: MmioUnmapPlan,
}

impl MmioUnmapReservation {
    /// Mapping being released.
    pub const fn handle(&self) -> MmioMappingHandle {
        self.handle
    }
    /// Pages that the backend must remove and TLB-invalidate before commit.
    pub fn pages(&self) -> &[u64] {
        self.plan.pages()
    }
    /// True when another registration continues to cover all pages.
    pub fn is_empty(&self) -> bool {
        self.plan.is_empty()
    }
}

#[derive(Debug, Clone, Copy)]
struct MappingRecord {
    handle: MmioMappingHandle,
    geometry: MmioMappingGeometry,
    cache_policy: MmioCachePolicy,
    active_users: u32,
    reservation_id: Option<u64>,
}

/// Internal registry state. Prefer the synchronized wrapper for kernel callers.
#[derive(Debug)]
pub struct MmioMappingRegistry {
    next_handle: u64,
    next_reservation: u64,
    records: Vec<MappingRecord>,
}

impl Default for MmioMappingRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl MmioMappingRegistry {
    /// Creates an empty registry.
    pub const fn new() -> Self {
        Self {
            next_handle: 1,
            next_reservation: 1,
            records: Vec::new(),
        }
    }

    /// Registers a physical range and returns its unique lifecycle handle.
    pub fn register(
        &mut self,
        physical_base: u64,
        size: u64,
        cache_policy: MmioCachePolicy,
    ) -> Result<MmioMappingHandle, MmioRegistryError> {
        let geometry = MmioMappingGeometry::new(physical_base, size)
            .map_err(|_| MmioRegistryError::InvalidGeometry)?;
        let end = geometry.page_base() + geometry.mapped_size();

        for record in &self.records {
            let other_start = record.geometry.page_base();
            let other_end = other_start + record.geometry.mapped_size();
            let overlaps = geometry.page_base() < other_end && other_start < end;
            if overlaps && record.reservation_id.is_some() {
                return Err(MmioRegistryError::UnmapInProgress);
            }
            if overlaps && record.cache_policy != cache_policy {
                return Err(MmioRegistryError::CachePolicyConflict);
            }
        }

        let id = self.next_handle;
        self.next_handle = self
            .next_handle
            .checked_add(1)
            .ok_or(MmioRegistryError::CounterOverflow)?;
        let handle = MmioMappingHandle(id);
        self.records.push(MappingRecord {
            handle,
            geometry,
            cache_policy,
            active_users: 0,
            reservation_id: None,
        });
        Ok(handle)
    }

    /// Acquires an active-use reference for a physical subrange of a mapping.
    ///
    /// The requested range must be wholly contained in the original registered
    /// logical range and use the same cache policy. This prevents a caller from
    /// pairing a valid handle with an unrelated physical pointer.
    pub fn acquire_range(
        &mut self,
        handle: MmioMappingHandle,
        physical_base: u64,
        size: u64,
        cache_policy: MmioCachePolicy,
    ) -> Result<(), MmioRegistryError> {
        let record = self
            .records
            .iter_mut()
            .find(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        if record.reservation_id.is_some() {
            return Err(MmioRegistryError::UnmapInProgress);
        }
        if record.cache_policy != cache_policy {
            return Err(MmioRegistryError::CachePolicyConflict);
        }
        let requested_end = physical_base
            .checked_add(size)
            .filter(|_| size != 0)
            .ok_or(MmioRegistryError::InvalidGeometry)?;
        let registered_end = record
            .geometry
            .physical_base()
            .checked_add(record.geometry.size())
            .ok_or(MmioRegistryError::InvalidGeometry)?;
        if physical_base < record.geometry.physical_base() || requested_end > registered_end {
            return Err(MmioRegistryError::InvalidGeometry);
        }
        record.active_users = record
            .active_users
            .checked_add(1)
            .ok_or(MmioRegistryError::CounterOverflow)?;
        Ok(())
    }

    /// Acquires an active-use reference without narrowing the registered range.
    ///
    /// Prefer acquire_range when a caller will access only a subrange.
    pub fn acquire(&mut self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        let (physical_base, size, cache_policy) = self
            .records
            .iter()
            .find(|record| record.handle == handle)
            .map(|record| {
                (
                    record.geometry.physical_base(),
                    record.geometry.size(),
                    record.cache_policy,
                )
            })
            .ok_or(MmioRegistryError::UnknownHandle)?;
        self.acquire_range(handle, physical_base, size, cache_policy)
    }

    /// Releases one active-use reference.
    pub fn release_user(&mut self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        let record = self
            .records
            .iter_mut()
            .find(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        if record.active_users == 0 {
            return Err(MmioRegistryError::ReferenceUnderflow);
        }
        record.active_users -= 1;
        Ok(())
    }

    /// Reserves a mapping for unmap without removing its registry record.
    ///
    /// The reservation blocks new users and overlapping registrations until
    /// complete_unmap or abort_unmap is called. The backend must release the
    /// registry lock before editing page tables or invalidating TLB entries.
    pub fn reserve_unmap(
        &mut self,
        handle: MmioMappingHandle,
    ) -> Result<MmioUnmapReservation, MmioRegistryError> {
        let index = self
            .records
            .iter()
            .position(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        let record = self.records[index];
        if record.active_users != 0 {
            return Err(MmioRegistryError::ActiveUsers);
        }
        if record.reservation_id.is_some() {
            return Err(MmioRegistryError::UnmapInProgress);
        }

        // Do not reserve overlapping records concurrently. Otherwise both
        // reservations could omit their shared pages and leak the final PTE.
        let record_start = record.geometry.page_base();
        let record_end = record_start + record.geometry.mapped_size();
        let overlapping_reservation =
            self.records.iter().enumerate().any(|(other_index, other)| {
                if other_index == index || other.reservation_id.is_none() {
                    return false;
                }
                let other_start = other.geometry.page_base();
                let other_end = other_start + other.geometry.mapped_size();
                record_start < other_end && other_start < record_end
            });
        if overlapping_reservation {
            return Err(MmioRegistryError::UnmapInProgress);
        }

        let reservation_id = self.next_reservation;
        self.next_reservation = self
            .next_reservation
            .checked_add(1)
            .ok_or(MmioRegistryError::CounterOverflow)?;

        let start = record.geometry.page_base();
        let end = start + record.geometry.mapped_size();
        let mut pages = Vec::new();
        let mut page = start;
        while page < end {
            let still_covered = self.records.iter().enumerate().any(|(other_index, other)| {
                if other_index == index {
                    return false;
                }
                let other_start = other.geometry.page_base();
                let other_end = other_start + other.geometry.mapped_size();
                page >= other_start && page < other_end
            });
            if !still_covered {
                pages.push(page);
            }
            page += MMIO_GRANULE;
        }

        self.records[index].reservation_id = Some(reservation_id);
        Ok(MmioUnmapReservation {
            handle,
            reservation_id,
            plan: MmioUnmapPlan { pages },
        })
    }

    /// Commits a reservation after PTE removal and TLB invalidation succeeded.
    pub fn complete_unmap(
        &mut self,
        reservation: MmioUnmapReservation,
    ) -> Result<MmioUnmapPlan, MmioRegistryError> {
        let index = self
            .records
            .iter()
            .position(|record| record.handle == reservation.handle)
            .ok_or(MmioRegistryError::InvalidReservation)?;
        if self.records[index].reservation_id != Some(reservation.reservation_id)
            || self.records[index].active_users != 0
        {
            return Err(MmioRegistryError::InvalidReservation);
        }
        self.records.remove(index);
        Ok(reservation.plan)
    }

    /// Permanently retains a reservation after an uncertain partial hardware unmap.
    ///
    /// This deliberately leaves the record reserved so new users and overlapping
    /// registrations remain blocked. Recovery requires an explicit future
    /// backend repair procedure or a reboot; it must not be treated as abort.
    pub fn quarantine_unmap(
        &mut self,
        reservation: MmioUnmapReservation,
    ) -> Result<(), MmioRegistryError> {
        let record = self
            .records
            .iter()
            .find(|record| record.handle == reservation.handle)
            .ok_or(MmioRegistryError::InvalidReservation)?;
        if record.reservation_id != Some(reservation.reservation_id) {
            return Err(MmioRegistryError::InvalidReservation);
        }
        Ok(())
    }

    /// Cancels an incomplete hardware unmap and restores the active state.
    pub fn abort_unmap(
        &mut self,
        reservation: MmioUnmapReservation,
    ) -> Result<(), MmioRegistryError> {
        let record = self
            .records
            .iter_mut()
            .find(|record| record.handle == reservation.handle)
            .ok_or(MmioRegistryError::InvalidReservation)?;
        if record.reservation_id != Some(reservation.reservation_id) {
            return Err(MmioRegistryError::InvalidReservation);
        }
        record.reservation_id = None;
        Ok(())
    }

    /// Number of registered windows.
    pub fn len(&self) -> usize {
        self.records.len()
    }
    /// Whether no mappings are registered.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// Spin-locked registry for concurrent kernel callers.
///
/// Metadata transitions are serialized. The lock is released before page-table
/// edits/TLB invalidation; the reservation preserves exclusion across that phase.
#[derive(Debug, Default)]
pub struct SynchronizedMmioMappingRegistry {
    inner: Mutex<MmioMappingRegistry>,
}

impl SynchronizedMmioMappingRegistry {
    /// Creates an empty synchronized registry.
    pub const fn new() -> Self {
        Self {
            inner: Mutex::new(MmioMappingRegistry::new()),
        }
    }

    /// Registers a physical range.
    pub fn register(
        &self,
        base: u64,
        size: u64,
        policy: MmioCachePolicy,
    ) -> Result<MmioMappingHandle, MmioRegistryError> {
        self.inner.lock().register(base, size, policy)
    }
    /// Acquires an active-use reference for a physical subrange.
    pub fn acquire_range(
        &self,
        handle: MmioMappingHandle,
        physical_base: u64,
        size: u64,
        policy: MmioCachePolicy,
    ) -> Result<(), MmioRegistryError> {
        self.inner
            .lock()
            .acquire_range(handle, physical_base, size, policy)
    }
    /// Acquires an active-use reference for the complete registered range.
    pub fn acquire(&self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        self.inner.lock().acquire(handle)
    }
    /// Releases an active-use reference.
    pub fn release_user(&self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        self.inner.lock().release_user(handle)
    }
    /// Starts phase one and returns the exclusive reservation.
    pub fn reserve_unmap(
        &self,
        handle: MmioMappingHandle,
    ) -> Result<MmioUnmapReservation, MmioRegistryError> {
        self.inner.lock().reserve_unmap(handle)
    }
    /// Commits phase two after page-table and TLB operations succeed.
    pub fn complete_unmap(
        &self,
        reservation: MmioUnmapReservation,
    ) -> Result<MmioUnmapPlan, MmioRegistryError> {
        self.inner.lock().complete_unmap(reservation)
    }
    /// Retains an uncertain partial hardware unmap in a permanently reserved state.
    pub fn quarantine_unmap(
        &self,
        reservation: MmioUnmapReservation,
    ) -> Result<(), MmioRegistryError> {
        self.inner.lock().quarantine_unmap(reservation)
    }
    /// Aborts an incomplete hardware unmap.
    pub fn abort_unmap(&self, reservation: MmioUnmapReservation) -> Result<(), MmioRegistryError> {
        self.inner.lock().abort_unmap(reservation)
    }
    /// Number of registered windows.
    pub fn len(&self) -> usize {
        self.inner.lock().len()
    }
    /// Whether no windows are registered.
    pub fn is_empty(&self) -> bool {
        self.inner.lock().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_unique_and_unknown_handles_are_rejected() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let first = registry
            .register(0x1000, 0x2000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let second = registry
            .register(0x8000, 0x1000, MmioCachePolicy::Uncacheable)
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(
            registry.reserve_unmap(MmioMappingHandle(999)),
            Err(MmioRegistryError::UnknownHandle)
        );
    }

    #[test]
    fn range_lease_requires_containment_and_matching_cache_policy() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(0x1000, 0x3000, MmioCachePolicy::Uncacheable)
            .unwrap();

        registry
            .acquire_range(handle, 0x1800, 0x800, MmioCachePolicy::Uncacheable)
            .unwrap();
        assert_eq!(
            registry.reserve_unmap(handle),
            Err(MmioRegistryError::ActiveUsers)
        );
        registry.release_user(handle).unwrap();

        assert_eq!(
            registry.acquire_range(handle, 0x3f00, 0x200, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::InvalidGeometry)
        );
        assert_eq!(
            registry.acquire_range(handle, 0x1800, 0x100, MmioCachePolicy::WriteCombining),
            Err(MmioRegistryError::CachePolicyConflict)
        );
        assert_eq!(
            registry.acquire_range(handle, 0x0800, 0x100, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::InvalidGeometry)
        );
        assert_eq!(
            registry.acquire_range(handle, 0x1800, 0, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::InvalidGeometry)
        );
    }

    #[test]
    fn overlapping_windows_require_identical_cache_policy() {
        let registry = SynchronizedMmioMappingRegistry::new();
        registry
            .register(0x1000, 0x3000, MmioCachePolicy::Uncacheable)
            .unwrap();
        assert_eq!(
            registry.register(0x2000, 0x1000, MmioCachePolicy::WriteCombining),
            Err(MmioRegistryError::CachePolicyConflict)
        );
        assert!(
            registry
                .register(0x2000, 0x1000, MmioCachePolicy::Uncacheable)
                .is_ok()
        );
    }

    #[test]
    fn active_users_block_reservation_until_released() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(0x4000, 0x2000, MmioCachePolicy::Uncacheable)
            .unwrap();
        registry.acquire(handle).unwrap();
        assert_eq!(
            registry.reserve_unmap(handle),
            Err(MmioRegistryError::ActiveUsers)
        );
        registry.release_user(handle).unwrap();
        assert_eq!(
            registry.release_user(handle),
            Err(MmioRegistryError::ReferenceUnderflow)
        );
        let reservation = registry.reserve_unmap(handle).unwrap();
        assert_eq!(reservation.pages(), &[0x4000, 0x5000]);
        registry.complete_unmap(reservation).unwrap();
        assert!(registry.is_empty());
    }

    #[test]
    fn reservation_blocks_new_users_and_overlapping_registrations() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(0x1000, 0x2000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let reservation = registry.reserve_unmap(handle).unwrap();
        assert_eq!(
            registry.acquire(handle),
            Err(MmioRegistryError::UnmapInProgress)
        );
        assert_eq!(
            registry.register(0x2000, 0x1000, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::UnmapInProgress)
        );
        registry.abort_unmap(reservation).unwrap();
        registry.acquire(handle).unwrap();
    }

    #[test]
    fn quarantined_unmap_keeps_mapping_unavailable() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(0xA000, 0x1000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let reservation = registry.reserve_unmap(handle).unwrap();
        registry.quarantine_unmap(reservation).unwrap();
        assert_eq!(
            registry.acquire(handle),
            Err(MmioRegistryError::UnmapInProgress)
        );
        assert_eq!(
            registry.reserve_unmap(handle),
            Err(MmioRegistryError::UnmapInProgress)
        );
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn abort_restores_mapping_and_stale_reservation_cannot_commit() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(0x6000, 0x1000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let reservation = registry.reserve_unmap(handle).unwrap();
        let stale = reservation.clone();
        registry.abort_unmap(reservation).unwrap();
        assert_eq!(
            registry.complete_unmap(stale),
            Err(MmioRegistryError::InvalidReservation)
        );
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn overlapping_unmap_reservations_cannot_race_and_leak_shared_pages() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let first = registry
            .register(0x9000, 0x3000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let second = registry
            .register(0xB000, 0x2000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let first_reservation = registry.reserve_unmap(first).unwrap();
        assert_eq!(
            registry.reserve_unmap(second),
            Err(MmioRegistryError::UnmapInProgress)
        );
        registry.complete_unmap(first_reservation).unwrap();
        let second_reservation = registry.reserve_unmap(second).unwrap();
        assert_eq!(second_reservation.pages(), &[0xB000, 0xC000]);
        registry.complete_unmap(second_reservation).unwrap();
    }

    #[test]
    fn overlapping_same_policy_mapping_keeps_shared_pages_mapped() {
        let registry = SynchronizedMmioMappingRegistry::new();
        let first = registry
            .register(0x1000, 0x3000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let second = registry
            .register(0x3000, 0x2000, MmioCachePolicy::Uncacheable)
            .unwrap();
        let first_reservation = registry.reserve_unmap(first).unwrap();
        assert_eq!(first_reservation.pages(), &[0x1000, 0x2000]);
        registry.complete_unmap(first_reservation).unwrap();
        let second_reservation = registry.reserve_unmap(second).unwrap();
        assert_eq!(second_reservation.pages(), &[0x3000, 0x4000]);
        registry.complete_unmap(second_reservation).unwrap();
    }

    #[test]
    fn empty_and_overflowing_windows_are_rejected() {
        let registry = SynchronizedMmioMappingRegistry::new();
        assert_eq!(
            registry.register(0x1000, 0, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::InvalidGeometry)
        );
        assert_eq!(
            registry.register(u64::MAX - 0x7ff, 0x1000, MmioCachePolicy::Uncacheable),
            Err(MmioRegistryError::InvalidGeometry)
        );
    }
}
