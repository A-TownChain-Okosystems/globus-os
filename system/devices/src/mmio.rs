//! Einheitlicher Vertrag fuer den Zugriff auf Geraeteregister.
//!
//! Ein Registerfenster ist eine abgebildete BAR: Basisadresse und Laenge.
//! Jeder Zugriff wird geprueft, bevor er das Backend erreicht — Breite,
//! Ausrichtung und Grenzen. Ein Zugriff ausserhalb des Fensters oder auf einer
//! falschen Wortgrenze ist ein Fehler; er wird nicht stillschweigend auf ein
//! gueltiges Nachbarregister umgebogen. Damit kann ein halb gueltiger 64-Bit-
//! Zugriff nicht mehr aus einem echten und einem ungemappten Register
//! zusammengesetzt werden.
//!
//! # Ehrliche Grenze
//!
//! [`MmioAccess`] ist der Vertrag, nicht die Abbildung. Das physische Mapping
//! einer Geraeteadresse in den Kerneladressraum implementiert diesen Vertrag
//! auf der Plattform; im Baum gibt es dafuer noch kein Backend. [`MappedBar`]
//! ist die geprueffte Huelle darum und heute gegen ein Speicher-Backend in
//! Tests belegbar.

/// Granularitaet, auf der ein Registerfenster liegen muss (4 KiB).
pub const MMIO_GRANULE: u64 = 4096;

/// Cache-Typ fuer eine physische Geraeteabbildung.
///
/// Dies ist eine Anforderung an das plattformspezifische Mapping-Backend,
/// keine direkte Seitentabellen-Flag-Kombination. Das Backend muss PAT/MTRR
/// beruecksichtigen und darf einen nicht unterstuetzten Typ nicht still
/// durch Write-Back ersetzen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioCachePolicy {
    /// Uncacheable: fuer Registerbereiche wie APIC und uebliche PCI-BARs.
    Uncacheable,
    /// Write-combining: nur fuer dafuer geeignete Speicherfenster, z. B. Framebuffer.
    WriteCombining,
}

/// Cache-Typfehler beim Validieren der x86-64-PAT/MTRR-Konfiguration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioCacheError {
    /// Ein PAT-Eintrag enthaelt einen reservierten Speichertyp.
    InvalidPatType {
        /// Nullbasierter Index des fehlerhaften PAT-Eintrags.
        index: u8,
        /// Im PAT-Eintrag codierter Speichertyp.
        memory_type: u8,
    },
    /// PAT-Eintrag 3 ist nicht UC und darf daher nicht als UC selektiert werden.
    PatEntryThreeNotUncacheable {
        /// Im dritten PAT-Eintrag codierter Speichertyp.
        memory_type: u8,
    },
    /// Ein MTRR-Eintrag enthaelt einen reservierten Speichertyp.
    InvalidMtrrType {
        /// Im MTRR-Eintrag codierter Speichertyp.
        memory_type: u8,
    },
    /// Das MTRR-Default-Type-Register enthaelt reservierte Bits oder einen ungueltigen Typ.
    InvalidMtrrDefaultType {
        /// Rohwert des IA32_MTRR_DEF_TYPE-Registers.
        value: u64,
    },
    /// Diese Cache-Policy wird vom aktuellen Backend noch nicht implementiert.
    UnsupportedPolicy,
}

/// PAT-Index, der in der x86-64-Standardbelegung UC repraesentiert.
pub const MMIO_UC_PAT_INDEX: u8 = 3;
/// PTE-Bits PWT=1 und PCD=1 selektieren PAT-Index 3 fuer 4-KiB-Seiten.
pub const MMIO_UC_PTE_BITS: u64 = (1 << 3) | (1 << 4);

