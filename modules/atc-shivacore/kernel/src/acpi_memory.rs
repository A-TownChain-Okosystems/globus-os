//! Validated access to ACPI firmware tables through the bootloader direct map.
//!
//! This is deliberately read-only. AML OperationRegion access is not routed
//! through this view; that requires the separate, permissioned ACPI Handler
//! backed by the MMIO registry and PCI/I/O services.

use bootloader_api::info::MemoryRegions;
use x86_64::VirtAddr;

/// Physical-memory read failures for firmware table access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcpiMemoryError {
    /// Physical range arithmetic overflowed or the range is empty.
    InvalidRange,
    /// The complete range is not contained in one bootloader memory region.
    OutsideMemoryMap,
    /// The direct-map virtual address is not canonical.
    NonCanonicalAddress,
}

/// Read-only access to firmware memory using the bootloader's physical direct map.
pub struct AcpiPhysicalMemory<'a> {
    physical_memory_offset: u64,
    memory_regions: &'a MemoryRegions,
}

impl<'a> AcpiPhysicalMemory<'a> {
    /// Construct a view after validating the direct-map offset.
    pub fn new(
        physical_memory_offset: u64,
        memory_regions: &'a MemoryRegions,
    ) -> Result<Self, AcpiMemoryError> {
        VirtAddr::try_new(physical_memory_offset)
            .map_err(|_| AcpiMemoryError::NonCanonicalAddress)?;
        Ok(Self {
            physical_memory_offset,
            memory_regions,
        })
    }

    /// Read a complete firmware range. A read may not cross memory-map regions.
    pub fn read(
        &self,
        physical_address: u64,
        length: usize,
    ) -> Result<&'a [u8], AcpiMemoryError> {
        if length == 0 {
            return Err(AcpiMemoryError::InvalidRange);
        }
        let length_u64 = u64::try_from(length).map_err(|_| AcpiMemoryError::InvalidRange)?;
        let end = physical_address
            .checked_add(length_u64)
            .ok_or(AcpiMemoryError::InvalidRange)?;
        let contained = self
            .memory_regions
            .iter()
            .any(|region| region.start <= physical_address && end <= region.end);
        if !contained {
            return Err(AcpiMemoryError::OutsideMemoryMap);
        }
        let virtual_address = self
            .physical_memory_offset
            .checked_add(physical_address)
            .ok_or(AcpiMemoryError::InvalidRange)?;
        let virtual_address =
            VirtAddr::try_new(virtual_address).map_err(|_| AcpiMemoryError::NonCanonicalAddress)?;

        // SAFETY: BOOTLOADER_CONFIG requests the bootloader physical-memory
        // direct map. The complete, non-empty physical range was checked
        // against one reported memory region, and its virtual address is
        // checked for canonicality. The returned borrow cannot outlive this
        // view, whose region map is borrowed from BootInfo.
        Ok(unsafe { core::slice::from_raw_parts(virtual_address.as_ptr(), length) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains_range(regions: &[(u64, u64)], start: u64, length: u64) -> bool {
        let Some(end) = start.checked_add(length) else {
            return false;
        };
        length != 0 && regions.iter().any(|(region_start, region_end)| {
            *region_start <= start && end <= *region_end
        })
    }

    #[test]
    fn firmware_range_must_fit_inside_one_region() {
        let regions = [(0x1000, 0x3000), (0x4000, 0x6000)];
        assert!(contains_range(&regions, 0x1800, 0x800));
        assert!(!contains_range(&regions, 0x2800, 0x2000));
        assert!(!contains_range(&regions, 0x3500, 0x100));
    }

    #[test]
    fn empty_and_overflowing_firmware_ranges_are_rejected() {
        let regions = [(0, u64::MAX)];
        assert!(!contains_range(&regions, 0x1000, 0));
        assert!(!contains_range(&regions, u64::MAX - 3, 8));
    }
}
