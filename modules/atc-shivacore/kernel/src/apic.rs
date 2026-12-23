// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
// ─────────────────────────────────────────────────────────────────────────
// LAPIC register access: EOI/ISR on LAPIC; external masking belongs to IOAPIC GSI.
// Kernel Layer | Chain-ID 658467
//
// The LAPIC owns local in-service state and EOI acknowledgement. It has no
// per-vector mask bitmap: external source masking is performed by the IOAPIC
// redirection entry selected through the kernel's GSI routing table.
//
// Register semantics remain testable through `ApicRegisters`; the live EOI
// pointer is published only while a permanent MMIO registry lease is held.
// ─────────────────────────────────────────────────────────────────────────

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Standardbasis des Local APIC (Physical Address, ueblich per ACPI/MADT).
pub const LAPIC_DEFAULT_BASE: u64 = 0xFEE0_0000;

/// Local APIC ID Register.
pub const REG_ID: u32 = 0x020;
/// Task Priority Register.
pub const REG_TASK_PRIORITY: u32 = 0x080;
/// End of Interrupt.
pub const REG_EOI: u32 = 0x0B0;

/// true = Interrupts werden ueber den IOAPIC zugestellt, die Bestaetigung
/// laeuft dann ueber den Local APIC (EOI-Register 0x0B0) und nicht ueber die PIC.
static DELIVERY_VIA_APIC: AtomicBool = AtomicBool::new(false);
/// Basis des gemappten LAPIC-Fensters fuer die Bestaetigung im IRQ-Pfad.
static EOI_BASE: AtomicU64 = AtomicU64::new(0);
/// Registry identity whose permanent active-use lease protects the EOI mapping.
static EOI_MAPPING_HANDLE_ID: AtomicU64 = AtomicU64::new(0);

/// Stellt den Bestaetigungsweg auf den Local APIC um. Muss erfolgen, bevor der
/// IOAPIC-Eintrag freigegeben wird, sonst bleibt der erste Interrupt haengen.
/// # Safety
/// `mapped_base..mapped_base+0x1000` must be the live identity-mapped LAPIC
/// window described by `mapping_handle`. The caller must already hold a
/// permanent active-use registry lease and must retain it until every CPU has
/// stopped entering the EOI path. The window must be writable and UC.
pub unsafe fn switch_acknowledge_to_apic(
    mapped_base: u64,
    mapping_handle: globus_devices::mmio_registry::MmioMappingHandle,
) {
    assert!(
        mapping_handle.id() != 0,
        "LAPIC EOI requires a live registry handle"
    );
    assert!(mapped_base != 0 && mapped_base.checked_add(0x1000).is_some());
    assert_eq!(
        mapped_base & 0xFFF,
        0,
        "LAPIC mapping base must be page aligned"
    );
    assert_eq!(mapped_base % core::mem::align_of::<u32>() as u64, 0);
    // The caller acquired and retains the permanent registry lease before
    // publishing this pointer; the boot path intentionally never releases it.
    EOI_BASE.store(mapped_base, Ordering::Release);
    EOI_MAPPING_HANDLE_ID.store(mapping_handle.id(), Ordering::Release);
    DELIVERY_VIA_APIC.store(true, Ordering::Release);
}

/// Gemappte LAPIC-Basis (0 = nicht gemappt).
pub fn apic_base() -> u64 {
    EOI_BASE.load(Ordering::Acquire)
}

/// Meldet, ob der Local-APIC-Weg aktiv ist.
pub fn acknowledges_via_apic() -> bool {
    DELIVERY_VIA_APIC.load(Ordering::Acquire)
}

/// Quittiert den laufenden Interrupt am Local APIC. Ohne umgestellten Weg und
/// ohne gemappte Basis passiert nichts.
pub fn acknowledge_interrupt() {
    if !acknowledges_via_apic() {
        return;
    }
    let handle_id = EOI_MAPPING_HANDLE_ID.load(Ordering::Acquire);
    let base = EOI_BASE.load(Ordering::Acquire);
    if handle_id == 0 || base == 0 {
        return;
    }
    // SAFETY: base stammt aus dem validierten, registry-leased LAPIC-Fenster (map_mmio_range) und
    // deckt das EOI-Register bei Offset 0x0B0 ab.
    unsafe {
        core::ptr::write_volatile((base + EOI_BASE_OFFSET) as *mut u32, 0);
    }
}

/// The Local APIC has no per-vector mask bitmap. External interrupt
/// masking belongs to the IOAPIC redirection entry (GSI), not to LAPIC
/// registers. Keep these compatibility entry points fail-closed until the
/// IRQ bridge is wired to the IOAPIC registry; never write guessed offsets.
pub fn mask_interrupt_vector(_vector: u8) -> bool {
    false
}

/// No LAPIC register is modified; see mask_interrupt_vector.
pub fn unmask_interrupt_vector(_vector: u8) -> bool {
    false
}

/// LAPIC vector-mask operations are unsupported; no hardware mask writes occur.
pub fn mask_unmask_counts() -> (u64, u64) {
    (0, 0)
}

