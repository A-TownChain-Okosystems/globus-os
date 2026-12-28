//! Checked AML-style MMIO OperationRegion access with registry-backed lifetime leases.
//!
//! The platform supplies an access backend for an already mapped physical
//! window. This module owns the active registry reference and validates every
//! access before the backend can touch device memory.

use crate::mmio::MmioCachePolicy;
use crate::mmio_registry::{MmioMappingHandle, MmioRegistryError, SynchronizedMmioMappingRegistry};

/// Width of one OperationRegion register access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioOperationWidth {
    /// 8-bit access.
    Byte,
    /// 16-bit access.
    Word,
    /// 32-bit access.
    Dword,
    /// 64-bit access.
    Qword,
}

impl MmioOperationWidth {
    /// Width in bytes.
    pub const fn bytes(self) -> u64 {
        match self {
            Self::Byte => 1,
            Self::Word => 2,
            Self::Dword => 4,
            Self::Qword => 8,
        }
    }

    const fn max_value(self) -> u64 {
        match self {
            Self::Byte => u8::MAX as u64,
            Self::Word => u16::MAX as u64,
            Self::Dword => u32::MAX as u64,
            Self::Qword => u64::MAX,
        }
    }
}

/// Failure while constructing or using a checked OperationRegion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioOperationRegionError {
    /// The physical base and size describe an empty or overflowing range.
    InvalidGeometry,
    /// The absolute device address is not aligned to the access width.
    MisalignedAccess,
    /// The access extends beyond the registered OperationRegion.
    OutOfBounds,
    /// The value cannot be represented by the requested access width.
    ValueTooWide,
    /// The registry rejected the handle, range, cache policy, or lease.
    Registry(MmioRegistryError),
}

// Keep the workspace unsafe-code lint enabled everywhere except this narrow
// platform safety boundary. Implementors must uphold the documented MMIO
// pointer, range, and lifetime invariants.
#[allow(unsafe_code)]
/// Platform access backend. Implementations must access only the supplied
/// offset and width; the OperationRegion validates both before calling it.
///
/// # Safety
/// Implementors must ensure that every access touches only the requested bytes
/// in the backend's own mapped window, and that this backing window remains
/// valid for the complete lifetime of the OperationRegion. A backend that
/// dereferences memory must ensure that its pointer corresponds to the physical
/// range and registry handle supplied at construction. Its destructor must not
/// dereference the window: construction can fail before the registry lease is
/// acquired, and on normal drop the backend is destroyed immediately before
/// the lease is released.
pub unsafe trait MmioOperationRegionAccess {
    /// Reads one little-endian device register value.
    fn read(&self, offset: u64, width: MmioOperationWidth) -> u64;
    /// Writes one little-endian device register value.
    fn write(&mut self, offset: u64, width: MmioOperationWidth, value: u64);
    /// Orders device register accesses where the platform requires it.
    fn fence(&mut self) {}
}

/// Active-use reference that prevents registry unmapping while a region exists.
struct MmioMappingLease<'a> {
    registry: &'a SynchronizedMmioMappingRegistry,
    handle: MmioMappingHandle,
}

impl Drop for MmioMappingLease<'_> {
    fn drop(&mut self) {
        // A release failure indicates an internal registry invariant violation.
        // Drop must not panic during kernel teardown; retaining the reference
        // is fail-safe because it prevents the mapping from being unmapped.
        let _ = self.registry.release_user(self.handle);
    }
}

/// A bounds-checked OperationRegion tied to one registered MMIO subrange.
///
/// The region acquires its registry lease during construction and releases it
/// when dropped. The supplied backend must refer to the same physical base
/// passed to new; platform backends that dereference pointers must enforce
/// that contract in their unsafe constructor.
pub struct MmioOperationRegion<'a, A: MmioOperationRegionAccess> {
    physical_base: u64,
    size: u64,
    // Fields are dropped in declaration order: drop the backend before
    // releasing the registry lease so backend destruction cannot race unmap.
    access: A,
    _lease: MmioMappingLease<'a>,
}

impl<'a, A: MmioOperationRegionAccess> MmioOperationRegion<'a, A> {
    /// Creates a checked region over a subrange of an existing registry entry.
    ///
    /// The registry verifies that the complete range is contained by the
    /// handle's original registration and that the cache policy matches.
    pub fn new(
        registry: &'a SynchronizedMmioMappingRegistry,
        handle: MmioMappingHandle,
        physical_base: u64,
        size: u64,
        cache_policy: MmioCachePolicy,
        access: A,
    ) -> Result<Self, MmioOperationRegionError> {
        if size == 0 || physical_base.checked_add(size).is_none() {
            return Err(MmioOperationRegionError::InvalidGeometry);
        }
        registry
            .acquire_range(handle, physical_base, size, cache_policy)
            .map_err(MmioOperationRegionError::Registry)?;
        Ok(Self {
            physical_base,
            size,
            access,
            _lease: MmioMappingLease { registry, handle },
        })
    }

    /// Physical base address of this OperationRegion.
    pub const fn physical_base(&self) -> u64 {
        self.physical_base
    }

    /// Length of this OperationRegion in bytes.
    pub const fn size(&self) -> u64 {
        self.size
    }

    fn validate_access(
        &self,
        offset: u64,
        width: MmioOperationWidth,
    ) -> Result<(), MmioOperationRegionError> {
        let absolute = self
            .physical_base
            .checked_add(offset)
            .ok_or(MmioOperationRegionError::OutOfBounds)?;
        if !absolute.is_multiple_of(width.bytes()) {
            return Err(MmioOperationRegionError::MisalignedAccess);
        }
        let end = offset
            .checked_add(width.bytes())
            .ok_or(MmioOperationRegionError::OutOfBounds)?;
        if end > self.size {
            return Err(MmioOperationRegionError::OutOfBounds);
        }
        Ok(())
    }

