//! Ressourcenverwaltung der PCI-BARs.
//!
//! Der Konfigurationsraum beschreibt, welche Adressfenster eine Funktion
//! braucht; er sagt nicht, ob zwei Funktionen sich dieselben Fenster streiten.
//! Dieser Verwalter fuehrt die vergebenen Regionen und lehnt jede Reservierung
//! ab, die
//!
//! * keine gueltige BAR ist ([`crate::pci::validate_bar`]),
//! * ausserhalb des Geraeteadressraums liegt,
//! * eine bestehende Region ueberlappt, oder
//! * denselben BAR-Slot doppelt belegt.
//!
//! Eine 64-Bit-BAR belegt zwei Slots: ihren eigenen und den naechsten. Ein
//! spaeteres 32-Bit-BAR an dieser Stelle wird deshalb abgewiesen, auch wenn
//! seine Adresse frei waere — die Dekodierung des Geraets liest beide Register
//! zusammen.

use alloc::vec::Vec;

use crate::acpi_resources::{ResourceKind, ResourceRange};
use crate::pci::{BarKind, PciAddress, PciBar, validate_bar};

/// Kennung einer Reservierung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReservationId(pub u64);

/// Eine reservierte BAR-Region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reservation {
    /// Kennung, unter der die Region freigegeben wird.
    pub id: ReservationId,
    /// Funktion, der die Region gehoert.
    pub owner: PciAddress,
    /// Index der BAR im Konfigurationsraum.
    pub index: u8,
    /// Art der Region.
    pub kind: BarKind,
    /// Erste Adresse der Region.
    pub start: u64,
    /// Laenge in Byte.
    pub length: u64,
    /// Belegte BAR-Slots: zwei fuer eine 64-Bit-BAR, sonst einer.
    pub slots: u8,
}

impl Reservation {
    /// Erste Adresse hinter der Region.
    pub fn end(&self) -> u64 {
        self.start.saturating_add(self.length)
    }

    /// True, wenn die Region `[start, start + length)` schneidet.
    pub fn overlaps(&self, start: u64, length: u64) -> bool {
        start < self.end() && self.start < start.saturating_add(length)
    }
}

/// Fehler der Ressourcenverwaltung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PciResourceError {
    /// Die Beschreibung ist keine gueltige BAR.
    InvalidBar,
    /// Die Region liegt nicht im Geraeteadressraum.
    OutsideWindow,
    /// Die Region ueberlappt eine bestehende Reservierung.
    Conflict,
    /// Slot oder Region sind bereits reserviert.
    Duplicate,
    /// Die Kennung gehoert zu keiner Reservierung.
    UnknownReservation,
    /// Der Kennungsraum ist erschoepft; es wird nichts mehr reserviert.
    IdSpaceExhausted,
    /// Kein geeignetes ACPI-Producer-Memory-Fenster vorhanden.
    NoApertures,
    /// Ein Aperture ist leer oder arithmetisch ungueltig.
    InvalidAperture,
    /// Zwei bereitgestellte Apertures ueberlappen.
    OverlappingAperture,
}

/// Ein einzelnes, inklusives PCI-Adressfenster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PciAperture {
    /// Erste vom Host-Bridge-Fenster bereitgestellte Adresse.
    pub start: u64,
    /// Letzte vom Host-Bridge-Fenster bereitgestellte Adresse (inklusiv).
    pub end_inclusive: u64,
    /// Originale ACPI Type-Specific Flags, falls aus _CRS abgeleitet.
    pub type_specific_flags: Option<u8>,
    /// Originale ACPI Extended Type-Specific Attributes, falls vorhanden.
    pub type_specific_attributes: Option<u64>,
}

/// Verwaltet BAR-Regionen innerhalb validierter PCI-Host-Bridge-Fenster.
#[derive(Debug, Clone)]
pub struct PciResourceManager {
    apertures: Vec<PciAperture>,
    reservations: Vec<Reservation>,
    next_id: u64,
}