/// Validiert alle acht PAT-Bytes und fordert den UC-Eintrag an Index 3.
/// PAT-Typen 0, 1, 4, 5, 6 und 7 sind architektonisch definiert.
pub fn validate_pat_msr(value: u64) -> Result<(), MmioCacheError> {
    for index in 0..8u8 {
        let memory_type = ((value >> (u32::from(index) * 8)) & 0xff) as u8;
        if !matches!(memory_type, 0 | 1 | 4 | 5 | 6 | 7) {
            return Err(MmioCacheError::InvalidPatType { index, memory_type });
        }
    }
    let entry_three = ((value >> 24) & 0xff) as u8;
    if entry_three != 0 {
        return Err(MmioCacheError::PatEntryThreeNotUncacheable {
            memory_type: entry_three,
        });
    }
    Ok(())
}

/// Prueft, ob ein Speichertyp in einem MTRR-Register gueltig ist.
/// MTRR unterstuetzt UC, WC, WT, WP und WB (0, 1, 4, 5, 6).
pub const fn is_valid_mtrr_type(memory_type: u8) -> bool {
    matches!(memory_type, 0 | 1 | 4 | 5 | 6)
}

/// Validiert den Typ und die reservierten Bits von IA32_MTRR_DEF_TYPE.
pub fn validate_mtrr_default_type(value: u64) -> Result<(), MmioCacheError> {
    const VALID_BITS: u64 = 0x0cff;
    let memory_type = (value & 0xff) as u8;
    if value & !VALID_BITS != 0 || !is_valid_mtrr_type(memory_type) {
        return Err(MmioCacheError::InvalidMtrrDefaultType { value });
    }
    Ok(())
}

/// Validiert alle acht Speichertyp-Bytes eines Fixed-MTRR-Registers.
pub fn validate_mtrr_type_register(value: u64) -> Result<(), MmioCacheError> {
    for index in 0..8u8 {
        let memory_type = ((value >> (u32::from(index) * 8)) & 0xff) as u8;
        if !is_valid_mtrr_type(memory_type) {
            return Err(MmioCacheError::InvalidMtrrType { memory_type });
        }
    }
    Ok(())
}

/// Liefert den PAT-Selektor fuer die aktuell implementierte UC-Policy.
/// WC bleibt absichtlich gesperrt, bis dessen MTRR-Bereichskompatibilitaet
/// separat nachgewiesen wird.
pub fn pat_selector_for_policy(
    pat_msr: u64,
    policy: MmioCachePolicy,
) -> Result<u8, MmioCacheError> {
    validate_pat_msr(pat_msr)?;
    match policy {
        MmioCachePolicy::Uncacheable => Ok(MMIO_UC_PAT_INDEX),
        MmioCachePolicy::WriteCombining => Err(MmioCacheError::UnsupportedPolicy),
    }
}

/// Seitengenaue Geometrie fuer eine BAR oder ein anderes physisches MMIO-Fenster.
///
/// Die physische BAR-Basis bleibt unveraendert; page_base und mapped_size
/// beschreiben ausschliesslich den fuer Seitentabellen erforderlichen Bereich.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmioMappingGeometry {
    physical_base: u64,
    size: u64,
    page_base: u64,
    page_offset: u64,
    mapped_size: u64,
}

impl MmioMappingGeometry {
    /// Berechnet die seitenausgerichtete Abbildung fuer [physical_base, base + size).
    ///
    /// # Errors
    /// Leere Fenster oder ein Ueberlauf beim Berechnen des Endes bzw. der
    /// aufgerundeten Seitengrenze werden abgewiesen.
    pub fn new(physical_base: u64, size: u64) -> Result<Self, MmioError> {
        if size == 0 {
            return Err(MmioError::EmptyWindow);
        }
        let end = physical_base
            .checked_add(size)
            .ok_or(MmioError::InvalidGeometry)?;
        let page_base = physical_base & !(MMIO_GRANULE - 1);
        let page_end = end
            .checked_add(MMIO_GRANULE - 1)
            .ok_or(MmioError::InvalidGeometry)?
            & !(MMIO_GRANULE - 1);
        let mapped_size = page_end
            .checked_sub(page_base)
            .ok_or(MmioError::InvalidGeometry)?;
        if mapped_size == 0 {
            return Err(MmioError::InvalidGeometry);
        }
        Ok(Self {
            physical_base,
            size,
            page_base,
            page_offset: physical_base - page_base,
            mapped_size,
        })
    }
    /// Urspruengliche physische BAR-Basis.
    pub const fn physical_base(self) -> u64 {
        self.physical_base
    }
    /// Urspruengliche Fensterlaenge in Byte.
    pub const fn size(self) -> u64 {
        self.size
    }
    /// Auf 4 KiB abgerundete physische Mapping-Basis.
    pub const fn page_base(self) -> u64 {
        self.page_base
    }
    /// Offset der BAR-Basis innerhalb der ersten gemappten Seite.
    pub const fn page_offset(self) -> u64 {
        self.page_offset
    }
    /// Auf 4 KiB aufgerundete Mapping-Laenge.
    pub const fn mapped_size(self) -> u64 {
        self.mapped_size
    }
}
/// Breite eines Registerzugriffs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioWidth {
    /// 32 Bit.
    Word,
    /// 64 Bit.
    DoubleWord,
}