    /// Reads a register after absolute-address alignment and bounds validation.
    pub fn read(
        &self,
        offset: u64,
        width: MmioOperationWidth,
    ) -> Result<u64, MmioOperationRegionError> {
        self.validate_access(offset, width)?;
        Ok(self.access.read(offset, width) & width.max_value())
    }

    /// Writes a register only after width, alignment, and bounds validation.
    pub fn write(
        &mut self,
        offset: u64,
        width: MmioOperationWidth,
        value: u64,
    ) -> Result<(), MmioOperationRegionError> {
        self.validate_access(offset, width)?;
        if value > width.max_value() {
            return Err(MmioOperationRegionError::ValueTooWide);
        }
        self.access.write(offset, width, value);
        Ok(())
    }

    /// Orders prior device writes before subsequent device accesses.
    pub fn fence(&mut self) {
        self.access.fence();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use core::cell::RefCell;

    const BASE: u64 = 0xFEE0_0003;
    const SIZE: u64 = 0x40;

    struct TestAccess {
        bytes: RefCell<Vec<u8>>,
    }

    impl TestAccess {
        fn new(size: usize) -> Self {
            Self {
                bytes: RefCell::new(alloc::vec![0; size]),
            }
        }
    }

    // This fake backend uses bounded in-memory storage and never dereferences MMIO.
    #[allow(unsafe_code)]
    unsafe impl MmioOperationRegionAccess for TestAccess {
        fn read(&self, offset: u64, width: MmioOperationWidth) -> u64 {
            let bytes = self.bytes.borrow();
            let start = offset as usize;
            let mut value = 0u64;
            for index in 0..width.bytes() as usize {
                value |= u64::from(bytes[start + index]) << (index * 8);
            }
            value
        }

        fn write(&mut self, offset: u64, width: MmioOperationWidth, value: u64) {
            let mut bytes = self.bytes.borrow_mut();
            let start = offset as usize;
            for index in 0..width.bytes() as usize {
                bytes[start + index] = (value >> (index * 8)) as u8;
            }
        }
    }

    fn setup() -> (SynchronizedMmioMappingRegistry, MmioMappingHandle) {
        let registry = SynchronizedMmioMappingRegistry::new();
        let handle = registry
            .register(BASE, SIZE, MmioCachePolicy::Uncacheable)
            .unwrap();
        (registry, handle)
    }

    #[test]
    fn supports_all_widths_and_uses_absolute_alignment() {
        let (registry, handle) = setup();
        let mut region = MmioOperationRegion::new(
            &registry,
            handle,
            BASE,
            SIZE,
            MmioCachePolicy::Uncacheable,
            TestAccess::new(SIZE as usize),
        )
        .unwrap();

        // BASE is unaligned, but BASE + 1 is naturally aligned for a 32-bit access.
        region
            .write(1, MmioOperationWidth::Dword, 0x1234_5678)
            .unwrap();
        assert_eq!(region.read(1, MmioOperationWidth::Dword), Ok(0x1234_5678));
        region.write(5, MmioOperationWidth::Byte, 0xA5).unwrap();
        region.write(7, MmioOperationWidth::Word, 0xBEEF).unwrap();
        region
            .write(13, MmioOperationWidth::Qword, 0x1122_3344_5566_7788)
            .unwrap();
        assert_eq!(region.read(5, MmioOperationWidth::Byte), Ok(0xA5));
        assert_eq!(region.read(7, MmioOperationWidth::Word), Ok(0xBEEF));
        assert_eq!(
            region.read(13, MmioOperationWidth::Qword),
            Ok(0x1122_3344_5566_7788)
        );
    }

    #[test]
    fn active_region_lease_blocks_unmap_until_drop() {
        let (registry, handle) = setup();
        let region = MmioOperationRegion::new(
            &registry,
            handle,
            BASE,
            SIZE,
            MmioCachePolicy::Uncacheable,
            TestAccess::new(SIZE as usize),
        )
        .unwrap();
        assert_eq!(
            registry.reserve_unmap(handle),
            Err(MmioRegistryError::ActiveUsers)
        );
        drop(region);
        assert!(registry.reserve_unmap(handle).is_ok());
    }

    #[test]
    fn rejects_misaligned_out_of_bounds_and_oversized_writes() {
        let (registry, handle) = setup();
        let mut region = MmioOperationRegion::new(
            &registry,
            handle,
            BASE,
            SIZE,
            MmioCachePolicy::Uncacheable,
            TestAccess::new(SIZE as usize),
        )
        .unwrap();

        assert_eq!(
            region.read(0, MmioOperationWidth::Dword),
            Err(MmioOperationRegionError::MisalignedAccess)
        );
        assert_eq!(
            region.read(SIZE - 3, MmioOperationWidth::Dword),
            Err(MmioOperationRegionError::OutOfBounds)
        );
        assert_eq!(
            region.write(0, MmioOperationWidth::Byte, 0x100),
            Err(MmioOperationRegionError::ValueTooWide)
        );
        assert_eq!(
            region.read(u64::MAX, MmioOperationWidth::Byte),
            Err(MmioOperationRegionError::OutOfBounds)
        );
    }

    #[test]
    fn rejects_handle_for_unrelated_physical_range() {
        let (registry, handle) = setup();
        let result = MmioOperationRegion::new(
            &registry,
            handle,
            BASE + SIZE,
            1,
            MmioCachePolicy::Uncacheable,
            TestAccess::new(1),
        );
        assert!(matches!(
            result,
            Err(MmioOperationRegionError::Registry(
                MmioRegistryError::InvalidGeometry
            ))
        ));
    }
}
