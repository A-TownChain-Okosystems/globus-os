//! PCI/PCIe discovery and MMIO contracts.
//!
//! Raw config-space access and BAR mapping remain privileged HAL operations.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Adresse eines PCI-Geraets.
pub struct PciAddress {
    /// PCI-Segment.
    pub segment: u16,
    /// Busnummer.
    pub bus: u8,
    /// Geraetenummer.
    pub device: u8,
    /// Funktionsnummer.
    pub function: u8,
}
impl PciAddress {
    /// Baut eine Geraeteadresse.
    pub const fn new(segment: u16, bus: u8, device: u8, function: u8) -> Self {
        Self {
            segment,
            bus,
            device,
            function,
        }
    }
    /// True, wenn Bus, Geraet und Funktion im gueltigen Bereich liegen.
    pub const fn valid(&self) -> bool {
        self.device < 32 && self.function < 8
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Kennung eines PCI-Geraets.
pub struct PciId {
    /// Herstellerkennung.
    pub vendor: u16,
    /// Geraetekennung.
    pub device: u16,
    /// Klassenbyte.
    pub class: u8,
    /// Unterklasse.
    pub subclass: u8,
    /// Programmierschnittstelle der Klasse.
    pub prog_if: u8,
}
impl PciId {
    /// True, wenn das Geraet ein NVMe-Controller ist.
    pub const fn is_nvme(&self) -> bool {
        self.class == 0x01 && self.subclass == 0x08
    }
    /// True, wenn das Geraet ein Netzwerkgeraet ist.
    pub const fn is_network(&self) -> bool {
        self.class == 0x02
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Art einer Base Address Region.
pub enum BarKind {
    /// 32-Bit-Speicher.
    Memory32,
    /// 64-Bit-Speicher.
    Memory64,
    /// Port-Ein- und -Ausgabe.
    Io,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Eine Base Address Region.
pub struct PciBar {
    /// Index der BAR im Konfigurationsraum.
    pub index: u8,
    /// Art der Region.
    pub kind: BarKind,
    /// Basisadresse.
    pub base: u64,
    /// Groesse in Byte.
    pub size: u64,
    /// True, wenn die Region vorauslesbar ist.
    pub prefetchable: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Fehler beim PCI-Zugriff.
pub enum PciError {
    /// Die Adresse ist ungueltig.
    InvalidAddress,
    /// Der Konfigurationszugriff ist fehlgeschlagen.
    ConfigAccessFailed,
    /// Die Region ist ungueltig.
    InvalidBar,
    /// Die Basisadresse liegt nicht auf der Groesse der Region.
    MisalignedBar,
    /// Zwei Regionen derselben Funktion ueberlappen sich.
    BarConflict,
    /// Die Abbildung wurde abgelehnt.
    MappingDenied,
}
/// Zugriff auf den PCI-Konfigurationsraum.
pub trait PciConfigAccess {
    /// Liest ein 32-Bit-Register.
    fn read_u32(&self, address: PciAddress, offset: u16) -> Result<u32, PciError>;
    /// Schreibt ein 32-Bit-Register.
    fn write_u32(&self, address: PciAddress, offset: u16, value: u32) -> Result<(), PciError>;
}
/// Bildet Geraetespeicher in den Kerneladressraum ab.
pub trait MmioMapper {
    /// Ergebnis der Abbildung, etwa ein virtueller Zeiger oder eine Kennung.
    type Mapping;
    /// Bildet eine BAR ab und liefert das Ergebnis der Abbildung.
    fn map_device_bar(&self, bar: PciBar) -> Result<Self::Mapping, PciError>;
}

/// Baut eine Kennung aus Klassen- und Herstellerangaben.
pub fn decode_id(class: u8, subclass: u8, prog_if: u8, vendor: u16, device: u16) -> PciId {
    PciId {
        vendor,
        device,
        class,
        subclass,
        prog_if,
    }
}
/// Hoechster BAR-Index im Konfigurationsraum.
pub const MAX_BAR_INDEX: u8 = 5;
/// Kleinste zulaessige Groesse einer BAR in Byte.
pub const MIN_BAR_SIZE: u64 = 16;
/// Grenze des 32-Bit-Adressraums fuer Memory32- und Port-BARs.
pub const MEMORY32_LIMIT: u64 = 1 << 32;

/// Prueft Groesse, Ausrichtung, Art und Adressbereich einer BAR.
///
/// Geprueft wird die vollstaendige Ressourcenbeschreibung, nicht nur die
/// Groesse: die Basisadresse muss auf der Groesse liegen, sonst dekodiert das
/// Geraet einen anderen Bereich als der Verwalter reserviert. Eine 64-Bit-BAR
/// braucht den naechsten Slot, und Memory32- sowie Port-BARs muessen im
/// 32-Bit-Adressraum bleiben.
///
/// # Errors
/// [`PciError::InvalidBar`] bei unbrauchbarem Index, Groesse, Typ oder
/// Adressbereich, [`PciError::MisalignedBar`] bei falscher Ausrichtung.
pub fn validate_bar(bar: PciBar) -> Result<(), PciError> {
    if bar.index > MAX_BAR_INDEX || bar.size < MIN_BAR_SIZE || !bar.size.is_power_of_two() {
        return Err(PciError::InvalidBar);
    }
    if bar.kind == BarKind::Memory64 && bar.index == MAX_BAR_INDEX {
        return Err(PciError::InvalidBar);
    }
    if !bar.base.is_multiple_of(bar.size) {
        return Err(PciError::MisalignedBar);
    }
    let end = bar.base.checked_add(bar.size).ok_or(PciError::InvalidBar)?;
    if bar.kind != BarKind::Memory64 && end > MEMORY32_LIMIT {
        return Err(PciError::InvalidBar);
    }
    Ok(())
}

/// Prueft die BAR-Beschreibung einer ganzen PCI-Funktion.
///
/// Zusaetzlich zur Einzelpruefung: kein BAR-Index doppelt, keine zwei Regionen
/// ueberlappend, und der obere Slot einer 64-Bit-BAR nicht anderweitig belegt.
///
/// # Errors
/// [`PciError::InvalidBar`] bei doppeltem Index oder belegtem Paar-Slot,
/// [`PciError::BarConflict`] bei Ueberlappung, sonst wie [`validate_bar`].
pub fn validate_bar_layout(bars: &[PciBar]) -> Result<(), PciError> {
    for bar in bars {
        validate_bar(*bar)?;
    }
    for (position, bar) in bars.iter().enumerate() {
        if bar.kind == BarKind::Memory64 && bars.iter().any(|other| other.index == bar.index + 1) {
            return Err(PciError::InvalidBar);
        }
        for other in bars.iter().skip(position + 1) {
            if other.index == bar.index {
                return Err(PciError::InvalidBar);
            }
            if bar.base < other.base.saturating_add(other.size)
                && other.base < bar.base.saturating_add(bar.size)
            {
                return Err(PciError::BarConflict);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supports_64bit_bar_addresses() {
        let bar = PciBar {
            index: 0,
            kind: BarKind::Memory64,
            base: 0x1_0000_0000,
            size: 0x1000,
            prefetchable: false,
        };
        assert!(bar.base > u32::MAX as u64);
        assert!(validate_bar(bar).is_ok());
    }
    #[test]
    fn identifies_nvme() {
        assert!(decode_id(1, 8, 2, 0, 0).is_nvme());
    }

    fn memory(index: u8, base: u64, size: u64) -> PciBar {
        PciBar {
            index,
            kind: BarKind::Memory32,
            base,
            size,
            prefetchable: false,
        }
    }

    #[test]
    fn bar_base_must_be_aligned_to_its_size() {
        assert_eq!(
            validate_bar(memory(0, 0x1000, 0x2000)),
            Err(PciError::MisalignedBar)
        );
        assert_eq!(validate_bar(memory(0, 0x2000, 0x2000)), Ok(()));
    }

    #[test]
    fn memory32_and_io_bars_stay_in_the_32bit_space() {
        let beyond = PciBar {
            kind: BarKind::Memory32,
            base: 0x1_0000_0000,
            ..memory(0, 0, 0x1000)
        };
        assert_eq!(validate_bar(beyond), Err(PciError::InvalidBar));
        let port = PciBar {
            kind: BarKind::Io,
            ..beyond
        };
        assert_eq!(validate_bar(port), Err(PciError::InvalidBar));
    }

    #[test]
    fn bar_size_and_index_are_bounded() {
        assert_eq!(
            validate_bar(memory(MAX_BAR_INDEX + 1, 0x1000, 0x1000)),
            Err(PciError::InvalidBar)
        );
        assert_eq!(
            validate_bar(memory(0, 0x1000, MIN_BAR_SIZE / 2)),
            Err(PciError::InvalidBar)
        );
        // Eine 64-Bit-BAR im letzten Slot haette keinen Partner.
        let pairless = PciBar {
            kind: BarKind::Memory64,
            base: 0x1_0000_0000,
            ..memory(MAX_BAR_INDEX, 0, 0x1000)
        };
        assert_eq!(validate_bar(pairless), Err(PciError::InvalidBar));
    }

    #[test]
    fn layout_accepts_disjoint_bars() {
        let bars = [
            memory(0, 0x1000_0000, 0x1000),
            memory(1, 0x2000_0000, 0x2000),
        ];
        assert_eq!(validate_bar_layout(&bars), Ok(()));
    }

    #[test]
    fn layout_rejects_an_overlapping_bar() {
        let bars = [
            memory(0, 0x1000_0000, 0x2000),
            memory(1, 0x1000_1000, 0x1000),
        ];
        assert_eq!(validate_bar_layout(&bars), Err(PciError::BarConflict));
    }

    #[test]
    fn layout_rejects_a_64bit_bar_whose_upper_slot_is_used() {
        let bars = [
            PciBar {
                kind: BarKind::Memory64,
                base: 0x1_0000_0000,
                ..memory(0, 0, 0x1000)
            },
            memory(1, 0x2000_0000, 0x1000),
        ];
        assert_eq!(validate_bar_layout(&bars), Err(PciError::InvalidBar));
    }

    #[test]
    fn layout_rejects_duplicate_indices() {
        let bars = [
            memory(0, 0x1000_0000, 0x1000),
            memory(0, 0x2000_0000, 0x1000),
        ];
        assert_eq!(validate_bar_layout(&bars), Err(PciError::InvalidBar));
    }
}