impl MmioWidth {
    /// Breite des Zugriffs in Byte.
    pub const fn bytes(self) -> u64 {
        match self {
            Self::Word => 4,
            Self::DoubleWord => 8,
        }
    }
}

/// Fehler eines Registerzugriffs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioError {
    /// Das Fenster hat die Laenge null.
    EmptyWindow,
    /// Basis oder Laenge liegt nicht auf der Fenstergranularitaet.
    InvalidGeometry,
    /// Der Zugriff liegt ganz oder teilweise ausserhalb des Fensters.
    OutOfBounds,
    /// Der Zugriff ist nicht auf seine Breite ausgerichtet.
    MisalignedAccess,
}

/// Beschreibung eines abgebildeten Registerfensters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmioWindow {
    base: u64,
    size: u64,
}

impl MmioWindow {
    /// Legt ein Fenster ueber `[base, base + size)` an.
    ///
    /// # Errors
    /// [`MmioError::EmptyWindow`] bei Laenge null,
    /// [`MmioError::InvalidGeometry`] bei unausgerichteter oder ueberlaufender
    /// Geometrie.
    pub fn new(base: u64, size: u64) -> Result<Self, MmioError> {
        if size == 0 {
            return Err(MmioError::EmptyWindow);
        }
        if !base.is_multiple_of(MMIO_GRANULE) || !size.is_multiple_of(MMIO_GRANULE) {
            return Err(MmioError::InvalidGeometry);
        }
        if base.checked_add(size).is_none() {
            return Err(MmioError::InvalidGeometry);
        }
        Ok(Self { base, size })
    }

    /// Physische Basisadresse des Fensters.
    pub const fn base(&self) -> u64 {
        self.base
    }

    /// Laenge des Fensters in Byte.
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// Erste Adresse hinter dem Fenster.
    pub fn end(&self) -> u64 {
        self.base + self.size
    }

    /// Prueft einen Zugriff und liefert die absolute Zieladresse.
    ///
    /// # Errors
    /// [`MmioError::MisalignedAccess`], wenn `offset` nicht auf der Breite
    /// liegt, [`MmioError::OutOfBounds`], wenn der Zugriff das Fenster ganz
    /// oder teilweise verlaesst.
    pub fn address(&self, offset: u64, width: MmioWidth) -> Result<u64, MmioError> {
        let bytes = width.bytes();
        if !offset.is_multiple_of(bytes) {
            return Err(MmioError::MisalignedAccess);
        }
        let end = offset.checked_add(bytes).ok_or(MmioError::OutOfBounds)?;
        if end > self.size {
            return Err(MmioError::OutOfBounds);
        }
        Ok(self.base + offset)
    }
}