const EOI_BASE_OFFSET: u64 = 0x0B0;
/// Spurious Interrupt Vector Register.
pub const REG_SPURIOUS: u32 = 0x0F0;
/// Erstes In-Service-Register (8 Stueck, Schrittweite 0x10).
pub const REG_IN_SERVICE: u32 = 0x100;
const REGISTER_STRIDE: u32 = 0x10;
const SPURIOUS_ENABLE: u32 = 1 << 8;

/// Vektor des Spurious Interrupts.
pub const SPURIOUS_VECTOR: u32 = 0xFF;
/// Erster Vektor, der als Geraete-IRQ verwendet werden darf.
pub const FIRST_USABLE_VECTOR: u32 = 32;
/// Letzter Vektor, der als Geraete-IRQ verwendet werden darf.
pub const LAST_USABLE_VECTOR: u32 = 255;

/// Fehler der Vektorverwaltung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApicError {
    /// Vektor liegt im Bereich der Prozessor-Exceptions (0..32) oder ueber 255.
    ReservedVector,
    /// The Local APIC cannot mask individual vectors; use the IOAPIC GSI entry.
    UnsupportedMasking,
}

/// Zugriff auf die LAPIC-Register. Ein Test kann das durch ein Array ersetzen,
/// der Kernel durch ein gemapptes MMIO-Fenster.
pub trait ApicRegisters {
    /// Liest ein Register des Registersatzes.
    fn read(&self, offset: u32) -> u32;
    /// Schreibt ein Register des Registersatzes.
    fn write(&mut self, offset: u32, value: u32);
}

/// Registersatz auf einem gemappten MMIO-Fenster. Alle Zugriffe sind volatil,
/// weil die Hardware die Werte hinter dem Ruecken des Compilers aendert.
pub struct MappedRegisters {
    base: *mut u32,
}

impl MappedRegisters {
    /// # Safety
    /// `base` muss auf ein gemapptes, 4 KiB ausgerichtetes LAPIC-Fenster zeigen,
    /// das mindestens bis Offset 0x3F0 reicht.
    pub unsafe fn new(base: *mut u32) -> Self {
        Self { base }
    }

    fn slot(&self, offset: u32) -> *mut u32 {
        // Register liegen auf 16-Byte-Grenzen; das Fenster wird als u32 gelesen.
        unsafe { self.base.add((offset / 4) as usize) }
    }
}

impl ApicRegisters for MappedRegisters {
    fn read(&self, offset: u32) -> u32 {
        unsafe { core::ptr::read_volatile(self.slot(offset)) }
    }

    fn write(&mut self, offset: u32, value: u32) {
        unsafe { core::ptr::write_volatile(self.slot(offset), value) }
    }
}

/// Local APIC mit Masken-, Quittungs- und In-Service-Abfrage.
pub struct LocalApic<M: ApicRegisters> {
    regs: M,
}

impl<M: ApicRegisters> LocalApic<M> {
    /// Local APIC ueber dem gegebenen Registersatz.
    pub fn new(regs: M) -> Self {
        Self { regs }
    }

    /// Der zugrunde liegende Registersatz.
    pub fn registers(&self) -> &M {
        &self.regs
    }

    /// Nur fuer Tests: direkter Zugriff auf den Registersatz, um Hardware-
    /// Zustaende (ISR, EOI) vorzubelegen.
    #[cfg(test)]
    pub fn registers_mut_for_test(&mut self) -> &mut M {
        &mut self.regs
    }

    /// Schaltet den APIC ein und setzt den Spurious-Vektor.
    pub fn enable(&mut self) -> u32 {
        let current = self.regs.read(REG_SPURIOUS);
        let value = (current & !0xFF) | SPURIOUS_VECTOR | SPURIOUS_ENABLE;
        self.regs.write(REG_SPURIOUS, value);
        value
    }

    /// Meldet, ob der APIC scharf ist (Enable-Bit im Spurious-Register).
    pub fn is_enabled(&self) -> bool {
        self.regs.read(REG_SPURIOUS) & SPURIOUS_ENABLE != 0
    }

    /// Kennung dieses Prozessors aus dem ID-Register.
    pub fn id(&self) -> u8 {
        (self.regs.read(REG_ID) >> 24) as u8
    }

    /// Setzt die Aufgabenprioritaet im Task-Priority-Register.
    pub fn set_task_priority(&mut self, priority: u8) {
        self.regs
            .write(REG_TASK_PRIORITY, u32::from(priority) << 24);
    }

    /// Rejects vector masking: the LAPIC has no per-vector mask register.
    /// External interrupt sources must be masked through their IOAPIC GSI.
    pub fn mask(&mut self, vector: u32) -> Result<(), ApicError> {
        Self::validate_vector(vector)?;
        Err(ApicError::UnsupportedMasking)
    }

    /// Rejects vector unmasking for the same architectural reason.
    pub fn unmask(&mut self, vector: u32) -> Result<(), ApicError> {
        Self::validate_vector(vector)?;
        Err(ApicError::UnsupportedMasking)
    }

