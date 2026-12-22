//! Seitenrahmen-Allokator fuer DMA-Puffer.
//!
//! Ein Geraet braucht physisch zusammenhaengenden, seitengerichteten Speicher.
//! Dieser Allokator verwaltet einen zusammenhaengenden Bereich und liefert nur
//! vollstaendig belegte Seitenlaeufe; Teilstuecke werden nicht herausgegeben.
//!
//! Fail-closed: Bei erschoepftem Pool, unbrauchbarer Geometrie oder Freigabe
//! eines nicht eigenen Puffers gibt es einen Fehler, niemals einen Puffer mit
//! Adresse null.

use alloc::vec;
use alloc::vec::Vec;

use crate::iommu::DmaRegion;

/// Groesse einer Speicherseite in Byte.
pub const PAGE_SIZE: u64 = 4096;

/// Fehler des Seitenrahmen-Allokators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmaAllocError {
    /// Der Pool hat keine Seite.
    EmptyPool,
    /// Basis nicht seitengerichtet, Groesse unstimmig oder Adressraum ueberlaufend.
    InvalidGeometry,
    /// Kein ausreichend grosser zusammenhaengender Lauf frei.
    OutOfMemory,
    /// Der Puffer gehoert nicht zu diesem Pool oder wurde bereits freigegeben.
    NotOwned,
    /// Der Kennungsraum ist erschoepft; es wird kein Puffer mehr vergeben.
    IdSpaceExhausted,
}

/// Ein zugewiesener DMA-Puffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DmaAllocation {
    /// Kennung der Allokation; sie identifiziert den Puffer bei der Freigabe.
    pub id: u64,
    /// Physische Startadresse, seitengerichtet.
    pub physical: u64,
    /// Belegte Laenge in Byte, Vielfaches der Seitengroesse.
    pub length: u64,
}

impl DmaAllocation {
    /// Abbildung fuer die IOMMU: Geraeteadresse auf diesen Puffer.
    pub fn region(&self, iova: u64, writable: bool) -> DmaRegion {
        DmaRegion {
            iova,
            physical: self.physical,
            length: self.length,
            writable,
        }
    }
}

/// Verwaltet einen zusammenhaengenden Seitenbereich.
#[derive(Debug, Clone)]
pub struct FrameAllocator {
    base: u64,
    pages: usize,
    used: Vec<bool>,
    records: Vec<AllocationRecord>,
    next_id: u64,
}

/// Aufzeichnung einer belegten Region.
///
/// Die Aufzeichnung ist die Wahrheit ueber eine Allokation: Freigabe vergleicht
/// die uebergebene Region mit ihr, statt aus Adresse und Laenge neu zu rechnen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AllocationRecord {
    /// Kennung, die der Aufrufer erhalten hat.
    id: u64,
    /// Erste belegte Seite.
    start: usize,
    /// Zahl der belegten Seiten.
    count: usize,
}

impl FrameAllocator {
    /// Neuer Allokator ueber `pages` Seiten ab `base`.
    ///
    /// `base` muss seitengerichtet sein, `pages` mindestens eins, und das Ende
    /// darf den Adressraum nicht ueberschreiten.
    pub fn new(base: u64, pages: usize) -> Result<Self, DmaAllocError> {
        if pages == 0 {
            return Err(DmaAllocError::EmptyPool);
        }
        if !base.is_multiple_of(PAGE_SIZE) {
            return Err(DmaAllocError::InvalidGeometry);
        }
        let bytes = (pages as u64)
            .checked_mul(PAGE_SIZE)
            .ok_or(DmaAllocError::InvalidGeometry)?;
        if base.checked_add(bytes).is_none() {
            return Err(DmaAllocError::InvalidGeometry);
        }
        Ok(Self {
            base,
            pages,
            used: vec![false; pages],
            records: Vec::new(),
            next_id: 0,
        })
    }

    /// Gesamtzahl der Seiten im Pool.
    pub fn total_pages(&self) -> usize {
        self.pages
    }

    /// Noch freie Seiten.
    pub fn free_pages(&self) -> usize {
        self.used.iter().filter(|u| !**u).count()
    }