/// Plattform-Backend fuer Registerzugriffe auf absolute Adressen.
///
/// Die Grenzpruefung liegt bei [`MappedBar`]; ein Backend darf davon ausgehen,
/// dass die Adresse innerhalb eines gueltigen Fensters liegt.
pub trait MmioAccess {
    /// Liest ein 32-Bit-Register.
    fn read32(&self, address: u64) -> u32;
    /// Schreibt ein 32-Bit-Register.
    fn write32(&mut self, address: u64, value: u32);
    /// Liest ein 64-Bit-Register.
    fn read64(&self, address: u64) -> u64;
    /// Schreibt ein 64-Bit-Register.
    fn write64(&mut self, address: u64, value: u64);
    /// Stellt die Reihenfolge der Registerzugriffe gegenueber dem Geraet sicher.
    fn fence(&mut self) {}
}

/// Abgebildetes Registerfenster mit geprueftem Zugriff.
#[derive(Debug)]
pub struct MappedBar<A: MmioAccess> {
    window: MmioWindow,
    access: A,
}

impl<A: MmioAccess> MappedBar<A> {
    /// Bildet ein Fenster ueber einem Backend ab.
    pub const fn map(access: A, window: MmioWindow) -> Self {
        Self { window, access }
    }

    /// Das abgebildete Fenster.
    pub const fn window(&self) -> MmioWindow {
        self.window
    }

    /// Liest ein 32-Bit-Register am Fensteroffset.
    ///
    /// # Errors
    /// [`MmioError::MisalignedAccess`] oder [`MmioError::OutOfBounds`].
    pub fn read32(&self, offset: u64) -> Result<u32, MmioError> {
        let address = self.window.address(offset, MmioWidth::Word)?;
        Ok(self.access.read32(address))
    }

    /// Schreibt ein 32-Bit-Register am Fensteroffset.
    ///
    /// # Errors
    /// [`MmioError::MisalignedAccess`] oder [`MmioError::OutOfBounds`]; ein
    /// abgelehnter Zugriff schreibt nichts.
    pub fn write32(&mut self, offset: u64, value: u32) -> Result<(), MmioError> {
        let address = self.window.address(offset, MmioWidth::Word)?;
        self.access.write32(address, value);
        Ok(())
    }

    /// Liest ein 64-Bit-Register am Fensteroffset.
    ///
    /// # Errors
    /// [`MmioError::MisalignedAccess`] oder [`MmioError::OutOfBounds`].
    pub fn read64(&self, offset: u64) -> Result<u64, MmioError> {
        let address = self.window.address(offset, MmioWidth::DoubleWord)?;
        Ok(self.access.read64(address))
    }

    /// Schreibt ein 64-Bit-Register am Fensteroffset.
    ///
    /// # Errors
    /// [`MmioError::MisalignedAccess`] oder [`MmioError::OutOfBounds`]; ein
    /// abgelehnter Zugriff schreibt keine der beiden Haelften.
    pub fn write64(&mut self, offset: u64, value: u64) -> Result<(), MmioError> {
        let address = self.window.address(offset, MmioWidth::DoubleWord)?;
        self.access.write64(address, value);
        Ok(())
    }

    /// Stellt die Reihenfolge der Registerzugriffe gegenueber dem Geraet sicher.
    ///
    /// Nach einem Schreibzugriff auf ein Steuerregister muss die Wirkung vor
    /// dem naechsten Lesezugriff sichtbar sein; genau dafuer ist dieser Punkt
    /// im Vertrag.
    pub fn fence(&mut self) {
        self.access.fence();
    }

