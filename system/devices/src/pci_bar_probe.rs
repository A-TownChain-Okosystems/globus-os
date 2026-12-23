//! Groessenermittlung einer BAR ueber den Konfigurationsvertrag.
//!
//! [`crate::pci_resource::PciResourceManager`] reserviert Adressfenster und
//! [`crate::nvme_driver::NvmeDriver`] bekommt eine fertige [`PciBar`] — beide
//! setzen voraus, dass Groesse und Basis einer Region bekannt sind. Bis hierher
//! hat sie niemand ermittelt: der Konfigurationsraum wurde nur gelesen
//! (Bus-Enumeration), und die Groesse einer BAR steht in keinem Register.
//!
//! Sie entsteht durch den Standardlauf: `0xFFFF_FFFF` in das BAR-Register
//! schreiben, zuruecklesen, welche Adressbits das Geraet als schreibbar
//! beantwortet, und aus der Maske die Groesse ableiten. Das ist der einzige
//! Weg, den die PCI-Spezifikation dafuer vorsieht.
//!
//! # Ehrliche Grenzen
//!
//! * Der Lauf ist **zerstoerend**. Er schreibt in den Konfigurationsraum und
//!   stellt den vorherigen Wert anschliessend wieder her. Der Aufrufer muss die
//!   Funktion deshalb allein besitzen: kein gebundener Treiber, kein laufender
//!   Zugriff auf die Region. Deshalb nimmt jede Funktion hier `&mut` auf den
//!   Zugriff, obwohl [`PciConfigAccess`] selbst mit `&self` auskommt.
//! * Laesst sich der vorgefundene Wert nicht zurueckschreiben, meldet der Lauf
//!   [`BarProbeError::RestoreFailed`] statt zu schweigen: dann ist die
//!   BAR-Beschreibung des Geraets beschaedigt und der Zustand nicht mehr der,
//!   den der Aufruf vorgefunden hat.
//! * Hier ist kein Hardwarezugriff. Gelesen und geschrieben wird ausschliesslich
//!   ueber [`PciConfigAccess`]; ein Port- oder ECAM-Backend bleibt Sache der
//!   Plattform und ist im Baum nicht vorhanden.
//! * Keine Capability-Erkennung, keine MSI/MSI-X-Konfiguration, keine
//!   Programmierung einer BAR. Ermittelt wird nur, was das Geraet anbietet.
//!   Einordnung und Abgrenzung: `docs/audits/GOS-PCI-002-2026-12-23.md`.

use alloc::vec::Vec;

use crate::pci::{
    BarKind, MAX_BAR_INDEX, PciAddress, PciBar, PciConfigAccess, PciError, validate_bar,
};

/// Offset des Header-Type-Bytes im DWORD bei 0x0C.
const HEADER_TYPE_REGISTER: u16 = 0x0C;
/// Erstes BAR-Register im Konfigurationskopf.
pub const BAR_BASE_OFFSET: u16 = 0x10;

/// PCI Command register (Status occupies the upper 16 bits).
const COMMAND_REGISTER: u16 = 0x04;
const COMMAND_IO_SPACE: u16 = 1 << 0;
const COMMAND_MEMORY_SPACE: u16 = 1 << 1;
const COMMAND_BUS_MASTER: u16 = 1 << 2;
const COMMAND_DECODE_AND_MASTER: u16 =
    COMMAND_IO_SPACE | COMMAND_MEMORY_SPACE | COMMAND_BUS_MASTER;

/// Wert, mit dem eine BAR beschrieben wird, um ihre Groesse zu erfahren.
const ALL_ONES: u32 = u32::MAX;

/// Adressbits einer Speicher-BAR; die unteren vier Bit tragen Typ und Vorauslesbarkeit.
const MEMORY_ADDRESS_BITS: u32 = !0xF;

/// Adressbits einer Port-BAR; Bit 0 markiert die Region als Port-Region.
const IO_ADDRESS_BITS: u32 = !0x3;