impl PciResourceManager {
    /// Legt einen Verwalter ueber `[start, end)` an.
    ///
    /// # Errors
    /// [`PciResourceError::OutsideWindow`], wenn der Bereich leer ist.
    pub fn new(start: u64, end: u64) -> Result<Self, PciResourceError> {
        if start >= end {
            return Err(PciResourceError::OutsideWindow);
        }
        Self::from_apertures(&[(start, end - 1)])
    }

    /// Konstruiert aus mehreren disjunkten inklusiven Fenstern.
    /// Überlappende Fenster werden abgewiesen, nicht stillschweigend vereinigt.
    pub fn from_apertures(windows: &[(u64, u64)]) -> Result<Self, PciResourceError> {
        if windows.is_empty() {
            return Err(PciResourceError::NoApertures);
        }
        let apertures = windows
            .iter()
            .map(|(start, end_inclusive)| PciAperture {
                start: *start,
                end_inclusive: *end_inclusive,
                type_specific_flags: None,
                type_specific_attributes: None,
            })
            .collect();
        Self::from_aperture_records(apertures)
    }

    fn from_aperture_records(mut apertures: Vec<PciAperture>) -> Result<Self, PciResourceError> {
        if apertures.is_empty() {
            return Err(PciResourceError::NoApertures);
        }
        if apertures.iter().any(|a| a.start > a.end_inclusive) {
            return Err(PciResourceError::InvalidAperture);
        }
        apertures.sort_by_key(|a| a.start);
        if apertures
            .windows(2)
            .any(|pair| pair[1].start <= pair[0].end_inclusive)
        {
            return Err(PciResourceError::OverlappingAperture);
        }
        Ok(Self {
            apertures,
            reservations: Vec::new(),
            next_id: 0,
        })
    }

    /// Konstruiert aus dem _CRS-Ressourcentemplate einer PCI-Host-Bridge.
    /// Explizite Extended-Descriptor-Consumer werden ausgeschlossen. Bei
    /// Word/DWord/QWord-Deskriptoren ist das Producer-Bit laut ACPI 6.6
    /// ignoriert; diese Address-Space-Deskriptoren gelten im Root-Bridge-_CRS
    /// als Aperture. Legacy Memory24/Memory32-Deskriptoren bleiben ausgeschlossen.
    pub fn from_acpi_resources(ranges: &[ResourceRange]) -> Result<Self, PciResourceError> {
        let mut apertures = Vec::new();
        for range in ranges.iter().filter(|range| {
            if range.kind != ResourceKind::Memory {
                return false;
            }
            match range.producer {
                Some(producer) => producer,
                None => {
                    // Legacy Word/DWord/QWord descriptors have no producer bit.
                    // Their Memory-to-I/O translation flag must be clear and
                    // reserved type-specific bits must remain zero.
                    range.general_flags.is_some()
                        && range
                            .type_specific_flags
                            .is_some_and(|flags| flags & 0xE0 == 0)
                }
            }
        }) {
            let start = range
                .translated_start()
                .map_err(|_| PciResourceError::InvalidAperture)?;
            let end = range
                .translated_end()
                .map_err(|_| PciResourceError::InvalidAperture)?;
            apertures.push(PciAperture {
                start,
                end_inclusive: end,
                type_specific_flags: range.type_specific_flags,
                type_specific_attributes: range.type_specific_attributes,
            });
        }
        Self::from_aperture_records(apertures)
    }

    /// Die einzelnen validierten Fenster, aufsteigend nach Startadresse.
    pub fn apertures(&self) -> &[PciAperture] {
        &self.apertures
    }

    /// Kompatibilitätsansicht als umschließendes halboffenes Fenster.
    /// Diese Bounding-Box ist diagnostisch; Reservierungen prüfen weiterhin
    /// jedes einzelne Aperture und dürfen keine Lücke überspannen.
    pub fn window(&self) -> (u64, u64) {
        let first = self
            .apertures
            .first()
            .expect("manager always has an aperture");
        let last = self
            .apertures
            .last()
            .expect("manager always has an aperture");
        (first.start, last.end_inclusive.saturating_add(1))
    }

    /// Alle Reservierungen, aufsteigend nach Startadresse.
    pub fn reservations(&self) -> &[Reservation] {
        &self.reservations
    }