    /// Belegt den ersten ausreichend grossen zusammenhaengenden Lauf.
    ///
    /// `bytes` wird auf volle Seiten aufgerundet. Ein Lauf, der ueber das
    /// Poolende hinausreicht, wird nicht in Teilstuecken vergeben.
    pub fn allocate(&mut self, bytes: u64) -> Result<DmaAllocation, DmaAllocError> {
        if bytes == 0 {
            return Err(DmaAllocError::InvalidGeometry);
        }
        let needed =
            usize::try_from(bytes.div_ceil(PAGE_SIZE)).map_err(|_| DmaAllocError::OutOfMemory)?;
        if needed > self.pages {
            return Err(DmaAllocError::OutOfMemory);
        }
        // Die Kennung wird vor dem Belegen der Seiten vergeben: ist der
        // Kennungsraum erschoepft, bleibt der Pool unveraendert. Ein
        // Ueberlauf des Zaehlers wuerde Kennungen wiederverwenden.
        let id = self.next_id;
        let next_id = id.checked_add(1).ok_or(DmaAllocError::IdSpaceExhausted)?;
        let mut start = 0usize;
        while start + needed <= self.pages {
            let frei = (start..start + needed).all(|i| !self.used[i]);
            if frei {
                for slot in self.used.iter_mut().skip(start).take(needed) {
                    *slot = true;
                }
                self.next_id = next_id;
                self.records.push(AllocationRecord {
                    id,
                    start,
                    count: needed,
                });
                let physical = self.base + (start as u64) * PAGE_SIZE;
                return Ok(DmaAllocation {
                    id,
                    physical,
                    length: (needed as u64) * PAGE_SIZE,
                });
            }
            start += 1;
        }
        Err(DmaAllocError::OutOfMemory)
    }

    /// Gibt einen Puffer frei, der genau so von diesem Pool vergeben wurde.
    ///
    /// Freigegeben wird ueber die Kennung der Allokation, nicht ueber einen neu
    /// berechneten Bereich. Damit sind drei Faelle abgedeckt, die eine reine
    /// Bereichspruefung durchgelassen haette: die zweite Freigabe derselben
    /// Kennung, die Freigabe eines Teilstuecks einer laufenden Allokation, und
    /// eine Allokation mit verfaelschter Laenge, deren `start + count` den
    /// Wertebereich ueberlaeuft.
    pub fn free(&mut self, allocation: DmaAllocation) -> Result<(), DmaAllocError> {
        let position = self
            .records
            .iter()
            .position(|record| record.id == allocation.id)
            .ok_or(DmaAllocError::NotOwned)?;
        let record = self.records[position];
        let expected_physical = (record.start as u64)
            .checked_mul(PAGE_SIZE)
            .and_then(|offset| self.base.checked_add(offset))
            .ok_or(DmaAllocError::NotOwned)?;
        let expected_length = (record.count as u64)
            .checked_mul(PAGE_SIZE)
            .ok_or(DmaAllocError::NotOwned)?;
        if allocation.physical != expected_physical || allocation.length != expected_length {
            return Err(DmaAllocError::NotOwned);
        }
        let end = record
            .start
            .checked_add(record.count)
            .ok_or(DmaAllocError::NotOwned)?;
        if end > self.pages {
            return Err(DmaAllocError::NotOwned);
        }
        for slot in self.used.iter_mut().skip(record.start).take(record.count) {
            *slot = false;
        }
        self.records.swap_remove(position);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: u64 = 0x1000_0000;

    #[test]
    fn rejects_invalid_geometry() {
        assert_eq!(
            FrameAllocator::new(BASE, 0).unwrap_err(),
            DmaAllocError::EmptyPool
        );
        assert_eq!(
            FrameAllocator::new(BASE + 8, 4).unwrap_err(),
            DmaAllocError::InvalidGeometry
        );
        assert_eq!(
            FrameAllocator::new(u64::MAX - 8, 4).unwrap_err(),
            DmaAllocError::InvalidGeometry
        );
    }

    #[test]
    fn allocates_page_aligned_contiguous_memory() {
        let mut a = FrameAllocator::new(BASE, 4).unwrap();
        let first = a.allocate(1).unwrap();
        let second = a.allocate(1).unwrap();
        assert_eq!(first.physical, BASE);
        assert_eq!(first.length, PAGE_SIZE);
        assert_eq!(second.physical, BASE + PAGE_SIZE);
        assert_eq!(a.free_pages(), 2);
    }

    #[test]
    fn multi_page_request_is_rounded_up() {
        let mut a = FrameAllocator::new(BASE, 4).unwrap();
        let block = a.allocate(PAGE_SIZE + 1).unwrap();
        assert_eq!(block.length, 2 * PAGE_SIZE);
        assert_eq!(a.free_pages(), 2);
    }

    #[test]
    fn exhaustion_fails_closed() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        a.allocate(PAGE_SIZE).unwrap();
        a.allocate(PAGE_SIZE).unwrap();
        assert_eq!(a.allocate(1).unwrap_err(), DmaAllocError::OutOfMemory);
        assert_eq!(a.allocate(0).unwrap_err(), DmaAllocError::InvalidGeometry);
        assert_eq!(a.free_pages(), 0);
    }