/// Fehler der Groessenermittlung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarProbeError {
    /// Der Konfigurationszugriff ist fehlgeschlagen.
    Access(PciError),
    /// Die Funktion hat in diesem Slot keine BAR.
    NotImplemented,
    /// Das Geraet beantwortet den Groessenlauf nicht mit einer Maske.
    SizeNotDeterminable,
    /// Der BAR-Typ ist reserviert (Bits 2:1 = 01 oder 11).
    ReservedBarType,
    /// Der PCI-Header-Typ ist nicht unterstuetzt.
    UnsupportedHeaderType(u8),
    /// Der Header besitzt an diesem Index keine BAR.
    BarIndexOutOfRange,
    /// Eine 64-Bit-BAR im letzten Slot haette keinen oberen Partner.
    MissingUpperHalf,
    /// Der vorgefundene Wert liess sich nicht zurueckschreiben.
    RestoreFailed,
    /// Die ermittelte Beschreibung ist unbrauchbar.
    Invalid(PciError),
}

/// Anzahl der BAR-Slots aus dem tatsaechlichen PCI-Header-Typ.
fn bar_slot_count<A: PciConfigAccess>(
    access: &A,
    address: PciAddress,
) -> Result<u8, BarProbeError> {
    let header = access
        .read_u32(address, HEADER_TYPE_REGISTER)
        .map_err(BarProbeError::Access)?;
    let header_type = ((header >> 16) as u8) & 0x7F;
    match header_type {
        0 => Ok(6), // Endpoint / normaler Header
        1 => Ok(2), // PCI-to-PCI Bridge
        2 => Ok(1), // CardBus Bridge
        other => Err(BarProbeError::UnsupportedHeaderType(other)),
    }
}

/// Offset des BAR-Registers `index`, begrenzt auf den Header.
fn register_offset(index: u8, slot_count: u8) -> Result<u16, BarProbeError> {
    if index >= slot_count || index > MAX_BAR_INDEX {
        return Err(BarProbeError::BarIndexOutOfRange);
    }
    Ok(BAR_BASE_OFFSET + u16::from(index) * 4)
}

/// Ermittelt die Maske eines BAR-Registers und stellt den alten Wert wieder her.
///
/// Die Wiederherstellung passiert auch dann, wenn Probe-Write oder Zuruecklesen scheitern;
/// ein gescheitertes Zurueckschreiben wird vorrangig gemeldet, weil es den
/// Geraetezustand veraendert hinterlaesst.
fn probe_register<A: PciConfigAccess>(
    access: &mut A,
    address: PciAddress,
    offset: u16,
    original: u32,
) -> Result<u32, BarProbeError> {
    // Selbst bei einem fehlgeschlagenen Probe-Write wird die urspruengliche
    // Konfiguration zurueckgeschrieben: ein Backend kann einen Fehler erst
    // melden, nachdem ein Teil des Zugriffs bereits wirksam wurde.
    let write_result = access.write_u32(address, offset, ALL_ONES);
    let mask = if write_result.is_ok() {
        Some(access.read_u32(address, offset))
    } else {
        None
    };
    let restored = access.write_u32(address, offset, original);
    restored.map_err(|_| BarProbeError::RestoreFailed)?;
    write_result.map_err(BarProbeError::Access)?;
    mask.expect("Maske wird nur nach erfolgreichem Probe-Write gelesen")
        .map_err(BarProbeError::Access)
}

/// Runs BAR sizing with I/O decode, memory decode, and bus mastering disabled.
///
/// The PCI Command register is read and restored as a 16-bit value. The upper
/// 16-bit Status register is write-one-to-clear, so writes deliberately pass
/// zero in those bits. The caller must exclusively own the function while
/// probing; this helper does not provide a cross-CPU/device-driver lock.
fn with_command_decode_disabled<A: PciConfigAccess, T>(
    access: &mut A,
    address: PciAddress,
    operation: impl FnOnce(&mut A) -> Result<T, BarProbeError>,
) -> Result<T, BarProbeError> {
    let command = access
        .read_u32(address, COMMAND_REGISTER)
        .map_err(BarProbeError::Access)? as u16;
    let disabled = command & !COMMAND_DECODE_AND_MASTER;

    if let Err(error) = access.write_u32(address, COMMAND_REGISTER, u32::from(disabled)) {
        access
            .write_u32(address, COMMAND_REGISTER, u32::from(command))
            .map_err(|_| BarProbeError::RestoreFailed)?;
        return Err(BarProbeError::Access(error));
    }

    let result = operation(access);
    access
        .write_u32(address, COMMAND_REGISTER, u32::from(command))
        .map_err(|_| BarProbeError::RestoreFailed)?;
    result
}