    /// Die Reservierung, die diese Adresse enthaelt.
    pub fn find(&self, address: u64) -> Option<&Reservation> {
        self.reservations
            .iter()
            .find(|r| address >= r.start && address < r.end())
    }

    /// Reserviert die Region einer BAR.
    ///
    /// # Errors
    /// [`PciResourceError::InvalidBar`], wenn die Beschreibung unbrauchbar ist,
    /// [`PciResourceError::OutsideWindow`], wenn sie den Adressraum verlaesst,
    /// [`PciResourceError::Duplicate`] bei doppelter Belegung,
    /// [`PciResourceError::Conflict`] bei Ueberlappung.
    pub fn reserve(
        &mut self,
        owner: PciAddress,
        bar: PciBar,
    ) -> Result<ReservationId, PciResourceError> {
        if !owner.valid() {
            return Err(PciResourceError::InvalidBar);
        }
        validate_bar(bar).map_err(|_| PciResourceError::InvalidBar)?;
        let end = bar
            .base
            .checked_add(bar.size)
            .ok_or(PciResourceError::InvalidBar)?;
        let last = end - 1;
        if !self
            .apertures
            .iter()
            .any(|aperture| bar.base >= aperture.start && last <= aperture.end_inclusive)
        {
            return Err(PciResourceError::OutsideWindow);
        }
        let slots = if bar.kind == BarKind::Memory64 { 2 } else { 1 };
        for existing in &self.reservations {
            if existing.owner == owner
                && slots_overlap(existing.index, existing.slots, bar.index, slots)
            {
                return Err(PciResourceError::Duplicate);
            }
            if existing.start == bar.base && existing.length == bar.size {
                return Err(PciResourceError::Duplicate);
            }
            if existing.overlaps(bar.base, bar.size) {
                return Err(PciResourceError::Conflict);
            }
        }
        // Ein Ueberlauf des Zaehlers wuerde Kennungen wiederverwenden; ist der
        // Kennungsraum erschoepft, wird nichts reserviert.
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or(PciResourceError::IdSpaceExhausted)?;
        let id = ReservationId(self.next_id);
        self.next_id = next_id;
        self.reservations.push(Reservation {
            id,
            owner,
            index: bar.index,
            kind: bar.kind,
            start: bar.base,
            length: bar.size,
            slots,
        });
        self.reservations.sort_by_key(|r| r.start);
        Ok(id)
    }

    /// Gibt eine Reservierung frei und liefert sie zurueck.
    ///
    /// # Errors
    /// [`PciResourceError::UnknownReservation`], wenn die Kennung unbekannt
    /// oder bereits freigegeben ist.
    pub fn release(&mut self, id: ReservationId) -> Result<Reservation, PciResourceError> {
        let position = self
            .reservations
            .iter()
            .position(|r| r.id == id)
            .ok_or(PciResourceError::UnknownReservation)?;
        Ok(self.reservations.remove(position))
    }
}

