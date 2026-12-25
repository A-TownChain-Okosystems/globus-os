//! Validated PCI BAR reservation and MMIO registry lifecycle.
//!
//! This module joins the PCI resource aperture with the canonical MMIO mapping
//! registry. The platform must construct it from a validated PCI host-bridge
//! memory aperture; it must not use a guessed global physical-address range.
//! BAR probing/configuration and page-table edits remain privileged platform
//! operations.

use crate::acpi_resources::ResourceRange;
use crate::mmio::MmioCachePolicy;
use crate::mmio_registry::{
    MmioMappingHandle, MmioRegistryError, MmioUnmapPlan, MmioUnmapReservation,
    SynchronizedMmioMappingRegistry,
};
use crate::pci::{BarKind, PciAddress, PciBar, PciError, validate_bar};
use crate::pci_resource::{PciResourceError, PciResourceManager, ReservationId};
use core::sync::atomic::{AtomicU64, Ordering};

static NEXT_REGISTRY_ID: AtomicU64 = AtomicU64::new(1);

/// Failure while validating or transitioning a PCI BAR mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PciBarMappingError {
    /// The BAR descriptor failed structural validation.
    InvalidBar(PciError),
    /// Port-I/O BARs cannot be represented by an MMIO page mapping.
    PortIoUnsupported,
    /// The selected policy is not implemented by the current x86 MMIO backend.
    UnsupportedCachePolicy,
    /// The BAR lies outside the host bridge's validated MMIO aperture or conflicts.
    Resource(PciResourceError),
    /// The canonical MMIO registry rejected the lifecycle operation.
    Mmio(MmioRegistryError),
    /// The lease belongs to a different BAR mapping registry.
    RegistryMismatch,
    /// No further unique registry identity can be allocated.
    RegistryIdExhausted,
    /// A failed cross-registry operation could not safely roll back; the PCI
    /// aperture reservation is intentionally retained to prevent reuse.
    RollbackFailed,
    /// The lease is already released or is in an invalid transition state.
    InvalidLeaseState,
}

/// A live PCI BAR mapping registration.
///
/// This object deliberately has no implicit Drop unmap: callers must perform
/// the architecture-specific PTE/TLB teardown and commit it through
/// `complete_release`. Losing a lease without release leaves the BAR reserved
/// and therefore fails closed.
#[derive(Debug)]
pub struct PciBarMappingLease {
    owner: PciAddress,
    bar: PciBar,
    reservation_id: ReservationId,
    mapping_handle: MmioMappingHandle,
    active: bool,
    registry_id: u64,
}

impl PciBarMappingLease {
    /// PCI function that owns this BAR.
    pub const fn owner(&self) -> PciAddress {
        self.owner
    }
    /// Validated BAR descriptor.
    pub const fn bar(&self) -> PciBar {
        self.bar
    }
    /// PCI resource reservation identifier.
    pub const fn reservation_id(&self) -> ReservationId {
        self.reservation_id
    }
    /// Canonical MMIO registry handle used by the page-table backend.
    pub const fn mapping_handle(&self) -> MmioMappingHandle {
        self.mapping_handle
    }
    /// Whether this lease still owns an active MMIO user reference.
    pub const fn is_active(&self) -> bool {
        self.active
    }
}

/// Coordinates PCI BAR address reservations with the canonical MMIO registry.
#[derive(Debug)]
pub struct PciBarMappingRegistry {
    resources: PciResourceManager,
    registry_id: u64,
}

impl PciBarMappingRegistry {
    /// Creates a coordinator over a firmware-discovered PCI MMIO aperture
    /// `[aperture_start, aperture_end)`.
    pub fn new(aperture_start: u64, aperture_end: u64) -> Result<Self, PciBarMappingError> {
        let resources = PciResourceManager::new(aperture_start, aperture_end)
            .map_err(PciBarMappingError::Resource)?;
        Self::from_resources(resources)
    }

    /// Creates a coordinator from a PCI host bridge's validated ACPI _CRS.
    /// Explicit Extended-descriptor consumers and non-memory resources are
    /// excluded. Legacy Word/DWord/QWord descriptors are treated as windows
    /// in this PCI-root-bridge context, per ACPI 6.6 compatibility semantics.
    pub fn from_acpi_resources(ranges: &[ResourceRange]) -> Result<Self, PciBarMappingError> {
        let resources = PciResourceManager::from_acpi_resources(ranges)
            .map_err(PciBarMappingError::Resource)?;
        Self::from_resources(resources)
    }