/// Measures a BAR while preventing the function from decoding the transient
/// all-ones address and from initiating bus-master DMA.
fn probe_bar_with_decode_disabled<A: PciConfigAccess>(
    access: &mut A,
    address: PciAddress,
    index: u8,
) -> Result<PciBar, BarProbeError> {
    if !address.valid() {
        return Err(BarProbeError::Access(PciError::InvalidAddress));
    }
    with_command_decode_disabled(access, address, |access| {
        probe_bar_with_decode_disabled(access, address, index)
    })
}

/// Ermittelt Groesse, Art und Basis einer BAR.
///
/// Der Lauf ist zerstoerend und stellt den vorgefundenen Wert anschliessend
/// wieder her; siehe die Moduldokumentation fuer die Besitzanforderung.
///
/// # Errors
/// [`BarProbeError::NotImplemented`], wenn der Slot leer ist,
/// [`BarProbeError::ReservedBarType`] bei reservierten Typbits,
/// [`BarProbeError::UnsupportedHeaderType`] bei unbekanntem Header,
/// [`BarProbeError::BarIndexOutOfRange`] bei einem Slot ausserhalb des Headers,
/// [`BarProbeError::MissingUpperHalf`] bei einer 64-Bit-BAR im letzten Slot,
/// [`BarProbeError::SizeNotDeterminable`], wenn das Geraet keine Maske liefert,
/// [`BarProbeError::RestoreFailed`], wenn der alte Wert nicht zurueckgeschrieben
/// werden kann, [`BarProbeError::Invalid`], wenn die ermittelte Beschreibung die
/// bestehende Validierung nicht besteht, und [`BarProbeError::Access`], wenn ein
/// Konfigurationszugriff scheitert.
pub fn probe_bar<A: PciConfigAccess>(
    access: &mut A,
    address: PciAddress,
    index: u8,
) -> Result<PciBar, BarProbeError> {
    if !address.valid() {
        return Err(BarProbeError::Access(PciError::InvalidAddress));
    }
    let slot_count = bar_slot_count(access, address)?;
    let offset = register_offset(index, slot_count)?;
    let original = access
        .read_u32(address, offset)
        .map_err(BarProbeError::Access)?;
    // 0 ist die unbenutzte Speicher-BAR, 0xFFFF_FFFF der leere Slot. Beides ist
    // keine Region, die sich vermessen liesse.
    if original == 0 || original == ALL_ONES {
        return Err(BarProbeError::NotImplemented);
    }
    let kind = if original & 0x1 != 0 {
        BarKind::Io
    } else {
        match (original >> 1) & 0x3 {
            0b00 => BarKind::Memory32,
            0b10 => BarKind::Memory64,
            _ => return Err(BarProbeError::ReservedBarType),
        }
    };

    let low_mask = probe_register(access, address, offset, original)?;
    let (upper_mask, base) = if kind == BarKind::Memory64 {
        // Eine 64-Bit-BAR belegt zwei Register. Im letzten Slot gaebe es keinen
        // oberen Partner, dann ist die Beschreibung nicht vollstaendig lesbar.
        if index >= MAX_BAR_INDEX {
            return Err(BarProbeError::MissingUpperHalf);
        }
        let upper_offset = offset + 4;
        let upper_original = access
            .read_u32(address, upper_offset)
            .map_err(BarProbeError::Access)?;
        let upper_mask = probe_register(access, address, upper_offset, upper_original)?;
        (
            upper_mask,
            (u64::from(upper_original) << 32) | u64::from(original & MEMORY_ADDRESS_BITS),
        )
    } else {
        let address_bits = if kind == BarKind::Io {
            IO_ADDRESS_BITS
        } else {
            MEMORY_ADDRESS_BITS
        };
        (0, u64::from(original & address_bits))
    };

    // Die unteren Attributbits werden auch waehrend des Groessenlaufs
    // zurueckgegeben. Sie sind keine Adressbits und muessen vor der
    // Zweierkomplement-Groessenberechnung entfernt werden.
    let address_mask = match kind {
        BarKind::Io => low_mask & IO_ADDRESS_BITS,
        BarKind::Memory32 | BarKind::Memory64 => low_mask & MEMORY_ADDRESS_BITS,
    };
    // Bits oberhalb der Breite einer 32-Bit- oder Port-BAR gehoeren nicht zu
    // ihrer Adresse und zaehlen deshalb als nicht schreibbar.
    let size_mask = match kind {
        BarKind::Memory64 => (u64::from(upper_mask) << 32) | u64::from(address_mask),
        BarKind::Memory32 | BarKind::Io => 0xFFFF_FFFF_0000_0000 | u64::from(address_mask),
    };
    // Ein Geraet, das den Groessenlauf ignoriert, liefert rohe Vollbits
    // einschliesslich der Attributpositionen. Vor dem Maskieren erkennen.
    if low_mask == ALL_ONES || size_mask == u64::MAX || (address_mask == 0 && upper_mask == 0) {
        return Err(BarProbeError::SizeNotDeterminable);
    }
    let size = (!size_mask).wrapping_add(1);

    let bar = PciBar {
        index,
        kind,
        base,
        size,
        prefetchable: kind != BarKind::Io && original & 0x8 != 0,
    };
    validate_bar(bar).map_err(BarProbeError::Invalid)?;
    Ok(bar)
}

