//! Registry and lifetime contract for physical MMIO mappings.
//!
//! This module owns mapping identities and overlap/reference invariants. The
//! architecture-specific page-table backend must execute the returned unmap
//! plan, validate effective PTE flags/cache bits, and invalidate TLB entries
//! before reporting unmapping complete.

use alloc::vec::Vec;

use crate::mmio::{MmioCachePolicy, MmioMappingGeometry, MMIO_GRANULE};

/// Opaque identity for one registered MMIO mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MmioMappingHandle(u64);

impl MmioMappingHandle {
    /// Stable identifier useful for diagnostics; callers cannot construct handles.
    pub const fn id(self) -> u64 { self.0 }
}

/// Lifecycle or consistency failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioRegistryError {
    /// Geometry is invalid (empty or overflowing range).
    InvalidGeometry,
    /// The physical range overlaps a mapping with a different cache policy.
    CachePolicyConflict,
    /// No active record exists for this handle.
    UnknownHandle,
    /// The mapping is still referenced by one or more users.
    ActiveUsers,
    /// A caller attempted to release a reference that was never acquired.
    ReferenceUnderflow,
    /// The active-user counter or handle sequence would overflow.
    CounterOverflow,
}

/// Work the page-table backend must perform after a successful unregister.
///
/// These are aligned physical/identity virtual page bases. The caller must
/// remove each corresponding PTE and invalidate its TLB translation before
/// considering the release complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmioUnmapPlan {
    pages: Vec<u64>,
}

impl MmioUnmapPlan {
    /// Page bases no longer covered by any registered mapping.
    pub fn pages(&self) -> &[u64] { &self.pages }

    /// True when another registered mapping still owns every page.
    pub fn is_empty(&self) -> bool { self.pages.is_empty() }
}

#[derive(Debug, Clone, Copy)]
struct MappingRecord {
    handle: MmioMappingHandle,
    geometry: MmioMappingGeometry,
    cache_policy: MmioCachePolicy,
    active_users: u32,
}

/// Tracks physical MMIO windows and prevents unsafe lifetime transitions.
///
/// Overlapping registrations are allowed only with identical cache policies.
/// Each registration has its own handle. A page is scheduled for unmapping
/// only when no remaining registration covers it.
#[derive(Debug)]
pub struct MmioMappingRegistry {
    next_handle: u64,
    records: Vec<MappingRecord>,
}

impl Default for MmioMappingRegistry {
    fn default() -> Self { Self::new() }
}

impl MmioMappingRegistry {
    /// Creates an empty registry.
    pub const fn new() -> Self {
        Self { next_handle: 1, records: Vec::new() }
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
            if overlaps && record.cache_policy != cache_policy {
                return Err(MmioRegistryError::CachePolicyConflict);
            }
        }

        let id = self.next_handle;
        self.next_handle = self.next_handle.checked_add(1)
            .ok_or(MmioRegistryError::CounterOverflow)?;
        let handle = MmioMappingHandle(id);
        self.records.push(MappingRecord {
            handle, geometry, cache_policy, active_users: 0,
        });
        Ok(handle)
    }

    /// Acquires an active-use reference, preventing unregister while in use.
    pub fn acquire(&mut self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        let record = self.records.iter_mut()
            .find(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        record.active_users = record.active_users.checked_add(1)
            .ok_or(MmioRegistryError::CounterOverflow)?;
        Ok(())
    }

    /// Releases one active-use reference.
    pub fn release_user(&mut self, handle: MmioMappingHandle) -> Result<(), MmioRegistryError> {
        let record = self.records.iter_mut()
            .find(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        if record.active_users == 0 {
            return Err(MmioRegistryError::ReferenceUnderflow);
        }
        record.active_users -= 1;
        Ok(())
    }

    /// Removes a registration and computes pages that are now safe to unmap.
    ///
    /// The operation is rejected while this handle has active users. Pages
    /// still covered by another registration are deliberately omitted.
    pub fn unregister(
        &mut self,
        handle: MmioMappingHandle,
    ) -> Result<MmioUnmapPlan, MmioRegistryError> {
        let index = self.records.iter().position(|record| record.handle == handle)
            .ok_or(MmioRegistryError::UnknownHandle)?;
        let record = self.records[index];
        if record.active_users != 0 {
            return Err(MmioRegistryError::ActiveUsers);
        }

        let mut pages = Vec::new();
        let start = record.geometry.page_base();
        let end = start + record.geometry.mapped_size();
        let mut page = start;
        while page < end {
            let still_covered = self.records.iter().enumerate().any(|(other_index, other)| {
                if other_index == index { return false; }
                let other_start = other.geometry.page_base();
                let other_end = other_start + other.geometry.mapped_size();
                page >= other_start && page < other_end
            });
            if !still_covered {
                pages.push(page);
            }
            page += MMIO_GRANULE;
        }

        self.records.remove(index);
        Ok(MmioUnmapPlan { pages })
    }

    /// Number of registered windows (not physical pages).
    pub fn len(&self) -> usize { self.records.len() }

    /// Whether no mappings are registered.
    pub fn is_empty(&self) -> bool { self.records.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_unique_and_unknown_handles_are_rejected() {
        let mut registry = MmioMappingRegistry::new();
        let first = registry.register(0x1000, 0x2000, MmioCachePolicy::Uncacheable).unwrap();
        let second = registry.register(0x8000, 0x1000, MmioCachePolicy::Uncacheable).unwrap();
        assert_ne!(first, second);
        assert_eq!(registry.unregister(MmioMappingHandle(999)), Err(MmioRegistryError::UnknownHandle));
    }

    #[test]
    fn overlapping_windows_require_identical_cache_policy() {
        let mut registry = MmioMappingRegistry::new();
        registry.register(0x1000, 0x3000, MmioCachePolicy::Uncacheable).unwrap();
        assert_eq!(
            registry.register(0x2000, 0x1000, MmioCachePolicy::WriteCombining),
            Err(MmioRegistryError::CachePolicyConflict)
        );
        assert_eq!(
            registry.register(0x2000, 0x1000, MmioCachePolicy::Uncacheable).is_ok(),
            true
        );
    }

    #[test]
    fn active_users_block_unregister_until_released() {
        let mut registry = MmioMappingRegistry::new();
        let handle = registry.register(0x4000, 0x2000, MmioCachePolicy::Uncacheable).unwrap();
        registry.acquire(handle).unwrap();
        assert_eq!(registry.unregister(handle), Err(MmioRegistryError::ActiveUsers));
        registry.release_user(handle).unwrap();
        assert_eq!(registry.release_user(handle), Err(MmioRegistryError::ReferenceUnderflow));
        assert_eq!(registry.unregister(handle).unwrap().pages(), &[0x4000, 0x5000]);
    }

    #[test]
    fn overlapping_same_policy_mapping_keeps_shared_pages_mapped() {
        let mut registry = MmioMappingRegistry::new();
        let first = registry.register(0x1000, 0x3000, MmioCachePolicy::Uncacheable).unwrap();
        let second = registry.register(0x3000, 0x2000, MmioCachePolicy::Uncacheable).unwrap();
        assert_eq!(registry.unregister(first).unwrap().pages(), &[0x1000, 0x2000]);
        assert_eq!(registry.unregister(second).unwrap().pages(), &[0x3000, 0x4000]);
    }

    #[test]
    fn empty_and_overflowing_windows_are_rejected() {
        let mut registry = MmioMappingRegistry::new();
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