    /// There is no LAPIC per-vector mask state to query.
    pub fn is_masked(&self, vector: u32) -> Result<bool, ApicError> {
        Self::validate_vector(vector)?;
        Err(ApicError::UnsupportedMasking)
    }

    /// Quittiert den laufenden Interrupt ueber das LAPIC-EOI-Register.
    pub fn eoi(&mut self) {
        self.regs.write(REG_EOI, 0);
    }

    /// Steht der Vektor gerade in Bearbeitung? ISR registers are eight
    /// 32-bit words starting at 0x100, one register per 32 vectors.
    pub fn in_service(&self, vector: u32) -> Result<bool, ApicError> {
        Self::validate_vector(vector)?;
        let word = vector / 32;
        let bit = vector % 32;
        let offset = REG_IN_SERVICE + word * REGISTER_STRIDE;
        Ok(self.regs.read(offset) & (1 << bit) != 0)
    }

    fn validate_vector(vector: u32) -> Result<(), ApicError> {
        if !(FIRST_USABLE_VECTOR..=LAST_USABLE_VECTOR).contains(&vector) {
            return Err(ApicError::ReservedVector);
        }
        Ok(())
    }
}

#[cfg(test)]
mod sc006_lapic_masking {
    use super::*;

    /// Registersatz als flaches Array; deckt alle Offsets bis 0x400 ab.
    struct FakeApic {
        words: [u32; 256],
    }

    impl FakeApic {
        fn new() -> Self {
            Self { words: [0; 256] }
        }
    }

    impl ApicRegisters for FakeApic {
        fn read(&self, offset: u32) -> u32 {
            self.words[(offset / 4) as usize]
        }

        fn write(&mut self, offset: u32, value: u32) {
            self.words[(offset / 4) as usize] = value;
        }
    }

    fn apic() -> LocalApic<FakeApic> {
        LocalApic::new(FakeApic::new())
    }

    #[test]
    fn lapic_vector_masking_is_rejected_without_touching_registers() {
        let mut apic = apic();
        for offset in [0x350, 0x360, 0x370, 0x380, 0x390, 0x3E0] {
            apic.registers_mut_for_test().write(offset, 0xA5A5_5A5A);
        }
        assert_eq!(apic.mask(64), Err(ApicError::UnsupportedMasking));
        assert_eq!(apic.unmask(64), Err(ApicError::UnsupportedMasking));
        assert_eq!(apic.is_masked(64), Err(ApicError::UnsupportedMasking));
        for offset in [0x350, 0x360, 0x370, 0x380, 0x390, 0x3E0] {
            assert_eq!(apic.registers().read(offset), 0xA5A5_5A5A);
        }
        assert!(!mask_interrupt_vector(64));
        assert!(!unmask_interrupt_vector(64));
    }

    #[test]
    fn enable_sets_spurious_vector_and_enable_bit() {
        let mut apic = apic();
        assert!(!apic.is_enabled());
        let spurious = apic.enable();
        assert!(apic.is_enabled());
        assert_eq!(spurious & 0xFF, SPURIOUS_VECTOR);
        assert_eq!(spurious & SPURIOUS_ENABLE, SPURIOUS_ENABLE);
    }

    #[test]
    fn reserved_vectors_are_refused() {
        let mut apic = apic();
        for vector in [0, 1, 31, 256] {
            assert_eq!(apic.mask(vector), Err(ApicError::ReservedVector));
            assert_eq!(apic.unmask(vector), Err(ApicError::ReservedVector));
            assert_eq!(apic.is_masked(vector), Err(ApicError::ReservedVector));
        }
        // Nichts geschrieben: alle Enable-Register bleiben null.
        assert_eq!(apic.registers().read(REG_IN_SERVICE), 0);
    }

    #[test]
    fn eoi_writes_the_eoi_register() {
        let mut apic = apic();
        apic.registers_mut_for_test().write(REG_EOI, 0xFFFF_FFFF);
        apic.eoi();
        assert_eq!(apic.registers().read(REG_EOI), 0);
    }

    #[test]
    fn in_service_reads_the_isr_word() {
        let apic = {
            let mut apic = apic();
            // Vector 35 is bit 3 in ISR word 1 at offset 0x110.
            apic.registers_mut_for_test()
                .write(REG_IN_SERVICE + REGISTER_STRIDE, 1 << 3);
            apic
        };
        assert!(apic.in_service(35).unwrap(), "Vector 35 is bit 3");
        assert!(!apic.in_service(36).unwrap());
    }

    #[test]
    fn lapic_eoi_does_not_claim_to_mask_an_external_vector() {
        let mut apic = apic();
        apic.eoi();
        assert_eq!(apic.mask(33), Err(ApicError::UnsupportedMasking));
        assert_eq!(apic.unmask(33), Err(ApicError::UnsupportedMasking));
        assert_eq!(apic.is_masked(33), Err(ApicError::UnsupportedMasking));
    }
}
