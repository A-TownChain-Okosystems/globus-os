//! x86-64 volatile backend for registry-owned MMIO OperationRegions.

use core::ptr::{NonNull, read_volatile, write_volatile};
use core::sync::atomic::compiler_fence;

use globus_devices::mmio::MmioCachePolicy;
use globus_devices::mmio_operation_region::{
    MmioOperationRegion, MmioOperationRegionAccess, MmioOperationRegionError,
    MmioOperationWidth,
};
use globus_devices::mmio_registry::{
    MmioMappingHandle, SynchronizedMmioMappingRegistry,
};

/// Failure while constructing the x86-64 volatile access backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VolatileMmioAccessError {
    /// A null virtual base cannot represent a mapped MMIO window.
    NullBase,
    /// The window is empty or cannot be represented by the kernel pointer width.
    InvalidSize,
}

/// Volatile access to an identity-mapped MMIO window.
///
/// The backend is intentionally private to the kernel. Callers obtain it only
/// through the registry-bound constructor below.
pub(crate) struct VolatileMmioAccess {
    base: NonNull<u8>,
    size: usize,
}

impl VolatileMmioAccess {
    /// Creates a backend over a writable, identity-mapped MMIO range.
    ///
    /// # Safety
    /// The complete range [base, base + size) must be a live writable MMIO
    /// mapping for the lifetime of the resulting OperationRegion. The caller
    /// must hold or immediately acquire the matching registry lease before
    /// performing any access.
    unsafe fn new(base: *mut u8, size: u64) -> Result<Self, VolatileMmioAccessError> {
        if size == 0 {
            return Err(VolatileMmioAccessError::InvalidSize);
        }
        let size = usize::try_from(size).map_err(|_| VolatileMmioAccessError::InvalidSize)?;
        let base = NonNull::new(base).ok_or(VolatileMmioAccessError::NullBase)?;
        Ok(Self { base, size })
    }

    fn pointer(&self, offset: u64) -> *mut u8 {
        let offset = usize::try_from(offset).expect("validated MMIO offset fits usize");
        assert!(offset < self.size, "validated MMIO offset is inside the window");
        // The region's bounds check proves offset < size. The mapping lease
        // prevents page-table teardown until the region is dropped.
        unsafe { self.base.as_ptr().add(offset) }
    }
}

// SAFETY: the constructor is unsafe and documents that the pointer is the
// exact live identity-mapped MMIO range. OperationRegion bounds/alignment
// checks constrain every access, and its registry lease pins the mapping.
unsafe impl MmioOperationRegionAccess for VolatileMmioAccess {
    fn read(&self, offset: u64, width: MmioOperationWidth) -> u64 {
        let pointer = self.pointer(offset);
        match width {
            MmioOperationWidth::Byte => u64::from(unsafe { read_volatile(pointer) }),
            MmioOperationWidth::Word => {
                u64::from(unsafe { read_volatile(pointer.cast::<u16>()) })
            }
            MmioOperationWidth::Dword => {
                u64::from(unsafe { read_volatile(pointer.cast::<u32>()) })
            }
            MmioOperationWidth::Qword => unsafe { read_volatile(pointer.cast::<u64>()) },
        }
    }

    fn write(&mut self, offset: u64, width: MmioOperationWidth, value: u64) {
        let pointer = self.pointer(offset);
        match width {
            MmioOperationWidth::Byte => unsafe { write_volatile(pointer, value as u8) },
            MmioOperationWidth::Word => {
                unsafe { write_volatile(pointer.cast::<u16>(), value as u16) }
            }
            MmioOperationWidth::Dword => {
                unsafe { write_volatile(pointer.cast::<u32>(), value as u32) }
            }
            MmioOperationWidth::Qword => {
                unsafe { write_volatile(pointer.cast::<u64>(), value) }
            }
        }
    }

    fn fence(&mut self) {
        compiler_fence(core::sync::atomic::Ordering::SeqCst);
        // x86 MFENCE orders prior MMIO writes before subsequent device accesses.
        unsafe {
            core::arch::asm!("mfence", options(nostack, preserves_flags));
        }
        compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}

/// Creates a volatile OperationRegion for a mapping already owned by the
/// canonical registry.
///
/// # Safety
/// The supplied physical base must be identity-mapped to a writable MMIO
/// virtual range of at least size bytes. The handle must describe that exact
/// registered range. The returned region acquires an active registry lease;
/// the caller must not bypass the registry to unmap the pages.
pub(crate) unsafe fn from_registered_mapping<'a>(
    registry: &'a SynchronizedMmioMappingRegistry,
    handle: MmioMappingHandle,
    physical_base: u64,
    size: u64,
) -> Result<
    MmioOperationRegion<'a, VolatileMmioAccess>,
    VolatileMmioAccessErrorOrRegion,
> {
    let access = unsafe { VolatileMmioAccess::new(physical_base as *mut u8, size) }
        .map_err(VolatileMmioAccessErrorOrRegion::Backend)?;
    // The pointer is only stored at this point. No pointer arithmetic or
    // volatile access occurs until MmioOperationRegion::new has acquired the
    // active registry lease; if unmapping wins the race, lease acquisition
    // fails and the backend is dropped without dereferencing the pointer.
    MmioOperationRegion::new(
        registry,
        handle,
        physical_base,
        size,
        MmioCachePolicy::Uncacheable,
        access,
    )
    .map_err(VolatileMmioAccessErrorOrRegion::Region)
}

/// Error from backend construction or registry-bound region creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VolatileMmioAccessErrorOrRegion {
    /// Invalid pointer or size.
    Backend(VolatileMmioAccessError),
    /// Registry or OperationRegion validation failed.
    Region(MmioOperationRegionError),
}