/// True, wenn sich zwei BAR-Slot-Bereiche schneiden.
fn slots_overlap(a_index: u8, a_slots: u8, b_index: u8, b_slots: u8) -> bool {
    let a_start = u16::from(a_index);
    let a_end = a_start + u16::from(a_slots);
    let b_start = u16::from(b_index);
    let b_end = b_start + u16::from(b_slots);
    a_start < b_end && b_start < a_end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pci::MAX_BAR_INDEX;

    const WINDOW_START: u64 = 0x8000_0000;
    const WINDOW_END: u64 = 0x1_0000_0000;

    fn manager() -> PciResourceManager {
        PciResourceManager::new(WINDOW_START, WINDOW_END).expect("Adressraum")
    }

    fn owner(device: u8, function: u8) -> PciAddress {
        PciAddress::new(0, 0, device, function)
    }

    fn bar(index: u8, kind: BarKind, base: u64, size: u64) -> PciBar {
        PciBar {
            index,
            kind,
            base,
            size,
            prefetchable: false,
        }
    }

    #[test]
    fn pci_res_001_32bit_bar_is_reserved() {
        let mut m = manager();
        let id = m
            .reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1000))
            .expect("Reservierung");
        let reservation = m.reservations()[0];
        assert_eq!(reservation.id, id);
        assert_eq!(reservation.slots, 1);
        assert_eq!(reservation.length, 0x1000);
        assert_eq!(reservation.end(), WINDOW_START + 0x1000);
        // Die Adresse gehoert zur Region, die erste Adresse dahinter nicht.
        assert_eq!(m.find(WINDOW_START + 0x800).map(|r| r.id), Some(id));
        assert!(m.find(WINDOW_START + 0x1000).is_none());
    }

    #[test]
    fn pci_res_002_64bit_bar_occupies_two_slots() {
        let mut m = manager();
        let id = m
            .reserve(owner(1, 0), bar(2, BarKind::Memory64, WINDOW_START, 0x4000))
            .expect("Reservierung");
        assert_eq!(m.reservations()[0].slots, 2);
        assert_eq!(m.find(WINDOW_START + 0x3fff).map(|r| r.id), Some(id));

        // Der obere Slot des Paares ist belegt, auch wenn seine Adresse frei waere.
        assert_eq!(
            m.reserve(
                owner(1, 0),
                bar(3, BarKind::Memory32, WINDOW_START + 0x1000_0000, 0x1000)
            ),
            Err(PciResourceError::Duplicate)
        );

        // Ein weiteres 64-Bit-BAR braucht zwei freie Slots; Slot 4 und 5 sind frei.
        let second = m
            .reserve(
                owner(1, 0),
                bar(4, BarKind::Memory64, WINDOW_START + 0x2000_0000, 0x1000),
            )
            .expect("zweites Paar");
        assert_eq!(m.reservations().len(), 2);
        assert!(m.release(second).is_ok());
    }

    #[test]
    fn pci_res_003_misaligned_bar_is_rejected() {
        let mut m = manager();
        // Basis liegt nicht auf der Groesse.
        assert_eq!(
            m.reserve(
                owner(1, 0),
                bar(0, BarKind::Memory32, WINDOW_START + 0x1000, 0x2000)
            ),
            Err(PciResourceError::InvalidBar)
        );
        // Groesse ist keine Zweierpotenz.
        assert_eq!(
            m.reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1800)),
            Err(PciResourceError::InvalidBar)
        );
        assert!(m.reservations().is_empty());
    }

    #[test]
    fn pci_res_004_address_overflow_is_rejected() {
        let mut m = PciResourceManager::new(0, u64::MAX).expect("Adressraum");
        assert_eq!(
            m.reserve(
                owner(1, 0),
                bar(0, BarKind::Memory64, u64::MAX - 0x1fff, 0x2000)
            ),
            Err(PciResourceError::InvalidBar)
        );
        assert!(m.reservations().is_empty());
    }

    #[test]
    fn pci_res_005_overlapping_bars_are_rejected() {
        let mut m = manager();
        m.reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x2000))
            .expect("erste Region");
        assert_eq!(
            m.reserve(
                owner(2, 0),
                bar(0, BarKind::Memory32, WINDOW_START + 0x1000, 0x1000)
            ),
            Err(PciResourceError::Conflict)
        );
        // Direkt anschliessend ist kein Konflikt.
        assert!(
            m.reserve(
                owner(2, 0),
                bar(0, BarKind::Memory32, WINDOW_START + 0x2000, 0x1000)
            )
            .is_ok()
        );
    }

    #[test]
    fn pci_res_006_duplicate_reservations_are_rejected() {
        let mut m = manager();
        m.reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1000))
            .expect("Reservierung");

        // Derselbe Slot desselben Geraets, andere Adresse.
        assert_eq!(
            m.reserve(
                owner(1, 0),
                bar(0, BarKind::Memory32, WINDOW_START + 0x1000, 0x1000)
            ),
            Err(PciResourceError::Duplicate)
        );
        // Dieselbe Region fuer eine andere Funktion.
        assert_eq!(
            m.reserve(owner(3, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1000)),
            Err(PciResourceError::Duplicate)
        );
        // Dieselbe Funktion mit anderer Funktionsnummer ist eine andere Funktion.
        assert!(
            m.reserve(
                owner(1, 1),
                bar(0, BarKind::Memory32, WINDOW_START + 0x1000, 0x1000)
            )
            .is_ok()
        );
    }

    #[test]
    fn reservations_outside_the_window_are_rejected() {
        let mut m = manager();
        assert_eq!(
            m.reserve(owner(1, 0), bar(0, BarKind::Memory32, 0x4000_0000, 0x1000)),
            Err(PciResourceError::OutsideWindow)
        );
        assert_eq!(
            m.reserve(
                owner(1, 0),
                bar(0, BarKind::Memory64, WINDOW_END - 0x800, 0x1000)
            ),
            Err(PciResourceError::InvalidBar)
        );
        // Vollstaendig hinter dem Fenster.
        assert_eq!(
            m.reserve(owner(1, 0), bar(0, BarKind::Memory64, WINDOW_END, 0x1000)),
            Err(PciResourceError::OutsideWindow)
        );
    }

    #[test]
    fn release_frees_the_region_and_rejects_unknown_ids() {
        let mut m = manager();
        let id = m
            .reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x2000))
            .expect("Reservierung");
        assert_eq!(m.release(id).map(|r| r.id), Ok(id));
        assert!(m.reservations().is_empty());
        assert!(m.find(WINDOW_START).is_none());
        // Zweite Freigabe derselben Kennung.
        assert_eq!(m.release(id), Err(PciResourceError::UnknownReservation));
        // Nach der Freigabe ist die Region wieder vergebbar.
        assert!(
            m.reserve(owner(2, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x2000))
                .is_ok()
        );
    }

    /// Adressbereiche als Eigenschaft: ueber viele Reservierungen hinweg
    /// ueberlappt keine Region eine andere und keine verlaesst das Fenster.
    #[test]
    fn reservations_never_overlap_and_stay_inside_the_window() {
        let mut m = manager();
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut ids = Vec::new();
        for step in 0..64u64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let page = (seed >> 33) % 1024;
            let base = WINDOW_START + page * 0x1000;
            let device = (step % 30) as u8;
            if let Ok(id) = m.reserve(owner(device, 0), bar(0, BarKind::Memory32, base, 0x1000)) {
                ids.push(id);
            }
        }
        assert!(!ids.is_empty());
        for (i, a) in m.reservations().iter().enumerate() {
            assert!(a.start >= WINDOW_START && a.end() <= WINDOW_END);
            for b in m.reservations().iter().skip(i + 1) {
                assert!(!a.overlaps(b.start, b.length), "{a:?} / {b:?}");
            }
        }
        let count = ids.len();
        assert_eq!(m.reservations().len(), count);
        for id in ids {
            assert!(m.release(id).is_ok());
        }
        assert!(m.reservations().is_empty());
    }

    #[test]
    fn bar_slots_are_bounded_by_the_config_space() {
        assert_eq!(
            manager().reserve(
                owner(1, 0),
                bar(MAX_BAR_INDEX + 1, BarKind::Memory32, WINDOW_START, 0x1000)
            ),
            Err(PciResourceError::InvalidBar)
        );
        assert_eq!(
            manager().reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1000)),
            Ok(ReservationId(0))
        );
    }

    #[test]
    fn disjoint_apertures_accept_bars_only_inside_one_complete_window() {
        let mut m =
            PciResourceManager::from_apertures(&[(0x8000, 0x8fff), (0x9000, 0x9fff)]).unwrap();

        assert!(
            m.reserve(owner(1, 0), bar(0, BarKind::Memory32, 0x9000, 0x1000))
                .is_ok()
        );
        assert_eq!(
            m.reserve(owner(2, 0), bar(0, BarKind::Memory32, 0x8000, 0x2000)),
            Err(PciResourceError::OutsideWindow)
        );
        assert_eq!(
            m.reserve(owner(3, 0), bar(0, BarKind::Memory32, 0xa000, 0x1000)),
            Err(PciResourceError::OutsideWindow)
        );
    }

    #[test]
    fn overlapping_or_empty_aperture_sets_are_rejected() {
        assert_eq!(
            PciResourceManager::from_apertures(&[]).err(),
            Some(PciResourceError::NoApertures)
        );
        assert_eq!(
            PciResourceManager::from_apertures(&[(0x8000, 0x8fff), (0x8f00, 0x9fff)]).err(),
            Some(PciResourceError::OverlappingAperture)
        );
        assert_eq!(
            PciResourceManager::from_apertures(&[(0x9000, 0x8fff)]).err(),
            Some(PciResourceError::InvalidAperture)
        );
    }

    #[test]
    fn acpi_constructor_uses_explicit_producers_and_legacy_address_windows() {
        let range = |kind, producer, start| ResourceRange {
            kind,
            minimum: start,
            maximum: start + 0xfff,
            translation_offset: 0,
            length: 0x1000,
            general_flags: Some(0),
            type_specific_flags: Some(0),
            producer,
            type_specific_attributes: None,
        };
        let ranges = [
            range(ResourceKind::Memory, Some(true), 0x8000),
            range(ResourceKind::Memory, Some(false), 0xa000),
            range(ResourceKind::Memory, None, 0xc000),
            range(ResourceKind::Io, Some(true), 0xe000),
        ];
        let m = PciResourceManager::from_acpi_resources(&ranges).unwrap();
        assert_eq!(
            m.apertures(),
            &[
                PciAperture {
                    start: 0x8000,
                    end_inclusive: 0x8fff,
                    type_specific_flags: Some(0),
                    type_specific_attributes: None,
                },
                PciAperture {
                    start: 0xc000,
                    end_inclusive: 0xcfff,
                    type_specific_flags: Some(0),
                    type_specific_attributes: None,
                },
            ]
        );
    }



    #[test]
    fn extended_acpi_attributes_survive_aperture_construction() {
        let range = ResourceRange {
            kind: ResourceKind::Memory,
            minimum: 0x8000,
            maximum: 0x8fff,
            translation_offset: 0,
            length: 0x1000,
            general_flags: Some(0),
            type_specific_flags: Some(0),
            producer: Some(true),
            type_specific_attributes: Some(0x3),
        };
        let manager = PciResourceManager::from_acpi_resources(&[range]).unwrap();
        assert_eq!(manager.apertures()[0].type_specific_flags, Some(0));
        assert_eq!(manager.apertures()[0].type_specific_attributes, Some(0x3));
    }

    #[test]
    fn legacy_memory_to_io_translation_is_not_a_pci_mmio_aperture() {
        let translated = ResourceRange {
            kind: ResourceKind::Memory,
            minimum: 0x8000,
            maximum: 0x8fff,
            translation_offset: 0,
            length: 0x1000,
            general_flags: Some(0),
            type_specific_flags: Some(0x20),
            producer: None,
            type_specific_attributes: None,
        };
        assert_eq!(
            PciResourceManager::from_acpi_resources(&[translated]).err(),
            Some(PciResourceError::NoApertures)
        );
    }

    #[test]
    fn acpi_constructor_rejects_missing_explicit_producer_apertures() {
        let consumer = ResourceRange {
            kind: ResourceKind::Memory,
            minimum: 0x8000,
            maximum: 0x8fff,
            translation_offset: 0,
            length: 0x1000,
            general_flags: Some(1),
            type_specific_flags: Some(0),
            producer: Some(false),
            type_specific_attributes: None,
        };
        assert_eq!(
            PciResourceManager::from_acpi_resources(&[consumer]).err(),
            Some(PciResourceError::NoApertures)
        );
    }

    #[test]
    fn exhausted_reservation_id_space_is_rejected() {
        let mut m = manager();
        m.next_id = u64::MAX;
        assert_eq!(
            m.reserve(owner(1, 0), bar(0, BarKind::Memory32, WINDOW_START, 0x1000)),
            Err(PciResourceError::IdSpaceExhausted)
        );
        assert!(m.reservations().is_empty());
        assert_eq!(m.next_id, u64::MAX);
    }
}
