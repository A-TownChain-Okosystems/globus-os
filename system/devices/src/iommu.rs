//! IOMMU/DMA isolation contract.
//!
//! The implementation must be backed by the platform IOMMU; device services
//! receive only explicitly authorized DMA domains.

use super::DeviceId;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Kennung einer DMA-Domain.
pub struct DmaDomainId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Abbildung einer Geraeteadresse auf physischen Speicher.
pub struct DmaRegion {
    /// Geraeteseitige Adresse.
    pub iova: u64,
    /// Physische Zieladresse.
    pub physical: u64,
    /// Laenge der Abbildung in Byte.
    pub length: u64,
    /// True, wenn das Geraet schreiben darf.
    pub writable: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Fehler der IOMMU.
pub enum IommuError {
    /// Die Region ist leer oder laeuft ueber.
    InvalidRegion,
    /// Die Domain existiert nicht.
    DomainNotFound,
    /// Die Abbildung ist nicht erlaubt.
    MappingDenied,
    /// Das Geraet ist bereits einer Domain zugeordnet.
    DeviceAlreadyAssigned,
    /// Das Geraet ist der Domain nicht zugeordnet.
    DeviceNotAssigned,
}

/// Abbildung von Geraeteadressen auf Speicher.
pub trait Iommu {
    /// Legt eine DMA-Domain an.
    fn create_domain(&mut self, domain: DmaDomainId) -> Result<(), IommuError>;
    /// Ordnet ein Geraet einer Domain zu.
    fn assign_device(&mut self, domain: DmaDomainId, device: DeviceId) -> Result<(), IommuError>;
    /// Bildet eine Region in einer Domain ab.
    fn map(&mut self, domain: DmaDomainId, region: DmaRegion) -> Result<(), IommuError>;
    /// Hebt die Abbildung an dieser Adresse auf.
    fn unmap(&mut self, domain: DmaDomainId, iova: u64) -> Result<(), IommuError>;
}

/// Granularitaet, auf die Abbildungen ausgerichtet sein muessen (4 KiB).
pub const IOMMU_GRANULE: u64 = 4096;

/// Prueft Ausrichtung, Laenge und Ueberlauf einer Region.
///
/// Eine Abbildung, die nicht auf der Granularitaet liegt, beschreibt keine
/// ganze Seitentabelle und wird abgewiesen, statt aufgerundet zu werden.
///
/// # Errors
/// [`IommuError::InvalidRegion`] bei Laenge null, falscher Ausrichtung oder
/// Ueberlauf.
pub fn validate_region(region: DmaRegion) -> Result<(), IommuError> {
    if region.length == 0
        || !region.iova.is_multiple_of(IOMMU_GRANULE)
        || !region.physical.is_multiple_of(IOMMU_GRANULE)
        || !region.length.is_multiple_of(IOMMU_GRANULE)
        || region.iova.checked_add(region.length).is_none()
        || region.physical.checked_add(region.length).is_none()
    {
        return Err(IommuError::InvalidRegion);
    }
    Ok(())
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// IOMMU in Software, fuer Tests und als Vorlage.
pub struct SoftwareIommu {
    domains: Vec<DomainState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DomainState {
    id: DmaDomainId,
    devices: Vec<DeviceId>,
    mappings: Vec<DmaRegion>,
}

impl SoftwareIommu {
    fn domain_mut(&mut self, id: DmaDomainId) -> Result<&mut DomainState, IommuError> {
        self.domains
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(IommuError::DomainNotFound)
    }
    fn domain(&self, id: DmaDomainId) -> Result<&DomainState, IommuError> {
        self.domains
            .iter()
            .find(|d| d.id == id)
            .ok_or(IommuError::DomainNotFound)
    }
}

impl Iommu for SoftwareIommu {
    fn create_domain(&mut self, domain: DmaDomainId) -> Result<(), IommuError> {
        if self.domains.iter().any(|d| d.id == domain) {
            return Err(IommuError::MappingDenied);
        }
        self.domains.push(DomainState {
            id: domain,
            devices: Vec::new(),
            mappings: Vec::new(),
        });
        self.domains.sort_by_key(|d| d.id);
        Ok(())
    }
    fn assign_device(&mut self, domain: DmaDomainId, device: DeviceId) -> Result<(), IommuError> {
        if self.domains.iter().any(|d| d.devices.contains(&device)) {
            return Err(IommuError::DeviceAlreadyAssigned);
        }
        let state = self.domain_mut(domain)?;
        state.devices.push(device);
        state.devices.sort();
        Ok(())
    }
    fn map(&mut self, domain: DmaDomainId, region: DmaRegion) -> Result<(), IommuError> {
        validate_region(region)?;
        let state = self.domain_mut(domain)?;
        let end = region.iova + region.length;
        if state
            .mappings
            .iter()
            .any(|m| region.iova < m.iova + m.length && m.iova < end)
        {
            return Err(IommuError::MappingDenied);
        }
        state.mappings.push(region);
        state.mappings.sort_by_key(|m| m.iova);
        Ok(())
    }
    fn unmap(&mut self, domain: DmaDomainId, iova: u64) -> Result<(), IommuError> {
        let state = self.domain_mut(domain)?;
        let before = state.mappings.len();
        state.mappings.retain(|m| m.iova != iova);
        if before == state.mappings.len() {
            return Err(IommuError::MappingDenied);
        }
        Ok(())
    }
}

impl SoftwareIommu {
    /// Alle Abbildungen einer Domain.
    pub fn mappings(&self, domain: DmaDomainId) -> Result<&[DmaRegion], IommuError> {
        Ok(&self.domain(domain)?.mappings)
    }

    /// Bildet eine Region nur ab, wenn das Geraet dieser Domain zugeordnet ist.
    ///
    /// Das ist der autorisierte Pfad: eine Domain ohne zugeordnetes Geraet
    /// bekommt keine Abbildung. [`Iommu::map`] bleibt der ungepruefte
    /// Verwaltungspfad fuer den Domain-Aufbau.
    ///
    /// # Errors
    /// [`IommuError::DeviceNotAssigned`], wenn das Geraet nicht zu dieser
    /// Domain gehoert, sonst wie [`Iommu::map`].
    pub fn map_for(
        &mut self,
        device: DeviceId,
        domain: DmaDomainId,
        region: DmaRegion,
    ) -> Result<(), IommuError> {
        if !self.domain(domain)?.devices.contains(&device) {
            return Err(IommuError::DeviceNotAssigned);
        }
        self.map(domain, region)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_zero_length_dma() {
        assert_eq!(
            validate_region(DmaRegion {
                iova: 0,
                physical: 0,
                length: 0,
                writable: false
            }),
            Err(IommuError::InvalidRegion)
        );
    }
    #[test]
    fn isolates_domains_and_devices() {
        let mut iommu = SoftwareIommu::default();
        iommu.create_domain(DmaDomainId(1)).unwrap();
        iommu.create_domain(DmaDomainId(2)).unwrap();
        iommu.assign_device(DmaDomainId(1), DeviceId(7)).unwrap();
        assert_eq!(
            iommu.assign_device(DmaDomainId(2), DeviceId(7)),
            Err(IommuError::DeviceAlreadyAssigned)
        );
        iommu
            .map(
                DmaDomainId(1),
                DmaRegion {
                    iova: 0x1000,
                    physical: 0x8000,
                    length: 0x1000,
                    writable: true,
                },
            )
            .unwrap();
        assert_eq!(
            iommu.map(
                DmaDomainId(1),
                DmaRegion {
                    iova: 0x1000,
                    physical: 0x9000,
                    length: 0x1000,
                    writable: true
                }
            ),
            Err(IommuError::MappingDenied)
        );
        assert_eq!(iommu.mappings(DmaDomainId(2)).unwrap(), &[]);
    }

    fn region(iova: u64, physical: u64, length: u64) -> DmaRegion {
        DmaRegion {
            iova,
            physical,
            length,
            writable: true,
        }
    }

    #[test]
    fn iommu_001_unassigned_device_is_rejected() {
        let mut iommu = SoftwareIommu::default();
        let domain = DmaDomainId(1);
        iommu.create_domain(domain).unwrap();
        let first = region(0x1000, 0x8000, 0x1000);
        assert_eq!(
            iommu.map_for(DeviceId(7), domain, first),
            Err(IommuError::DeviceNotAssigned)
        );
        assert!(iommu.mappings(domain).unwrap().is_empty());

        iommu.assign_device(domain, DeviceId(7)).unwrap();
        assert_eq!(iommu.map_for(DeviceId(7), domain, first), Ok(()));
        // Ein fremdes Geraet bekommt keine Abbildung in dieser Domain.
        assert_eq!(
            iommu.map_for(DeviceId(8), domain, region(0x2000, 0xa000, 0x1000)),
            Err(IommuError::DeviceNotAssigned)
        );
        // Eine unbekannte Domain meldet den Grund.
        assert_eq!(
            iommu.map_for(DeviceId(7), DmaDomainId(2), first),
            Err(IommuError::DomainNotFound)
        );
    }

    #[test]
    fn iommu_002_overlapping_regions_are_rejected() {
        let mut iommu = SoftwareIommu::default();
        let domain = DmaDomainId(1);
        iommu.create_domain(domain).unwrap();
        iommu.map(domain, region(0x1000, 0x8000, 0x2000)).unwrap();
        assert_eq!(
            iommu.map(domain, region(0x2000, 0x9000, 0x1000)),
            Err(IommuError::MappingDenied)
        );
        // Direkt anschliessend ist kein Konflikt.
        assert_eq!(iommu.map(domain, region(0x3000, 0xa000, 0x1000)), Ok(()));
        assert_eq!(iommu.mappings(domain).unwrap().len(), 2);
    }

    #[test]
    fn iommu_003_unaligned_regions_are_rejected() {
        let mut iommu = SoftwareIommu::default();
        let domain = DmaDomainId(1);
        iommu.create_domain(domain).unwrap();
        for misaligned in [
            region(0x1800, 0x8000, 0x1000),
            region(0x1000, 0x8800, 0x1000),
            region(0x1000, 0x8000, 0x800),
        ] {
            assert_eq!(
                iommu.map(domain, misaligned),
                Err(IommuError::InvalidRegion),
                "{misaligned:?}"
            );
        }
        assert!(iommu.mappings(domain).unwrap().is_empty());
    }
}