/// Ermittelt alle BARs einer Funktion.
///
/// Leere Slots werden uebersprungen; die obere Haelfte einer 64-Bit-BAR wird
/// nicht als eigene BAR gemeldet. Bricht ein Slot mit einem anderen Fehler ab,
/// endet der Lauf dort — eine halb ermittelte Funktion ist keine Grundlage fuer
/// eine Reservierung.
///
/// # Errors
/// Wie [`probe_bar`], mit Ausnahme von [`BarProbeError::NotImplemented`].
pub fn probe_bars<A: PciConfigAccess>(
    access: &mut A,
    address: PciAddress,
) -> Result<Vec<PciBar>, BarProbeError> {
    if !address.valid() {
        return Err(BarProbeError::Access(PciError::InvalidAddress));
    }
    with_command_decode_disabled(access, address, |access| {
        let slot_count = bar_slot_count(access, address)?;
        let mut bars = Vec::new();
        let mut index = 0u8;
        while index < slot_count {
            match probe_bar_with_decode_disabled(access, address, index) {
                Ok(bar) => {
                    let slots = if bar.kind == BarKind::Memory64 { 2 } else { 1 };
                    bars.push(bar);
                    index += slots;
                }
                Err(BarProbeError::NotImplemented) => index += 1,
                Err(error) => return Err(error),
            }
        }
        Ok(bars)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use core::cell::{Cell, RefCell};

    const FUNCTION: PciAddress = PciAddress::new(0, 0, 3, 0);

    /// Eine BAR, wie ein Geraet sie beantwortet.
    #[derive(Debug, Clone, Copy)]
    struct FakeBar {
        index: u8,
        kind: BarKind,
        base: u64,
        size: u64,
        /// Der Groessenlauf hat das Register beschrieben.
        probing: bool,
        /// Das Geraet ignoriert Schreibzugriffe und antwortet auf den Lauf mit 0xFFFF_FFFF.
        deaf: bool,
        /// Antwort auf den Groessenlauf, abweichend von der Groesse.
        probe_response: Option<u64>,
        /// Registerinhalt im Ruhezustand, abweichend von Basis und Typ.
        raw_low: Option<u32>,
    }

    impl FakeBar {
        fn memory32(index: u8, base: u64, size: u64) -> Self {
            Self {
                index,
                kind: BarKind::Memory32,
                base,
                size,
                probing: false,
                deaf: false,
                probe_response: None,
                raw_low: None,
            }
        }

        fn memory64(index: u8, base: u64, size: u64) -> Self {
            Self {
                kind: BarKind::Memory64,
                ..Self::memory32(index, base, size)
            }
        }

        fn io(index: u8, base: u64, size: u64) -> Self {
            Self {
                kind: BarKind::Io,
                ..Self::memory32(index, base, size)
            }
        }

        fn mask(&self) -> u64 {
            self.probe_response.unwrap_or(!(self.size - 1))
        }

        /// Das untere Register, so wie das Geraet es gerade liest.
        fn low_word(&self) -> u32 {
            if self.probing {
                return if self.deaf {
                    ALL_ONES
                } else {
                    let attributes = match self.kind {
                        BarKind::Io => 0x1,
                        BarKind::Memory32 => 0x0,
                        BarKind::Memory64 => 0x4,
                    };
                    (self.mask() as u32
                        & match self.kind {
                            BarKind::Io => IO_ADDRESS_BITS,
                            BarKind::Memory32 | BarKind::Memory64 => MEMORY_ADDRESS_BITS,
                        })
                        | attributes
                };
            }
            if let Some(raw) = self.raw_low {
                return raw;
            }
            // Die Typbits traegt das Register selbst: Bit 0 Port, Bits 2:1 die
            // Breite. Ohne sie waere eine 64-Bit-BAR als 32-Bit zu lesen.
            match self.kind {
                BarKind::Io => (self.base as u32) | 0x1,
                BarKind::Memory32 => (self.base as u32) & MEMORY_ADDRESS_BITS,
                BarKind::Memory64 => ((self.base as u32) & MEMORY_ADDRESS_BITS) | 0b100,
            }
        }

        /// Das obere Register einer 64-Bit-BAR.
        fn high_word(&self) -> u32 {
            if self.probing {
                return if self.deaf {
                    ALL_ONES
                } else {
                    (self.mask() >> 32) as u32
                };
            }
            (self.base >> 32) as u32
        }
    }

    /// Ein Konfigurationsraum mit einer Funktion und wahlweise scheiternden Zugriffen.
    ///
    /// Der Vertrag schreibt mit `&self`, deshalb liegt der veraenderliche Teil
    /// hinter `RefCell` und `Cell` — genau wie ein echtes Backend es tun muss.
    struct FakeConfig {
        address: PciAddress,
        bars: RefCell<Vec<FakeBar>>,
        writes: Cell<usize>,
        fail_write_at: Cell<Option<u16>>,
        fail_restore_at: Cell<Option<u16>>,
        fail_mask_read: Cell<bool>,
        command: Cell<u16>,
        probe_saw_decode_enabled: Cell<bool>,
        header_type: Cell<u8>,
    }

    impl FakeConfig {
        fn new(bars: Vec<FakeBar>) -> Self {
            Self {
                address: FUNCTION,
                bars: RefCell::new(bars),
                writes: Cell::new(0),
                fail_write_at: Cell::new(None),
                fail_restore_at: Cell::new(None),
                fail_mask_read: Cell::new(false),
                command: Cell::new(COMMAND_DECODE_AND_MASTER),
                probe_saw_decode_enabled: Cell::new(false),
                header_type: Cell::new(0),
            }
        }

        /// Findet die BAR zu einem Register und ob es die obere Haelfte ist.
        fn slot(bars: &[FakeBar], offset: u16) -> Option<(usize, bool)> {
            let relative = offset.checked_sub(BAR_BASE_OFFSET)?;
            if relative % 4 != 0 {
                return None;
            }
            let index = (relative / 4) as u8;
            bars.iter()
                .position(|bar| {
                    bar.index == index
                        || (bar.kind == BarKind::Memory64 && bar.index.wrapping_add(1) == index)
                })
                .map(|position| (position, bars[position].index != index))
        }

        fn snapshot(&self) -> Vec<(u8, u64, bool)> {
            self.bars
                .borrow()
                .iter()
                .map(|bar| (bar.index, bar.base, bar.probing))
                .collect()
        }

        fn writes(&self) -> usize {
            self.writes.get()
        }
    }

    impl PciConfigAccess for FakeConfig {
        fn read_u32(&self, address: PciAddress, offset: u16) -> Result<u32, PciError> {
            if address != self.address {
                return Err(PciError::InvalidAddress);
            }
            if offset == COMMAND_REGISTER {
                return Ok(u32::from(self.command.get()));
            }
            if offset == HEADER_TYPE_REGISTER {
                return Ok(u32::from(self.header_type.get()) << 16);
            }
            let bars = self.bars.borrow();
            if self.fail_mask_read.get() && bars.iter().any(|bar| bar.probing) {
                return Err(PciError::ConfigAccessFailed);
            }
            match Self::slot(&bars, offset) {
                Some((position, upper)) => {
                    let bar = bars[position];
                    Ok(if upper {
                        bar.high_word()
                    } else {
                        bar.low_word()
                    })
                }
                // Leerer Slot.
                None => Ok(0),
            }
        }

        fn write_u32(&self, address: PciAddress, offset: u16, value: u32) -> Result<(), PciError> {
            if address != self.address {
                return Err(PciError::InvalidAddress);
            }
            if offset == COMMAND_REGISTER {
                self.command.set(value as u16);
                return Ok(());
            }
            self.writes.set(self.writes.get() + 1);
            if value == ALL_ONES && self.command.get() & COMMAND_DECODE_AND_MASTER != 0 {
                self.probe_saw_decode_enabled.set(true);
            }
            if self.fail_write_at.get() == Some(offset) && value == ALL_ONES {
                return Err(PciError::ConfigAccessFailed);
            }
            if self.fail_restore_at.get() == Some(offset) && value != ALL_ONES {
                return Err(PciError::ConfigAccessFailed);
            }
            let mut bars = self.bars.borrow_mut();
            let Some((position, upper)) = Self::slot(&bars, offset) else {
                return Ok(());
            };
            let bar = &mut bars[position];
            if value == ALL_ONES {
                bar.probing = true;
                return Ok(());
            }
            bar.probing = false;
            if upper {
                bar.base = (u64::from(value) << 32) | (bar.base & 0xFFFF_FFFF);
            } else {
                let keep = match bar.kind {
                    BarKind::Io => u64::from(value & IO_ADDRESS_BITS),
                    BarKind::Memory32 | BarKind::Memory64 => u64::from(value & MEMORY_ADDRESS_BITS),
                };
                bar.base = (bar.base & !0xFFFF_FFFF) | keep;
            }
            Ok(())
        }
    }

    #[test]
    fn pci_probe_001_32bit_bar_yields_size_and_base() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x4000)]);
        let bar = probe_bar(&mut config, FUNCTION, 0).expect("Groesse");
        assert_eq!(bar.index, 0);
        assert_eq!(bar.kind, BarKind::Memory32);
        assert_eq!(bar.base, 0xFE00_0000);
        assert_eq!(bar.size, 0x4000);
        assert!(!bar.prefetchable);
    }

    #[test]
    fn pci_probe_002_64bit_bar_combines_both_registers() {
        let mut config = FakeConfig::new(vec![FakeBar::memory64(0, 0x1_2345_6000, 0x2000)]);
        let bar = probe_bar(&mut config, FUNCTION, 0).expect("Groesse");
        assert_eq!(bar.kind, BarKind::Memory64);
        assert_eq!(bar.base, 0x1_2345_6000);
        assert_eq!(bar.size, 0x2000);
    }

    #[test]
    fn pci_probe_003_port_bar_is_recognised() {
        let mut config = FakeConfig::new(vec![FakeBar::io(2, 0xC000, 0x100)]);
        let bar = probe_bar(&mut config, FUNCTION, 2).expect("Groesse");
        assert_eq!(bar.kind, BarKind::Io);
        assert_eq!(bar.base, 0xC000);
        assert_eq!(bar.size, 0x100);
        // Eine Port-Region ist nie vorauslesbar.
        assert!(!bar.prefetchable);
    }

    #[test]
    fn pci_probe_004_empty_slot_is_not_a_region() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 1),
            Err(BarProbeError::NotImplemented)
        );
        assert_eq!(config.writes(), 0, "ein leerer Slot wird nicht beschrieben");

        // Eine nicht vorhandene Funktion liest 0xFFFF_FFFF; auch das ist keine
        // Region, die sich vermessen liesse.
        let mut absent = FakeConfig::new(vec![FakeBar {
            raw_low: Some(ALL_ONES),
            ..FakeBar::memory32(0, 0xFE00_0000, 0x1000)
        }]);
        assert_eq!(
            probe_bar(&mut absent, FUNCTION, 0),
            Err(BarProbeError::NotImplemented)
        );
        assert_eq!(absent.writes(), 0, "ein leerer Slot wird nicht beschrieben");
    }

    #[test]
    fn pci_probe_005_reserved_bar_type_is_rejected() {
        // Bits 2:1 = 01 ist in der Spezifikation reserviert.
        let mut config = FakeConfig::new(vec![FakeBar {
            raw_low: Some(0xFE00_0002),
            ..FakeBar::memory32(0, 0xFE00_0000, 0x1000)
        }]);
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::ReservedBarType)
        );
        assert_eq!(
            config.writes(),
            0,
            "ein reservierter Typ wird nicht beschrieben"
        );
    }

    #[test]
    fn pci_probe_006_a_device_that_ignores_the_run_has_no_size() {
        let mut deaf = FakeConfig::new(vec![FakeBar {
            deaf: true,
            ..FakeBar::memory32(0, 0xFE00_0000, 0x1000)
        }]);
        assert_eq!(
            probe_bar(&mut deaf, FUNCTION, 0),
            Err(BarProbeError::SizeNotDeterminable)
        );

        // Ein Geraet ohne schreibbare Adressbits antwortet mit Maske 0.
        let mut mute = FakeConfig::new(vec![FakeBar {
            probe_response: Some(0),
            ..FakeBar::memory32(0, 0xFE00_0000, 0x1000)
        }]);
        assert_eq!(
            probe_bar(&mut mute, FUNCTION, 0),
            Err(BarProbeError::SizeNotDeterminable)
        );
    }

    #[test]
    fn pci_probe_007_a_non_contiguous_mask_is_not_a_size() {
        // Maske 0xFFFF_D000 ergibt 0x3000 Byte — keine Zweierpotenz.
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x3000)]);
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::Invalid(PciError::InvalidBar))
        );
    }

    #[test]
    fn pci_probe_008_a_base_that_does_not_fit_the_size_is_rejected() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_1000, 0x2000)]);
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::Invalid(PciError::MisalignedBar))
        );
    }

    #[test]
    fn pci_probe_009_a_64bit_bar_in_the_last_slot_has_no_upper_half() {
        let mut config = FakeConfig::new(vec![FakeBar::memory64(
            MAX_BAR_INDEX,
            0x1_0000_0000,
            0x1000,
        )]);
        assert_eq!(
            probe_bar(&mut config, FUNCTION, MAX_BAR_INDEX),
            Err(BarProbeError::MissingUpperHalf)
        );
    }

    #[test]
    fn pci_probe_020_disables_decode_and_bus_master_for_the_entire_bar_scan() {
        let mut config = FakeConfig::new(vec![
            FakeBar::memory64(0, 0x1_2345_6000, 0x2000),
            FakeBar::memory32(2, 0xFE00_0000, 0x1000),
        ]);
        assert_eq!(config.command.get(), COMMAND_DECODE_AND_MASTER);
        probe_bars(&mut config, FUNCTION).expect("BAR-Groessen");
        assert_eq!(config.command.get(), COMMAND_DECODE_AND_MASTER);
        assert!(
            !config.probe_saw_decode_enabled.get(),
            "BAR-Probing darf nie bei aktivem Decode oder Bus Mastering laufen"
        );
    }

    #[test]
    fn pci_probe_010_the_original_value_is_restored() {
        let mut config = FakeConfig::new(vec![
            FakeBar::memory64(0, 0x1_2345_6000, 0x2000),
            FakeBar::memory32(2, 0xFE00_0000, 0x1000),
        ]);
        let before = config.snapshot();
        probe_bars(&mut config, FUNCTION).expect("Groesse");
        assert_eq!(
            config.snapshot(),
            before,
            "der Lauf hinterlaesst den vorgefundenen Wert"
        );
        assert!(
            config.bars.borrow().iter().all(|bar| !bar.probing),
            "kein Register bleibt im Groessenlauf stehen"
        );
    }

    #[test]
    fn pci_probe_011_a_failed_restore_is_reported() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        config.fail_restore_at.set(Some(BAR_BASE_OFFSET));
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::RestoreFailed)
        );
    }

    #[test]
    fn pci_probe_012_the_run_restores_before_it_reports_a_read_failure() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        config.fail_mask_read.set(true);
        let before = config.snapshot();
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::Access(PciError::ConfigAccessFailed))
        );
        assert_eq!(
            config.snapshot(),
            before,
            "auch im Fehlerfall wird der alte Wert zurueckgeschrieben"
        );
    }

    #[test]
    fn pci_probe_013_a_failing_write_is_reported_as_access() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        config.fail_write_at.set(Some(BAR_BASE_OFFSET));
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 0),
            Err(BarProbeError::Access(PciError::ConfigAccessFailed))
        );
    }

    #[test]
    fn pci_probe_014_all_bars_of_a_function_skip_the_upper_half() {
        let mut config = FakeConfig::new(vec![
            FakeBar::memory64(0, 0x1_0000_0000, 0x4000),
            FakeBar::memory32(2, 0xFE00_0000, 0x1000),
            FakeBar::io(4, 0xC000, 0x100),
        ]);
        let bars = probe_bars(&mut config, FUNCTION).expect("Groesse");
        let indices: Vec<u8> = bars.iter().map(|bar| bar.index).collect();
        assert_eq!(indices, vec![0, 2, 4]);
    }

    #[test]
    fn pci_probe_015_an_invalid_address_is_rejected_before_any_access() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        let bad = PciAddress::new(0, 0, 32, 0);
        assert_eq!(
            probe_bar(&mut config, bad, 0),
            Err(BarProbeError::Access(PciError::InvalidAddress))
        );
        assert_eq!(
            config.writes(),
            0,
            "kein Schreibzugriff auf eine ungueltige Adresse"
        );
    }

    #[test]
    fn pci_probe_016_header_type_limits_bar_slots_for_pci_bridge() {
        let mut config = FakeConfig::new(vec![
            FakeBar::memory32(0, 0xFE00_0000, 0x1000),
            FakeBar::memory32(2, 0xFE10_0000, 0x1000),
        ]);
        config.header_type.set(1);
        let bars = probe_bars(&mut config, FUNCTION).expect("Bridge-BARs");
        assert_eq!(
            bars.iter().map(|bar| bar.index).collect::<Vec<_>>(),
            vec![0]
        );
        assert_eq!(
            probe_bar(&mut config, FUNCTION, 2),
            Err(BarProbeError::BarIndexOutOfRange)
        );
    }

    #[test]
    fn pci_probe_017_cardbus_header_exposes_only_one_bar() {
        let mut config = FakeConfig::new(vec![
            FakeBar::memory32(0, 0xFE00_0000, 0x1000),
            FakeBar::memory32(1, 0xFE10_0000, 0x1000),
        ]);
        config.header_type.set(2);
        let bars = probe_bars(&mut config, FUNCTION).expect("CardBus-BAR");
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].index, 0);
    }

    #[test]
    fn pci_probe_018_rejects_unknown_header_type_without_probing() {
        let mut config = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x1000)]);
        config.header_type.set(3);
        assert_eq!(
            probe_bars(&mut config, FUNCTION),
            Err(BarProbeError::UnsupportedHeaderType(3))
        );
        assert_eq!(config.writes(), 0);
    }

    #[test]
    fn pci_probe_019_probe_mask_attribute_bits_do_not_change_bar_size() {
        let mut memory = FakeConfig::new(vec![FakeBar::memory32(0, 0xFE00_0000, 0x4000)]);
        let bar = probe_bar(&mut memory, FUNCTION, 0).expect("Memory-BAR");
        assert_eq!(bar.size, 0x4000);

        let mut io = FakeConfig::new(vec![FakeBar::io(0, 0xC000, 0x100)]);
        let bar = probe_bar(&mut io, FUNCTION, 0).expect("I/O-BAR");
        assert_eq!(bar.size, 0x100);
    }
}