    #[test]
    fn freed_pages_are_reused() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        let first = a.allocate(PAGE_SIZE).unwrap();
        let second = a.allocate(PAGE_SIZE).unwrap();
        a.free(first).unwrap();
        let wieder = a.allocate(PAGE_SIZE).unwrap();
        assert_eq!(wieder.physical, first.physical);
        assert_eq!(a.free_pages(), 0);
        assert!(second.length > 0);
    }

    #[test]
    fn double_free_is_rejected() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        let block = a.allocate(PAGE_SIZE).unwrap();
        a.free(block).unwrap();
        assert_eq!(a.free(block).unwrap_err(), DmaAllocError::NotOwned);
    }

    #[test]
    fn foreign_buffer_is_rejected() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        let fremd = DmaAllocation {
            id: u64::MAX,
            physical: BASE + 8,
            length: PAGE_SIZE,
        };
        assert_eq!(a.free(fremd).unwrap_err(), DmaAllocError::NotOwned);
        let ausserhalb = DmaAllocation {
            id: u64::MAX,
            physical: BASE + 4 * PAGE_SIZE,
            length: PAGE_SIZE,
        };
        assert_eq!(a.free(ausserhalb).unwrap_err(), DmaAllocError::NotOwned);
    }

    #[test]
    fn dma_001_allocation_has_a_unique_identity() {
        let mut a = FrameAllocator::new(BASE, 4).unwrap();
        let first = a.allocate(PAGE_SIZE).unwrap();
        let second = a.allocate(PAGE_SIZE).unwrap();
        assert_ne!(first.id, second.id);
        assert_eq!(first.physical, BASE);
        assert!(first.physical.is_multiple_of(PAGE_SIZE));
        assert!(first.length.is_multiple_of(PAGE_SIZE));
        a.free(first).unwrap();
        a.free(second).unwrap();
        assert_eq!(a.free_pages(), 4);
        // Eine neue Allokation bekommt keine bereits vergebene Kennung.
        let third = a.allocate(PAGE_SIZE).unwrap();
        assert!(third.id > second.id);
        assert_ne!(third.id, first.id);
    }

    #[test]
    fn dma_002_free_with_overflowing_length_is_rejected() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        let block = a.allocate(PAGE_SIZE).unwrap();
        // Verfaelschte Laenge: `start + count` haette hier den Wertebereich
        // verlassen und die Bereichspruefung umgangen.
        let forged = DmaAllocation {
            id: block.id,
            physical: block.physical,
            length: u64::MAX - (PAGE_SIZE - 1),
        };
        assert_eq!(a.free(forged).unwrap_err(), DmaAllocError::NotOwned);
        // Die echte Allokation ist unberuehrt und laesst sich freigeben.
        assert_eq!(a.free(block), Ok(()));
        assert_eq!(a.free_pages(), 2);
    }

    #[test]
    fn dma_003_partial_and_double_free_are_rejected() {
        let mut a = FrameAllocator::new(BASE, 4).unwrap();
        let block = a.allocate(2 * PAGE_SIZE).unwrap();
        let half = DmaAllocation {
            id: block.id,
            physical: block.physical,
            length: PAGE_SIZE,
        };
        assert_eq!(a.free(half).unwrap_err(), DmaAllocError::NotOwned);
        assert_eq!(a.free(block), Ok(()));
        assert_eq!(a.free(block).unwrap_err(), DmaAllocError::NotOwned);
        assert_eq!(a.free_pages(), 4);
    }

    #[test]
    fn allocation_maps_to_valid_iommu_region() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        let block = a.allocate(2 * PAGE_SIZE).unwrap();
        let region = block.region(0x8000, true);
        assert_eq!(region.physical, block.physical);
        assert_eq!(region.length, block.length);
        assert!(crate::iommu::validate_region(region).is_ok());
    }

    #[test]
    fn exhausted_id_space_is_rejected() {
        let mut a = FrameAllocator::new(BASE, 2).unwrap();
        a.next_id = u64::MAX;
        assert_eq!(
            a.allocate(PAGE_SIZE).unwrap_err(),
            DmaAllocError::IdSpaceExhausted
        );
        // Der Pool bleibt unveraendert: keine Seite belegt, keine Kennung neu.
        assert_eq!(a.free_pages(), 2);
        assert_eq!(a.next_id, u64::MAX);
    }
}