    fn from_resources(resources: PciResourceManager) -> Result<Self, PciBarMappingError> {
        let registry_id = NEXT_REGISTRY_ID
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| PciBarMappingError::RegistryIdExhausted)?;
        Ok(Self {
            resources,
            registry_id,
        })
    }

    fn validate_lease_owner(&self, lease: &PciBarMappingLease) -> Result<(), PciBarMappingError> {
        if self.registry_id != lease.registry_id
            || !self.resources.reservations().iter().any(|reservation| {
                reservation.id == lease.reservation_id
                    && reservation.owner == lease.owner
                    && reservation.index == lease.bar.index
                    && reservation.kind == lease.bar.kind
                    && reservation.start == lease.bar.base
                    && reservation.length == lease.bar.size
            })
        {
            return Err(PciBarMappingError::RegistryMismatch);
        }
        Ok(())
    }

    /// Reserves a validated memory BAR and acquires its MMIO registry lease.
    ///
    /// The current platform supports UC for PCI register windows. WC is
    /// rejected even for prefetchable BARs until per-range MTRR compatibility
    /// and framebuffer-specific policy are implemented.
    pub fn register(
        &mut self,
        mmio: &SynchronizedMmioMappingRegistry,
        owner: PciAddress,
        bar: PciBar,
        policy: MmioCachePolicy,
    ) -> Result<PciBarMappingLease, PciBarMappingError> {
        if !owner.valid() {
            return Err(PciBarMappingError::InvalidBar(PciError::InvalidAddress));
        }
        validate_bar(bar).map_err(PciBarMappingError::InvalidBar)?;
        if bar.kind == BarKind::Io {
            return Err(PciBarMappingError::PortIoUnsupported);
        }
        if policy != MmioCachePolicy::Uncacheable {
            return Err(PciBarMappingError::UnsupportedCachePolicy);
        }

        // Reserve the PCI aperture first. If the MMIO registry rejects the
        // range, roll this reservation back before returning.
        let reservation_id = self
            .resources
            .reserve(owner, bar)
            .map_err(PciBarMappingError::Resource)?;
        let mapping_handle = match mmio.register(bar.base, bar.size, policy) {
            Ok(handle) => handle,
            Err(error) => {
                self.resources
                    .release(reservation_id)
                    .map_err(|_| PciBarMappingError::RollbackFailed)?;
                return Err(PciBarMappingError::Mmio(error));
            }
        };
        if let Err(error) = mmio.acquire(mapping_handle) {
            // The handle has not escaped this function. Retire its empty
            // registration before releasing the PCI aperture. If either
            // registry transition fails, keep the PCI reservation occupied:
            // releasing it could let another device claim a range whose MMIO
            // registry state is still live or uncertain.
            let reservation = mmio
                .reserve_unmap(mapping_handle)
                .map_err(|_| PciBarMappingError::RollbackFailed)?;
            if mmio.complete_unmap(reservation.clone()).is_err() {
                let _ = mmio.quarantine_unmap(reservation);
                return Err(PciBarMappingError::RollbackFailed);
            }
            self.resources
                .release(reservation_id)
                .map_err(|_| PciBarMappingError::RollbackFailed)?;
            return Err(PciBarMappingError::Mmio(error));
        }

        Ok(PciBarMappingLease {
            owner,
            bar,
            reservation_id,
            mapping_handle,
            active: true,
            registry_id: self.registry_id,
        })
    }

    /// Drops this lease's active reference and reserves the mapping for the
    /// architecture-specific unmap operation.
    ///
    /// If another user still holds the mapping, the operation is rolled back
    /// by reacquiring this lease's reference.
    pub fn begin_release(
        &self,
        mmio: &SynchronizedMmioMappingRegistry,
        lease: &mut PciBarMappingLease,
    ) -> Result<MmioUnmapReservation, PciBarMappingError> {
        self.validate_lease_owner(lease)?;
        if !lease.active {
            return Err(PciBarMappingError::InvalidLeaseState);
        }
        mmio.release_user(lease.mapping_handle)
            .map_err(PciBarMappingError::Mmio)?;
        lease.active = false;
        match mmio.reserve_unmap(lease.mapping_handle) {
            Ok(reservation) => Ok(reservation),
            Err(error) => {
                if mmio.acquire(lease.mapping_handle).is_err() {
                    // The PCI reservation remains held and the caller no
                    // longer has a usable lease. Report the failed recovery
                    // explicitly instead of returning only the first error.
                    return Err(PciBarMappingError::RollbackFailed);
                }
                lease.active = true;
                Err(PciBarMappingError::Mmio(error))
            }
        }
    }

    /// Commits a completed PTE/TLB teardown and releases the PCI aperture.
    /// The caller must invoke this only after every page in the reservation's
    /// unmap plan has been safely removed and invalidated.
    pub fn complete_release(
        &mut self,
        mmio: &SynchronizedMmioMappingRegistry,
        lease: &mut PciBarMappingLease,
        reservation: MmioUnmapReservation,
    ) -> Result<MmioUnmapPlan, PciBarMappingError> {
        self.validate_lease_owner(lease)?;
        if lease.active || reservation.handle() != lease.mapping_handle {
            return Err(PciBarMappingError::InvalidLeaseState);
        }
        let plan = mmio
            .complete_unmap(reservation)
            .map_err(PciBarMappingError::Mmio)?;
        self.resources
            .release(lease.reservation_id)
            .map_err(PciBarMappingError::Resource)?;
        // Prevent accidental reuse of the released token.
        lease.active = false;
        Ok(plan)
    }

    /// Aborts an unmap that failed before any PTE mutation and restores the
    /// active reference. Never use after a partial page-table teardown.
    pub fn abort_release(
        &self,
        mmio: &SynchronizedMmioMappingRegistry,
        lease: &mut PciBarMappingLease,
        reservation: MmioUnmapReservation,
    ) -> Result<(), PciBarMappingError> {
        self.validate_lease_owner(lease)?;
        if lease.active || reservation.handle() != lease.mapping_handle {
            return Err(PciBarMappingError::InvalidLeaseState);
        }
        mmio.abort_unmap(reservation)
            .map_err(PciBarMappingError::Mmio)?;
        if mmio.acquire(lease.mapping_handle).is_err() {
            // Do not release the PCI aperture: the MMIO record is live but
            // this lease could not be restored. Keep the inconsistency visible.
            return Err(PciBarMappingError::RollbackFailed);
        }
        lease.active = true;
        Ok(())
    }

    /// Permanently quarantines a partially unmapped BAR. Its PCI reservation
    /// intentionally remains occupied and the mapping cannot be reacquired.
    pub fn quarantine_release(
        &self,
        mmio: &SynchronizedMmioMappingRegistry,
        lease: &PciBarMappingLease,
        reservation: MmioUnmapReservation,
    ) -> Result<(), PciBarMappingError> {
        self.validate_lease_owner(lease)?;
        if lease.active || reservation.handle() != lease.mapping_handle {
            return Err(PciBarMappingError::InvalidLeaseState);
        }
        mmio.quarantine_unmap(reservation)
            .map_err(PciBarMappingError::Mmio)
    }

    /// Number of BAR address reservations currently held.
    pub fn reservation_count(&self) -> usize {
        self.resources.reservations().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER: PciAddress = PciAddress::new(0, 0, 3, 0);
    const APERTURE_START: u64 = 0x8000_0000;
    const APERTURE_END: u64 = 0x9000_0000;

    fn bar(index: u8, base: u64, size: u64) -> PciBar {
        PciBar {
            index,
            kind: BarKind::Memory32,
            base,
            size,
            prefetchable: false,
        }
    }

    #[test]
    fn rejects_bar_outside_firmware_aperture() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        assert!(matches!(
            coordinator.register(
                &mmio,
                OWNER,
                bar(0, 0x7000_0000, 0x1000),
                MmioCachePolicy::Uncacheable,
            ),
            Err(PciBarMappingError::Resource(
                PciResourceError::OutsideWindow
            ))
        ));
        assert_eq!(coordinator.reservation_count(), 0);
        assert!(mmio.is_empty());
    }

    #[test]
    fn rejects_overlapping_bar_ranges_before_mmio_registration() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let _first = coordinator
            .register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x2000),
                MmioCachePolicy::Uncacheable,
            )
            .unwrap();
        assert!(matches!(
            coordinator.register(
                &mmio,
                PciAddress::new(0, 0, 4, 0),
                bar(0, APERTURE_START + 0x1000, 0x1000),
                MmioCachePolicy::Uncacheable,
            ),
            Err(PciBarMappingError::Resource(PciResourceError::Conflict))
        ));
        assert_eq!(coordinator.reservation_count(), 1);
    }

    #[test]
    fn rejects_port_io_and_unimplemented_write_combining() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let port = PciBar {
            index: 0,
            kind: BarKind::Io,
            base: 0xC000,
            size: 0x100,
            prefetchable: false,
        };
        assert!(matches!(
            coordinator.register(&mmio, OWNER, port, MmioCachePolicy::Uncacheable),
            Err(PciBarMappingError::PortIoUnsupported)
        ));
        assert!(matches!(
            coordinator.register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x1000),
                MmioCachePolicy::WriteCombining
            ),
            Err(PciBarMappingError::UnsupportedCachePolicy)
        ));
        assert_eq!(coordinator.reservation_count(), 0);
        assert!(mmio.is_empty());
    }

    #[test]
    fn mapping_handle_is_leased_until_explicit_two_phase_release() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let mut lease = coordinator
            .register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x1000),
                MmioCachePolicy::Uncacheable,
            )
            .unwrap();
        assert!(lease.is_active());
        assert_eq!(
            mmio.reserve_unmap(lease.mapping_handle()),
            Err(MmioRegistryError::ActiveUsers)
        );
        let reservation = coordinator.begin_release(&mmio, &mut lease).unwrap();
        let plan = coordinator
            .complete_release(&mmio, &mut lease, reservation)
            .unwrap();
        assert!(!lease.is_active());
        assert_eq!(coordinator.reservation_count(), 0);
        assert_eq!(plan.pages(), &[APERTURE_START]);
        assert!(mmio.is_empty());
    }

    #[test]
    fn abort_release_restores_the_original_active_lease() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let mut lease = coordinator
            .register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x1000),
                MmioCachePolicy::Uncacheable,
            )
            .unwrap();

        let reservation = coordinator.begin_release(&mmio, &mut lease).unwrap();
        assert!(!lease.is_active());
        coordinator
            .abort_release(&mmio, &mut lease, reservation)
            .unwrap();

        assert!(lease.is_active());
        assert_eq!(
            mmio.reserve_unmap(lease.mapping_handle()),
            Err(MmioRegistryError::ActiveUsers)
        );
        assert_eq!(coordinator.reservation_count(), 1);

        let reservation = coordinator.begin_release(&mmio, &mut lease).unwrap();
        coordinator
            .complete_release(&mmio, &mut lease, reservation)
            .unwrap();
        assert_eq!(coordinator.reservation_count(), 0);
        assert!(mmio.is_empty());
    }

    #[test]
    fn failed_release_restores_lease_when_another_user_is_active() {
        let mut coordinator = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let mut lease = coordinator
            .register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x1000),
                MmioCachePolicy::Uncacheable,
            )
            .unwrap();
        mmio.acquire(lease.mapping_handle()).unwrap();
        assert_eq!(
            coordinator.begin_release(&mmio, &mut lease),
            Err(PciBarMappingError::Mmio(MmioRegistryError::ActiveUsers))
        );
        assert!(lease.is_active());
        mmio.release_user(lease.mapping_handle()).unwrap();
        let reservation = coordinator.begin_release(&mmio, &mut lease).unwrap();
        coordinator
            .complete_release(&mmio, &mut lease, reservation)
            .unwrap();
    }

    #[test]
    fn registry_from_acpi_resources_enforces_each_disjoint_aperture() {
        let range = |start| ResourceRange {
            kind: crate::acpi_resources::ResourceKind::Memory,
            minimum: start,
            maximum: start + 0xfff,
            translation_offset: 0,
            length: 0x1000,
            general_flags: Some(0),
            type_specific_flags: Some(0),
            producer: Some(true),
            type_specific_attributes: None,
        };
        let ranges = [range(0x8000_0000), range(0x9000_0000)];
        let mut registry = PciBarMappingRegistry::from_acpi_resources(&ranges).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();

        assert!(
            registry
                .register(
                    &mmio,
                    OWNER,
                    bar(0, 0x9000_0000, 0x1000),
                    MmioCachePolicy::Uncacheable,
                )
                .is_ok()
        );
        assert!(matches!(
            registry.register(
                &mmio,
                PciAddress::new(0, 0, 4, 0),
                bar(0, 0x8000_0000, 0x2000),
                MmioCachePolicy::Uncacheable,
            ),
            Err(PciBarMappingError::Resource(
                PciResourceError::OutsideWindow
            ))
        ));
        assert_eq!(registry.reservation_count(), 1);
    }

    #[test]
    fn rejects_a_lease_from_another_registry_instance() {
        let mut owner_registry = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let other_registry = PciBarMappingRegistry::new(APERTURE_START, APERTURE_END).unwrap();
        let mmio = SynchronizedMmioMappingRegistry::new();
        let mut lease = owner_registry
            .register(
                &mmio,
                OWNER,
                bar(0, APERTURE_START, 0x1000),
                MmioCachePolicy::Uncacheable,
            )
            .unwrap();

        assert_eq!(
            other_registry.begin_release(&mmio, &mut lease),
            Err(PciBarMappingError::RegistryMismatch)
        );
        assert!(lease.is_active());
        assert_eq!(
            mmio.reserve_unmap(lease.mapping_handle()),
            Err(MmioRegistryError::ActiveUsers)
        );

        let reservation = owner_registry.begin_release(&mmio, &mut lease).unwrap();
        owner_registry
            .complete_release(&mmio, &mut lease, reservation)
            .unwrap();
    }
}