    /// Gibt die Abbildung frei und liefert das Backend zurueck.
    pub fn unmap(self) -> A {
        self.access
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    const BASE: u64 = 0xfe00_0000;

    /// Speicher-Backend, das absolute Adressen auf ein Wortfeld abbildet.
    #[derive(Debug)]
    struct Ram {
        base: u64,
        words: Vec<u32>,
        fences: usize,
    }

    impl Ram {
        fn new(words: usize) -> Self {
            Self {
                base: BASE,
                words: vec![0u32; words],
                fences: 0,
            }
        }

        fn index(&self, address: u64) -> usize {
            usize::try_from((address - self.base) / 4).expect("Index")
        }
    }

    impl MmioAccess for Ram {
        fn read32(&self, address: u64) -> u32 {
            self.words[self.index(address)]
        }

        fn write32(&mut self, address: u64, value: u32) {
            let index = self.index(address);
            self.words[index] = value;
        }

        fn read64(&self, address: u64) -> u64 {
            let low = u64::from(self.read32(address));
            let high = u64::from(self.read32(address + 4));
            (high << 32) | low
        }

        fn write64(&mut self, address: u64, value: u64) {
            self.write32(address, value as u32);
            self.write32(address + 4, (value >> 32) as u32);
        }

        fn fence(&mut self) {
            self.fences += 1;
        }
    }

    fn window() -> MmioWindow {
        MmioWindow::new(BASE, 4096).expect("Fenster")
    }

    fn mapped() -> MappedBar<Ram> {
        MappedBar::map(Ram::new(1024), window())
    }

    #[test]
    fn pat_default_layout_selects_uc_at_index_three() {
        let default_pat = 0x0007_0406_0007_0406;
        assert_eq!(
            pat_selector_for_policy(default_pat, MmioCachePolicy::Uncacheable),
            Ok(MMIO_UC_PAT_INDEX)
        );
        assert_eq!(MMIO_UC_PTE_BITS, (1 << 3) | (1 << 4));
    }

    #[test]
    fn pat_layout_rejects_reserved_types_and_non_uc_index_three() {
        let reserved = 0x0007_0406_0007_0206;
        assert!(matches!(
            validate_pat_msr(reserved),
            Err(MmioCacheError::InvalidPatType { .. })
        ));
        let no_uc_at_three = 0x0007_0406_0007_0406 ^ (6 << 24);
        assert!(matches!(
            validate_pat_msr(no_uc_at_three),
            Err(MmioCacheError::PatEntryThreeNotUncacheable { .. })
        ));
    }

    #[test]
    fn write_combining_is_fail_closed_until_its_mtrr_contract_exists() {
        assert_eq!(
            pat_selector_for_policy(0x0007_0406_0007_0406, MmioCachePolicy::WriteCombining),
            Err(MmioCacheError::UnsupportedPolicy)
        );
    }

    #[test]
    fn mtrr_default_and_fixed_types_are_validated() {
        assert_eq!(validate_mtrr_default_type(6 | (1 << 11)), Ok(()));
        assert_eq!(validate_mtrr_type_register(0x0605_0401_0006_0000), Ok(()));
        assert!(matches!(
            validate_mtrr_default_type(2),
            Err(MmioCacheError::InvalidMtrrDefaultType { .. })
        ));
        assert_eq!(
            validate_mtrr_type_register(0x0200_0000_0000_0000),
            Err(MmioCacheError::InvalidMtrrType { memory_type: 2 })
        );
    }

    #[test]
    fn mmio_mapping_geometry_preserves_unaligned_bar_offset() {
        let geometry = MmioMappingGeometry::new(0xFEE0_0123, 0x800).unwrap();
        assert_eq!(geometry.physical_base(), 0xFEE0_0123);
        assert_eq!(geometry.size(), 0x800);
        assert_eq!(geometry.page_base(), 0xFEE0_0000);
        assert_eq!(geometry.page_offset(), 0x123);
        assert_eq!(geometry.mapped_size(), 0x1000);
    }

    #[test]
    fn mmio_mapping_geometry_spans_multiple_pages() {
        let geometry = MmioMappingGeometry::new(0x1000, 0x3001).unwrap();
        assert_eq!(geometry.page_base(), 0x1000);
        assert_eq!(geometry.page_offset(), 0);
        assert_eq!(geometry.mapped_size(), 0x4000);
    }

    #[test]
    fn mmio_mapping_geometry_rejects_empty_and_overflow() {
        assert_eq!(
            MmioMappingGeometry::new(0x1000, 0),
            Err(MmioError::EmptyWindow)
        );
        assert_eq!(
            MmioMappingGeometry::new(u64::MAX - 0x7ff, 0x1000),
            Err(MmioError::InvalidGeometry)
        );
    }
    #[test]
    fn mmio_001_valid_mapping_roundtrips_registers() {
        let mut bar = mapped();
        assert_eq!(bar.window().base(), BASE);
        assert_eq!(bar.window().end(), BASE + 4096);
        bar.write32(0x14, 0x0000_0001).expect("Schreiben");
        assert_eq!(bar.read32(0x14), Ok(1));
        bar.write64(0x28, 0x1122_3344_5566_7788).expect("Schreiben");
        assert_eq!(bar.read64(0x28), Ok(0x1122_3344_5566_7788));
        // Die 64-Bit-Register liegen als zwei 32-Bit-Woerter im Fenster.
        assert_eq!(bar.read32(0x28), Ok(0x5566_7788));
        assert_eq!(bar.read32(0x2c), Ok(0x1122_3344));
    }

    #[test]
    fn mmio_002_access_outside_window_is_rejected() {
        let mut bar = mapped();
        assert_eq!(bar.read32(4096), Err(MmioError::OutOfBounds));
        assert_eq!(bar.write32(4096, 1), Err(MmioError::OutOfBounds));
        // Ausgerichtet, aber der Zugriff laeuft ueber das Ende des Wertebereichs.
        assert_eq!(bar.read32(u64::MAX - 3), Err(MmioError::OutOfBounds));
        // Ein 64-Bit-Zugriff, der nur mit der ersten Haelfte im Fenster liegt,
        // wird nicht zusammengesetzt: er ist nicht auf seine Breite ausgerichtet.
        assert_eq!(bar.read64(4092), Err(MmioError::MisalignedAccess));
        assert_eq!(bar.write64(4092, 1), Err(MmioError::MisalignedAccess));
        // Ganz hinter dem Fenster.
        assert_eq!(bar.read64(4096), Err(MmioError::OutOfBounds));
        assert_eq!(bar.write64(4096, 1), Err(MmioError::OutOfBounds));
        // Die gueltige Haelfte bleibt unberuehrt.
        assert_eq!(bar.read32(4092), Ok(0));
    }

    #[test]
    fn mmio_003_unaligned_access_is_rejected() {
        let mut bar = mapped();
        assert_eq!(bar.read32(0x2), Err(MmioError::MisalignedAccess));
        assert_eq!(bar.write32(0x2, 1), Err(MmioError::MisalignedAccess));
        assert_eq!(bar.read64(0x4), Err(MmioError::MisalignedAccess));
        assert_eq!(bar.write64(0x24, 1), Err(MmioError::MisalignedAccess));
        assert_eq!(bar.read32(0x0), Ok(0));
    }

    #[test]
    fn mmio_004_mapping_release_returns_the_backend() {
        let mut bar = mapped();
        bar.fence();
        let backend = bar.unmap();
        assert_eq!(backend.fences, 1);
        assert_eq!(backend.words.len(), 1024);
    }

    #[test]
    fn window_geometry_is_validated() {
        assert_eq!(MmioWindow::new(BASE, 0), Err(MmioError::EmptyWindow));
        assert_eq!(
            MmioWindow::new(BASE + 8, 4096),
            Err(MmioError::InvalidGeometry)
        );
        assert_eq!(MmioWindow::new(BASE, 4094), Err(MmioError::InvalidGeometry));
        assert_eq!(
            MmioWindow::new(u64::MAX - 4095, 8192),
            Err(MmioError::InvalidGeometry)
        );
        assert!(MmioWindow::new(0, 4096).is_ok());
    }

    /// Adressbereiche als Eigenschaft: jeder gueltige Zugriff bleibt im
    /// Fenster, jeder Zugriff ueber das Ende hinaus wird abgewiesen.
    #[test]
    fn every_offset_is_either_inside_or_rejected() {
        let bar = mapped();
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        for _ in 0..512 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let offset = seed % 8192;
            let inside = offset + 4 <= bar.window().size();
            let aligned = offset.is_multiple_of(4);
            match bar.read32(offset) {
                Ok(_) => assert!(inside && aligned, "Offset {offset:#x}"),
                Err(error) => {
                    assert!(!(inside && aligned), "Offset {offset:#x}: {error:?}");
                }
            }
        }
    }
}
