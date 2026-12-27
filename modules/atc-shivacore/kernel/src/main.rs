// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
// ShivaCore — Kernel-Einstiegspunkt.
// K-Sprint 0: Boot (BIOS+UEFI via `bootloader` 0.11), serielle Debug-Konsole,
// Framebuffer-Textausgabe.
// K-Sprint 1: GDT + TSS (Double-Fault-Stack), IDT (Breakpoint/Double-Fault/
// Page-Fault), PIC-Remapping (0x20-0x2F), Timer+Keyboard-Interrupts aktiv.
// K-Sprint 2: Paging-Mapper (OffsetPageTable), Frame-Allocator, Heap-
// Allokator (linked_list_allocator) -- `alloc` (Box/Vec/String) nutzbar.
// Kein Linux-Unterbau, kein Fremdcode jenseits des minimalen Boot-Protokolls.
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]
#![no_main]

extern crate alloc;

mod acpi_memory;
mod allocator;
mod framebuffer;
mod gdt;
mod hal;
mod identity_gate;
mod interrupts;
mod memory;
mod mmio_operation_region;
mod serial;
/// Diensteverwaltung: dieselbe Instanz wie in der Bibliothek, hier fuer den
/// Kernel-Start noetig, weil der Exit-Pfad im Binaerbaum liegt.
mod services;
mod spawn_build;

use alloc::{boxed::Box, vec::Vec};
use bootloader_api::{
    BootInfo,
    config::{BootloaderConfig, Mapping},
    entry_point,
};
use core::panic::PanicInfo;
use shivacore::ats1000;
use shivacore::userspace;

// Bootloader anweisen, das gesamte physische RAM linear ins virtuelle
// Adressvolumen zu mappen (Voraussetzung fuer den Paging-Mapper in memory.rs).
/// Bootloader-Konfiguration: das physische RAM wird linear ins virtuelle Adressvolumen abgebildet, sonst koennte der Paging-Mapper in memory.rs nicht arbeiten.
pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

/// One canonical registry owns all kernel MMIO mapping lifetimes.
static MMIO_MAPPING_REGISTRY: globus_devices::mmio_registry::SynchronizedMmioMappingRegistry =
    globus_devices::mmio_registry::SynchronizedMmioMappingRegistry::new();

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    serial_println!("ShivaCore: Kernel-Einstiegspunkt erreicht.");

    let cpu = hal::CpuInfo::detect();
    serial_println!(
        "ShivaCore: CPU vendor={} family={} model={} stepping={} sse2={} sse41={} apic={} x2apic={} nx={} syscall={} one_gib_pages={} invariant_tsc={} smep={} smap={} xsave={} osxsave={} avx_hw={} avx_usable={} avx2_hw={} avx2_usable={} avx512f_hw={} avx512f_usable={} xcr0={:?}",
        cpu.vendor_name(),
        cpu.family,
        cpu.model,
        cpu.stepping,
        cpu.features.sse2,
        cpu.features.sse41,
        cpu.features.apic,
        cpu.features.x2apic,
        cpu.features.nx,
        cpu.features.syscall,
        cpu.features.one_gib_pages,
        cpu.features.invariant_tsc,
        cpu.features.smep,
        cpu.features.smap,
        cpu.features.xsave,
        cpu.features.osxsave,
        cpu.features.avx_hardware,
        cpu.features.avx_usable,
        cpu.features.avx2_hardware,
        cpu.features.avx2_usable,
        cpu.features.avx512f_hardware,
        cpu.features.avx512f_usable,
        cpu.xcr0
    );
    if !cpu.boot_compatible() {
        panic!("ShivaCore: CPU lacks required x86-64 boot features (SSE2/NX/APIC)");
    }
    serial_println!("ShivaCore: CPU HAL compatibility check OK.");
    // PAT/MTRR are validated before the first device MMIO mapping. The backend
    // uses PAT entry 3 (UC) and rejects WC until its range semantics are proven.
    let mmio_cache_flags = validate_mmio_cache_configuration();

    let phys_mem_offset_raw = boot_info
        .physical_memory_offset
        .into_option()
        .expect("Bootloader hat physical_memory_offset nicht gesetzt (Config fehlt?)");
    let (validated_tables, madt, hpet_base) =
        validate_acpi_boot_tables(boot_info, phys_mem_offset_raw)
            .unwrap_or_else(|error| panic!("ShivaCore: ACPI validation failed: {}", error));
    serial_println!(
        "ShivaCore: ACPI RSDP/root/table checksums validated; tables={}",
        validated_tables
    );
    // Die ACPI-Geraeteliste wird erst nach der Heap-Initialisierung
    // veroeffentlicht: eine `Vec` vor dem Heap ist eine Allokation ins Nichts
    // (QEMU-Lauf: "Allokation fehlgeschlagen: Layout { size: 96, align: 8 }").
    // MADT-Zusammenfassung und HPET-Basis sind Kopien, sie reisen mit.
    // Fuer die spaetere Veroeffentlichung (nach der Heap-Initialisierung).
    let acpi_summary = madt;
    let acpi_hpet_base = hpet_base;
    // Die Ramdisk wird weiter unten gelesen, nach der Heap-Initialisierung:
    // der ELF-Parser legt Puffer an, und eine `Vec` vor dem Heap ist eine
    // Allokation ins Nichts (QEMU: "Allokation fehlgeschlagen: Layout { size: 224,
    // align: 8 }").
    let ioapic_info = madt.and_then(|summary| summary.ioapic);
    let lapic_base = match madt {
        Some(summary) => {
            let ioapic = match summary.ioapic {
                Some(ioapic) => ioapic,
                None => shivacore::madt::IoApic {
                    id: 0xFF,
                    address: 0,
                    gsi_base: 0,
                },
            };
            serial_println!(
                "ShivaCore: MADT local_apic=0x{:X} ioapic=0x{:X} gsi_base={} cpus={}/{} overrides={} x2apic={} unknown={}",
                summary.local_apic_address,
                ioapic.address,
                ioapic.gsi_base,
                summary.processors_enabled,
                summary.processors,
                summary.overrides,
                summary.x2apic_processors,
                summary.unknown_entries
            );

            // MADT "processors_enabled" beschreibt Firmware-Topology, nicht
            // bereits gestartete APs. Der aktive Kernel hat noch keinen INIT/SIPI-
            // Startup-Pfad; daher ist bis zur AP-Online-Bestaetigung nur der BSP
            // tatsaechlich online. Reclaim/Unmap muessen reale Online-CPUs zaehlen.
            crate::interrupts::set_online_cpus(1);
            serial_println!(
                "ShivaCore: SMP topology: firmware-enabled={} actual-online=1 (BSP; AP startup pending).",
                summary.processors_enabled
            );
            if summary.local_apic_address == 0 {
                shivacore::apic::LAPIC_DEFAULT_BASE
            } else {
                summary.local_apic_address
            }
        }
        None => {
            serial_println!("ShivaCore: WARNUNG -- keine MADT im ACPI-Baum gefunden.");
            shivacore::apic::LAPIC_DEFAULT_BASE
        }
    };
    let phys_mem_offset = x86_64::VirtAddr::new(phys_mem_offset_raw);

    if let Some(fb) = boot_info.framebuffer.as_mut() {
        framebuffer::init(fb);
        println!("ShivaCore Kernel v0.0.3 -- K-Sprint 2");
        println!("Boot: OK | Serial: OK | Framebuffer: OK");
    } else {
        serial_println!("ShivaCore: WARNUNG -- kein Framebuffer vom Bootloader erhalten.");
    }

    gdt::init();
    interrupts::init_idt();
    x86_64::instructions::interrupts::int3();
    interrupts::init_pics();
    serial_println!("ShivaCore: GDT/IDT/PIC OK (K-Sprint 1).");

    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    // Adressraeume je Prozess: hier gemerkt, spaeter dem Scheduler uebergeben.
    let (boot_cr3_frame, boot_cr3_flags) = shivacore::addr_space::active();
    let cr3_total_before_test = boot_cr3_frame;
    let mut cr3_first: u64 = 0;
    let mut cr3_second: u64 = 0;
    let mut cr3_third: u64 = 0;
    let mut cr3_fourth: u64 = 0;
    let mut frame_allocator =
        unsafe { memory::BootInfoFrameAllocator::init(&boot_info.memory_regions) };

    allocator::init_heap(&mut mapper, &mut frame_allocator)
        .expect("Heap-Initialisierung fehlgeschlagen");
    serial_println!("ShivaCore: Paging-Mapper + Heap initialisiert (100 KiB).");

    // IDENT-001 im Image (Owner-Entscheidung 14.11.2026): Argon2id mit 19 MiB,
    // t = 2, p = 1 — gemessen im Kernel, nicht vom Host uebernommen.
    //
    // Dafuer wird der Haufen einmalig um 20 MiB aus dem Frame-Vorrat erweitert;
    // 19 MiB am Stueck passen nicht in die 512 KiB, die der Supervisor braucht.
    // Geprueft wird der ganze Weg: Datensatz bauen, fail-closed lesen, richtiges
    // Passwort bestaetigen, falsches ablehnen.
    {
        use globus_identity_core as identity;

        match allocator::extend_heap(&mut mapper, &mut frame_allocator, 20 * 1024 * 1024) {
            Ok(added) => serial_println!(
                "ShivaCore: IDENT-001 Haufen erweitert um {} KiB (frei jetzt {} KiB)",
                added / 1024,
                allocator::free_bytes() / 1024
            ),
            Err(_) => serial_println!(
                "ShivaCore: IDENT-001 Haufen NICHT erweitert ({} KiB frei) — KDF wird fail-closed ablehnen",
                allocator::free_bytes() / 1024
            ),
        }

        let params = identity::KdfParams::OWNER_DEFAULT;
        let salt = [0x5Au8; identity::SALT_LEN];
        let mut hash = [0u8; identity::HASH_LEN];
        let tsc_hz = calibrate_tsc(20);
        let started = unsafe { core::arch::x86_64::_rdtsc() };
        let calculated = identity::hash_into(params, b"messung-im-image", &salt, &mut hash);
        let cycles = unsafe { core::arch::x86_64::_rdtsc() }.saturating_sub(started);
        match (&calculated, tsc_hz) {
            (Ok(()), Some(hz)) if hz > 0 => {
                let ms = (cycles as u128 * 1000 / hz as u128) as u64;
                serial_println!(
                    "ShivaCore: IDENT-001 Messung im Image: Argon2id {} KiB t={} p={} = {} ms ({} TSC, {} Hz) — gemessen, nicht geschaetzt",
                    params.memory_kib,
                    params.iterations,
                    params.parallelism,
                    ms,
                    cycles,
                    hz
                );
            }
            (Ok(()), _) => serial_println!(
                "ShivaCore: IDENT-001 Messung im Image: Argon2id gerechnet, {} TSC-Zyklen; TSC nicht kalibriert, keine ms-Angabe",
                cycles
            ),
            (Err(error), _) => serial_println!(
                "ShivaCore: IDENT-001 Messung im Image: KDF nicht rechenbar ({:?}) — fail-closed",
                error
            ),
        }

        // Der ganze Pruefweg im Image: Datensatz bauen, fail-closed lesen,
        // bestaetigen, ablehnen. Ohne Sitzung, ohne PID (Entscheidung 3).
        let record_bytes = {
            let mut bytes = [0u8; identity::RECORD_LEN];
            bytes[0..4].copy_from_slice(&identity::MAGIC);
            bytes[4] = identity::FORMAT_VERSION;
            bytes[5] = identity::KDF_ARGON2ID;
            bytes[6..8].copy_from_slice(&(params.memory_kib as u16).to_le_bytes());
            bytes[8..12].copy_from_slice(&params.iterations.to_le_bytes());
            bytes[12] = params.parallelism as u8;
            bytes[16..32].copy_from_slice(&salt);
            bytes[32..64].copy_from_slice(&hash);
            bytes
        };
        let verdict = match identity::CredentialRecord::parse(&record_bytes) {
            Ok(record) => {
                let good = record.verify(b"messung-im-image");
                let bad = record.verify(b"falsches-passwort");
                match (good, bad) {
                    (Ok(()), Err(identity::VerifyError::WrongPassword)) => {
                        Ok("richtig bestaetigt, falsch abgewiesen")
                    }
                    _ => Err("Pruefweg unerwartet"),
                }
            }
            Err(_) => Err("Datensatz nicht lesbar"),
        };
        match verdict {
            Ok(text) => serial_println!("ShivaCore: IDENT-001 Pruefweg im Image: {}", text),
            Err(text) => serial_println!(
                "ShivaCore: IDENT-001 Pruefweg im Image: {} — fail-closed",
                text
            ),
        }
    }

    // SC-006 REQ-03: Die LAPIC-Registerschicht an das MMIO-Fenster anbinden.
    // Ohne diesen Schritt blieb `apic.rs` folgenlos.
    let lapic_window = map_mmio_range(
        &mut mapper,
        &mut frame_allocator,
        phys_mem_offset,
        boot_cr3_frame.start_address().as_u64(),
        lapic_base,
        0x1000,
        mmio_cache_flags,
    )
    .unwrap_or_else(|error| panic!("LAPIC MMIO map transaction failed: {:?}", error));
    MMIO_MAPPING_REGISTRY
        .acquire(lapic_window.handle)
        .unwrap_or_else(|error| panic!("LAPIC MMIO lease failed: {:?}", error));
    // The LAPIC remains permanently leased while interrupt/EOI paths can use it.
    let lapic_address = lapic_window.address;
    let mut lapic = unsafe {
        shivacore::apic::LocalApic::new(shivacore::apic::MappedRegisters::new(
            lapic_address.as_u64() as *mut u32,
        ))
    };
    let spurious = lapic.enable();
    // Exercise the same registry-bound, width-checked path that the AML
    // OperationRegion Handler will use. LAPIC ID is read-only; the temporary
    // lease must pin the mapping until this access object has been dropped.
    // SAFETY: map_mmio_range installed and validated this identity-mapped
    // UC window; its registry handle is live and the permanent LAPIC lease
    // remains held for the complete interrupt-controller lifetime.
    let lapic_operation_region = unsafe {
        mmio_operation_region::from_registered_mapping(
            &MMIO_MAPPING_REGISTRY,
            lapic_window.handle,
            lapic_window.address.as_u64(),
            lapic_window.address,
            lapic_window.size,
        )
    }
    .unwrap_or_else(|error| panic!("LAPIC OperationRegion creation failed: {:?}", error));
    let lapic_id_register = lapic_operation_region
        .read(
            0x20,
            globus_devices::mmio_operation_region::MmioOperationWidth::Dword,
        )
        .unwrap_or_else(|error| panic!("LAPIC OperationRegion read failed: {:?}", error));
    drop(lapic_operation_region);
    serial_println!(
        "ShivaCore: LAPIC OperationRegion lease/read OK (ID register=0x{:08X}).",
        lapic_id_register
    );
    serial_println!(
        "ShivaCore: LAPIC aktiv (id={}, spurious=0x{:X}).",
        lapic.id(),
        spurious
    );

    // Adressraum-Selbsttest: Kann der Kernel in einer selbstgebauten Tabelle
    // weiterlaufen — inklusive Timer-IRQ ueber die LAPIC-MMIO-Seite?
    //
    // Der Test schaltet wirklich um und wieder zurueck. Eine falsch geerbte
    // Tabelle beendet den Boot an dieser Stelle sofort und unmissverstaendlich;
    // ein Kommentar kann das nicht leisten. Gewartet wird auf Timer-Ticks, weil
    // deren Zustellung den LAPIC-Zugriff im neuen Adressraum erzwingt.
    if let Some(space) = unsafe {
        shivacore::addr_space::AddressSpace::create(
            phys_mem_offset,
            &mut frame_allocator,
            &[],
            cr3_total_before_test,
        )
    } {
        let (boot_frame, boot_flags) = shivacore::addr_space::active();
        let before = crate::interrupts::TIMER_TICKS.load(core::sync::atomic::Ordering::Acquire);
        space.install();
        let mut spins = 0u64;
        while crate::interrupts::TIMER_TICKS.load(core::sync::atomic::Ordering::Acquire)
            < before + 3
        {
            spins += 1;
            if spins > 200_000_000 {
                break;
            }
            core::hint::spin_loop();
        }
        let ticks =
            crate::interrupts::TIMER_TICKS.load(core::sync::atomic::Ordering::Acquire) - before;
        // Diagnose statt Vermutung: wenn die Warteschranke greift, kommen in
        // dieser Zeit keine Ticks an. Das ist ein eigener Befund und darf nicht
        // als "langsamer Boot" durchgehen.
        if ticks < 3 {
            serial_println!(
                "ShivaCore: Adressraum-Selbsttest: Warteschranke erreicht, nur {} von 3 Ticks (Spins={})",
                ticks,
                spins
            );
        }
        shivacore::addr_space::restore(boot_frame, boot_flags);
        serial_println!(
            "ShivaCore: Adressraum-Selbsttest: Tabelle 0x{:X} aktiv, {} Timer-Ticks im eigenen Raum, Kernel laeuft",
            space.frame().start_address().as_u64(),
            ticks
        );
    } else {
        serial_println!("ShivaCore: Adressraum-Selbsttest uebersprungen (kein Frame frei)");
    }
    serial_println!(
        "ShivaCore: LAPIC vector masking unsupported; external IRQ masking must use IOAPIC GSI entries."
    );

    // SC-006 REQ-09: Selbsttest der DMA-Autorisierung. Der Test laeuft durch
    // den echten Code der Policy-Schicht, damit nicht nur die Unit-Tests
    // belegen, dass die Logik im Kernel-Binary vorhanden ist. Er belegt
    // ausdruecklich nicht, dass eine IOMMU programmiert wird — das ist offen.
    {
        use shivacore::capability::{CapabilityTable, ResourceType, Rights};
        let mut caps = CapabilityTable::new();
        let mut dma = shivacore::dma_auth::DmaAuthorizer::new();
        let own = caps
            .create_typed(
                shivacore::ats1000::Pid(1000),
                ResourceType::Device,
                3,
                Rights::ACCESS,
            )
            .expect("DMA-Selbsttest: Device-Cap");
        let foreign = caps
            .create_typed(
                shivacore::ats1000::Pid(1001),
                ResourceType::Device,
                3,
                Rights::ACCESS,
            )
            .expect("DMA-Selbsttest: fremde Device-Cap");
        let mut ok = true;
        let domain = match dma.assign_device(caps.get(own).expect("Cap"), 3) {
            Ok(domain) => Some(domain),
            Err(_) => {
                ok = false;
                None
            }
        };
        if let Some(domain) = domain {
            // Fremder Prozess darf die Domain nicht befuellen.
            ok &= dma
                .map_window(
                    caps.get(foreign).expect("Cap"),
                    domain,
                    shivacore::dma_auth::DmaWindow {
                        iova: 0,
                        physical: 0x2000_0000,
                        length: 4096,
                        writable: true,
                    },
                )
                .is_err();
            // Dieselbe Cap oeffnet kein zweites Geraet.
            ok &= dma.assign_device(caps.get(own).expect("Cap"), 5).is_err();
        } else {
            ok = false;
        }
        let stats = dma.stats();
        if ok {
            serial_println!(
                "ShivaCore: SC-006 DMA-Selbsttest bestanden (Geraet=3 Domain={:?}, Ablehnungen: fremd={} falsch={})",
                domain,
                stats.denied_foreign_domain,
                stats.denied_wrong_device
            );
        } else {
            serial_println!(
                "ShivaCore: SC-006 DMA-Selbsttest FEHLGESCHLAGEN (erlaubt={} fremd={} falsch={})",
                stats.authorized,
                stats.denied_foreign_domain,
                stats.denied_wrong_device
            );
        }
    }

    // SC-006 REQ-11: Enum-Quelle. Die Geraete-Registratur im Service Space
    // braucht eine Liste, die nicht geraten ist; hier wird sie gelesen.
    // Die Entdeckung vergibt keine Rechte — wer ein Geraet benutzen darf,
    // entscheidet weiterhin die Device-Cap.
    // Programm aus der Ramdisk, falls eine mitgegeben wurde. Es ersetzt weiter
    // unten den eingebauten Platzhalter: dieselben Seiten, derselbe Weg nach
    // Ring 3, nur mit echtem Code von einem Datentraeger.
    // Ab hier traegt das Programm Code UND Daten: das Abbild kommt aus dem
    // ELF (Code-Segment, Datensegment, bss-Nullen), nicht mehr nur aus dem
    // Code-Segment.
    let mut ramdisk_program: Option<userspace::UserBinary> = None;
    // Zweites Programm aus demselben Verzeichnis: es bekommt einen eigenen
    // Prozess, damit das Verzeichnis nicht nur Auswahl, sondern auch Vielfalt
    // bedeutet.
    let mut ramdisk_second: Option<userspace::UserBinary> = None;

    // Die Ramdisk traegt das erste echte Userspace-Programm. Ohne sie ist der
    // Kernel ein geschlossenes Ganzes; mit ihr kommt ein Programm von einem
    // Datentraeger.
    //
    // Gelesen wird ueber die Adresse aus `BootInfo`, und die ist bereits
    // virtuell: der Bootloader hat die Ramdisk selbst abgebildet. Ein Versuch,
    // sie ueber `physical_memory_offset` zu lesen, scheitert zu Recht mit
    // "bytes are outside a single reported physical-memory region" — das ist
    // die Bereichspruefung, die hier nicht greift, weil es keine physische
    // Adresse ist.
    const MAX_RAMDISK_BYTES: u64 = 64 * 1024 * 1024;
    if let Some(ramdisk_address) = boot_info.ramdisk_addr.into_option() {
        let ramdisk_len = boot_info.ramdisk_len;
        if ramdisk_address != 0 && ramdisk_len > 0 && ramdisk_len <= MAX_RAMDISK_BYTES {
            let bytes = unsafe {
                core::slice::from_raw_parts(ramdisk_address as *const u8, ramdisk_len as usize)
            };
            // Zwei Formen: ein Verzeichnis (dann wird nach Namen gewaehlt) oder
            // ein nacktes Programm (dann ist es das Init). Ein Image ohne
            // Verzeichnis soll weiter booten.
            let program: Option<(alloc::string::String, &[u8])> =
                if shivacore::ramdisk::is_container(bytes) {
                    match shivacore::ramdisk::parse(bytes) {
                        Ok(entries) => {
                            // IDENT-002: Der Anmeldedatensatz kommt aus einer
                            // eigenen Datei im Systemnamensraum, nicht aus dem
                            // Programm. Fehlt oder passt er nicht, wird das
                            // gesagt — eine Anmeldung gibt es dann nicht.
                            match shivacore::identity_file::load(&entries, bytes) {
                                Ok(record) => {
                                    serial_println!(
                                        "ShivaCore: IDENT-002 Datensatz aus der Ramdisk: gelesen ({} Byte, Argon2id {} KiB t={} p={})",
                                        globus_identity_core::RECORD_LEN,
                                        record.params.memory_kib,
                                        record.params.iterations,
                                        record.params.parallelism
                                    );
                                    // IDENT-003: Der Datensatz geht an das
                                    // Prueftor; ab hier prueft der Kernel, nicht
                                    // das Fenster.
                                    identity_gate::publish(record);
                                    serial_println!(
                                        "ShivaCore: IDENT-003 Prueftor bereit (Syscall {:#06X}, nur der Konsolenbesitzer)",
                                        libshivacore::Syscall::IdentityCheck.id()
                                    );
                                }
                                Err(error) => serial_println!(
                                    "ShivaCore: IDENT-002 Datensatz aus der Ramdisk: {:?} — fail-closed, keine Anmeldung",
                                    error
                                ),
                            }
                            // Gezaehlt und gezeigt werden nur Eintraege, die
                            // ein Programm sehen darf: der Anmeldedatensatz
                            // ist kein Programm und geht Programme nichts an.
                            let names: Vec<&str> = entries
                                .iter()
                                .filter(|entry| {
                                    shivacore::ramdisk::may_read(
                                        &entry.name,
                                        shivacore::ramdisk::Reader::Program,
                                    )
                                })
                                .map(|entry| entry.name.as_str())
                                .collect();
                            serial_println!(
                                "ShivaCore: Ramdisk-Verzeichnis: {} Programme ({})",
                                names.len(),
                                names.join(", ")
                            );
                            let chosen = shivacore::ramdisk::lookup(
                                &entries,
                                "init",
                                shivacore::ramdisk::Reader::Program,
                            )
                            .or_else(|| {
                                entries.iter().find(|entry| {
                                    shivacore::ramdisk::may_read(
                                        &entry.name,
                                        shivacore::ramdisk::Reader::Program,
                                    )
                                })
                            })
                            .map(|entry| entry.name.clone());
                            // Das zweite Programm: der erste Eintrag, der nicht
                            // das Init ist. Es bekommt unten einen eigenen
                            // Prozess, damit das Verzeichnis nicht nur Auswahl,
                            // sondern auch Vielfalt bedeutet.
                            if let Some(chosen_name) = &chosen {
                                for entry in entries
                                    .iter()
                                    .filter(|e| &e.name != chosen_name)
                                    .filter(|e| {
                                        shivacore::ramdisk::may_read(
                                            &e.name,
                                            shivacore::ramdisk::Reader::Program,
                                        )
                                    })
                                {
                                    let Some(data) = entry.data(bytes) else {
                                        continue;
                                    };
                                    let Ok(binary) = shivacore::elf_loader::user_binary_from_elf(
                                        &entry.name,
                                        data,
                                    ) else {
                                        continue;
                                    };
                                    ramdisk_second = Some(binary);
                                    break;
                                }
                            }
                            chosen.and_then(|name| {
                                let entry = shivacore::ramdisk::find(&entries, &name)?;
                                entry.data(bytes).map(|data| (name, data))
                            })
                        }
                        Err(error) => {
                            serial_println!("ShivaCore: Ramdisk-Verzeichnis unlesbar: {:?}", error);
                            None
                        }
                    }
                } else {
                    Some((alloc::string::String::from("programm"), bytes))
                };

            if let Some((name, program_bytes)) = program {
                match shivacore::elf_loader::ElfParser::parse(program_bytes) {
                    Ok(parser) => {
                        let code_len = parser
                            .code_segment()
                            .and_then(|segment| parser.segment_data(segment).ok())
                            .map(|data| data.len())
                            .unwrap_or(0);
                        serial_println!(
                            "ShivaCore: Programm '{}' aus Ramdisk: {} Bytes ELF, Einstieg {:#x}, Code {} Bytes",
                            name,
                            program_bytes.len(),
                            parser.entry_point(),
                            code_len
                        );
                        match shivacore::elf_loader::user_binary_from_elf(&name, program_bytes) {
                            Ok(binary) => {
                                serial_println!(
                                    "ShivaCore: Abbild '{}': Code {} Bytes, Daten {} Bytes (inkl. bss)",
                                    name,
                                    binary.code.len(),
                                    binary.data.len()
                                );
                                ramdisk_program = Some(binary);
                            }
                            Err(error) => serial_println!(
                                "ShivaCore: Programm '{}' nicht abbildbar: {:?}",
                                name,
                                error
                            ),
                        }
                    }
                    Err(error) => {
                        serial_println!(
                            "ShivaCore: Programm '{}' ist kein lesbares ELF: {:?}",
                            name,
                            error
                        );
                    }
                }
            }
        } else {
            serial_println!(
                "ShivaCore: Ramdisk-Adresse {:#x} / Laenge {} abgelehnt",
                ramdisk_address,
                ramdisk_len
            );
        }
    }

    #[cfg(feature = "x86-boot")]
    {
        use shivacore::pci_scan::{DeviceKind, IoConfigSpace, describe, scan_tree};
        let mut cfg = IoConfigSpace;
        // scan_tree folgt Bruecken: auf einer Maschine mit Steckplaetzen haengt
        // der groesste Teil der Geraete nicht am Root-Bus.
        let devices = scan_tree(&mut cfg, 0);
        for found in &devices {
            let (bus, device, function, vendor, id, kind) = describe(found);
            serial_println!(
                "ShivaCore: PCI {:02x}:{:02x}.{} {:04x}:{:04x} {}",
                bus,
                device,
                function,
                vendor,
                id,
                kind
            );
        }
        // Der Vorrat ist der Ort, an dem der Service Space spaeter nachfragt;
        // das Log ist nur die Quittung fuer den Boot.
        let published = shivacore::boot_devices::BOOT_DEVICES.publish(devices.clone());
        serial_println!(
            "ShivaCore: Geraetevorrat: {} Geraete fuer den Service Space abrufbar",
            published
        );
        // Zweite Quelle: Geraete, die hinter keinem PCI-Konfigurationsraum
        // liegen (Local APIC, IOAPIC, HPET). Der Vorrat ist getrennt, weil ein
        // ACPI-Geraet keine Bus/Geraet/Funktion-Kennung hat.
        if let Some(summary) = acpi_summary {
            let acpi_devices = shivacore::acpi_devices::from_summary(&summary, acpi_hpet_base);
            let names: Vec<&str> = acpi_devices.iter().map(|d| d.name()).collect();
            let count = shivacore::boot_devices::BOOT_ACPI_DEVICES.publish(acpi_devices);
            serial_println!(
                "ShivaCore: ACPI-Geraete: {} ({}) fuer den Service Space abrufbar",
                count,
                names.join(", ")
            );
        }
        let count = |kind: DeviceKind| devices.iter().filter(|d| d.kind() == kind).count();
        serial_println!(
            "ShivaCore: SC-006 PCI-Enumeration: {} Geraete (storage={} network={} display={} bridge={} usb={} other={})",
            devices.len(),
            count(DeviceKind::Storage),
            count(DeviceKind::Network),
            count(DeviceKind::Display),
            count(DeviceKind::Bridge),
            count(DeviceKind::Usb),
            count(DeviceKind::Other)
        );

        // Audit fuer die Treiberinitialisierung: die gefundenen Geraete sind
        // sicherheitsrelevant, weil IRQ- und DMA-Rechte daran haengen.
        shivacore::security::record(
            "kernel",
            "driver.pci_enumeration",
            &alloc::format!(
                "geraete={} storage={} network={} display={} bridge={} usb={} other={}",
                devices.len(),
                count(DeviceKind::Storage),
                count(DeviceKind::Network),
                count(DeviceKind::Display),
                count(DeviceKind::Bridge),
                count(DeviceKind::Usb),
                count(DeviceKind::Other)
            ),
            shivacore::security::AuditResult::Allowed,
        );
    }

    // SC-006 REQ-03: IOAPIC programmieren. Der Treiber liest die Eintragszahl
    // aus dem Versionsregister und beschreibt die Redirection-Tabelle.
    match ioapic_info {
        Some(info) if info.address != 0 => {
            serial_println!(
                "ShivaCore: IOAPIC-Mapping base=0x{:X} startet.",
                info.address
            );
            let ioapic_window = map_mmio_range(
                &mut mapper,
                &mut frame_allocator,
                phys_mem_offset,
                boot_cr3_frame.start_address().as_u64(),
                u64::from(info.address),
                0x1000,
                mmio_cache_flags,
            )
            .unwrap_or_else(|error| panic!("IOAPIC MMIO map transaction failed: {:?}", error));
            MMIO_MAPPING_REGISTRY
                .acquire(ioapic_window.handle)
                .unwrap_or_else(|error| panic!("IOAPIC MMIO lease failed: {:?}", error));
            // The IOAPIC remains leased for as long as programmed routes can
            // deliver interrupts through its redirection table.
            let ioapic_base = ioapic_window.address;
            serial_println!(
                "ShivaCore: IOAPIC-Fenster bei 0x{:X}.",
                ioapic_base.as_u64()
            );
            let mut ioapic = shivacore::ioapic::IoApic::new(
                unsafe {
                    shivacore::ioapic::MappedRegisters::new(ioapic_base.as_u64() as *mut u32)
                },
                info.gsi_base,
            );
            let ioapic_id = ioapic.id();
            let ioapic_version = ioapic.version();
            let ioapic_gsi_base = ioapic.gsi_base();
            let ioapic_entries = ioapic.max_entries();
            serial_println!(
                "ShivaCore: IOAPIC id={} version=0x{:X} gsi_base={} entries={}",
                ioapic_id,
                ioapic_version,
                ioapic_gsi_base,
                ioapic_entries
            );
            crate::interrupts::install_ioapic_controller(ioapic, ioapic_window.handle)
                .unwrap_or_else(|error| panic!("IOAPIC controller install failed: {}", error));

            // IRQ 0 (PIT) auf seine GSI abbilden: die MADT-Overrides entscheiden,
            // nicht die Annahme GSI == IRQ.
            let timer_gsi = match madt {
                Some(summary) => shivacore::madt::gsi_for_irq(&summary, 0),
                None => 0,
            };
            // Die Zuordnung Line -> GSI -> Vektor gehoert in eine Tabelle, nicht
            // in eine Zahl: sonst weiss niemand, welche Vektoren noch frei sind.
            let timer_vector: u8 = 0x50;
            // Der Vektor, auf den zugestellt wird, ist der des IDT-Handlers;
            // timer_vector (0x50) ist nur der Probedruck vor dem Umschalten.
            let timer_route =
                match crate::interrupts::fix_route(0, timer_gsi, crate::interrupts::TIMER_VECTOR) {
                    Ok(route) => route,
                    Err(error) => {
                        serial_println!(
                            "ShivaCore: WARNUNG -- Timer-Route nicht eintragbar: {:?}",
                            error
                        );
                        shivacore::irq_routing::IrqRoute {
                            irq: 0,
                            gsi: timer_gsi,
                            vector: crate::interrupts::TIMER_VECTOR,
                        }
                    }
                };
            serial_println!(
                "ShivaCore: IRQ-Routing: IRQ {} -> GSI {} -> Vektor 0x{:X}, naechster freier Geraetevektor {}",
                timer_route.irq,
                timer_route.gsi,
                timer_route.vector,
                match crate::interrupts::next_free_vector() {
                    Some(vector) => format_hex(vector),
                    None => alloc::format!("keiner"),
                }
            );
            let entry = shivacore::ioapic::RedirectionEntry::fixed(timer_vector, lapic.id());
            match crate::interrupts::set_ioapic_redirection_entry(timer_gsi, entry) {
                Ok(read_back) => {
                    serial_println!(
                        "ShivaCore: IOAPIC GSI {} -> Vektor 0x{:X} programmiert (maskiert={}, Ruecklesung={})",
                        timer_gsi,
                        read_back.vector,
                        read_back.masked,
                        read_back.vector == timer_vector
                    );
                }
                Err(error) => {
                    serial_println!(
                        "ShivaCore: WARNUNG -- IOAPIC-Eintrag fuer GSI {} nicht schreibbar: {:?}",
                        timer_gsi,
                        error
                    );
                }
            }
            // Zweite Line: die Tastatur bekommt den ersten freien Geraetevektor
            // aus der Tabelle. Der IDT-Eintrag liegt auf KEYBOARD_VECTOR; laufen
            // die beiden auseinander, meldet der Bootlauf es statt zu schweigen.
            let keyboard_gsi = match madt {
                Some(summary) => shivacore::madt::gsi_for_irq(&summary, 1),
                None => 1,
            };
            match crate::interrupts::route_line(1, keyboard_gsi) {
                Ok(route) => {
                    serial_println!(
                        "ShivaCore: IRQ-Routing: IRQ {} -> GSI {} -> Vektor {:#X}",
                        route.irq,
                        route.gsi,
                        route.vector
                    );
                    if route.vector != crate::interrupts::KEYBOARD_VECTOR {
                        serial_println!(
                            "ShivaCore: WARNUNG -- Route {:#X} passt nicht zum IDT-Eintrag {:#X}",
                            route.vector,
                            crate::interrupts::KEYBOARD_VECTOR
                        );
                    }
                    // Abonnieren, bevor der Eintrag freigegeben wird: sonst
                    // kaeme der erste Tastendruck an einer Line vorbei, die in
                    // der Tabelle noch niemanden hat.
                    match crate::interrupts::subscribe_kernel_line(u32::from(route.irq)) {
                        Ok(line) => {
                            serial_println!(
                                "ShivaCore: IRQ-Bruecke: Line {} abonniert (Kernel-Cap SUBSCRIBE|ACK)",
                                line
                            );
                        }
                        Err(reason) => {
                            serial_println!(
                                "ShivaCore: WARNUNG -- Line {} nicht abonniert: {}",
                                route.irq,
                                reason
                            );
                        }
                    }
                    let mut keyboard_entry =
                        shivacore::ioapic::RedirectionEntry::fixed(route.vector, lapic.id());
                    keyboard_entry.masked = false;
                    match crate::interrupts::set_ioapic_redirection_entry(route.gsi, keyboard_entry)
                    {
                        Ok(read_back) => {
                            serial_println!(
                                "ShivaCore: Tastatur auf IOAPIC: GSI {} -> Vektor {:#X}, maskiert={}",
                                route.gsi,
                                read_back.vector,
                                read_back.masked
                            );
                        }
                        Err(error) => {
                            serial_println!(
                                "ShivaCore: WARNUNG -- Tastatur-Eintrag fuer GSI {} fehlgeschlagen: {:?}",
                                route.gsi,
                                error
                            );
                        }
                    }
                }
                Err(error) => {
                    serial_println!(
                        "ShivaCore: WARNUNG -- Tastatur-Route nicht eintragbar: {:?}",
                        error
                    );
                }
            }

            // Vor dem Umschalten messen, wie lange 20 zugestellte Ticks unter
            // der PIC dauern. Gleiche PIT-Frequenz (100 Hz), also ist der
            // TSC-Abstand direkt mit der IOAPIC-Phase vergleichbar.
            const PROBE_TICKS: u64 = 40;
            let tsc_per_second = calibrate_tsc(20);
            let pic_probe = measure_ticks(PROBE_TICKS);
            let pic_delta = pic_probe.map(|(tsc, _)| tsc);
            let pic_rate = tsc_per_second.and_then(|tsc| measure_tick_rate(PROBE_TICKS, tsc));

            // SC-006: Zustellung von der PIC auf den IOAPIC umschalten.
            // Reihenfolge ist bindend: erst die PIC verstummen lassen, dann den
            // Bestaetigungsweg umstellen, erst danach den Eintrag freigeben.
            unsafe {
                crate::interrupts::PICS.lock().write_masks(0xFF, 0xFF);
            }
            serial_println!("ShivaCore: PIC maskiert (0xFF/0xFF), nur noch ein Zustellweg.");
            // SAFETY: the LAPIC mapping is identity-mapped and its permanent
            // registry lease was acquired before the interrupt route is enabled.
            unsafe {
                shivacore::apic::switch_acknowledge_to_apic(
                    lapic_address.as_u64(),
                    lapic_window.handle,
                );
            }
            serial_println!("ShivaCore: Bestaetigung laeuft ueber den Local APIC (EOI 0x0B0).");

            let mut armed = entry;
            armed.vector = timer_route.vector;
            armed.masked = false;
            match crate::interrupts::set_ioapic_redirection_entry(timer_gsi, armed) {
                Ok(read_back) => {
                    serial_println!(
                        "ShivaCore: Zustellung auf IOAPIC umgestellt: GSI {} -> Vektor 0x{:X}, maskiert={}",
                        timer_gsi,
                        read_back.vector,
                        read_back.masked
                    );
                }
                Err(error) => {
                    serial_println!(
                        "ShivaCore: WARNUNG -- Freigabe fuer GSI {} fehlgeschlagen: {:?}",
                        timer_gsi,
                        error
                    );
                }
            }
            let masks_before =
                crate::interrupts::GSI_MASK_SUCCESSES.load(core::sync::atomic::Ordering::Acquire);
            let unmasks_before =
                crate::interrupts::GSI_UNMASK_SUCCESSES.load(core::sync::atomic::Ordering::Acquire);
            let failures_before = crate::interrupts::GSI_MASK_FAILURES
                .load(core::sync::atomic::Ordering::Acquire)
                + crate::interrupts::GSI_UNMASK_FAILURES
                    .load(core::sync::atomic::Ordering::Acquire);
            let apic_probe = measure_ticks(PROBE_TICKS);
            let apic_delta = apic_probe.map(|(tsc, _)| tsc);
            let masks_after =
                crate::interrupts::GSI_MASK_SUCCESSES.load(core::sync::atomic::Ordering::Acquire);
            let unmasks_after =
                crate::interrupts::GSI_UNMASK_SUCCESSES.load(core::sync::atomic::Ordering::Acquire);
            let failures_after = crate::interrupts::GSI_MASK_FAILURES
                .load(core::sync::atomic::Ordering::Acquire)
                + crate::interrupts::GSI_UNMASK_FAILURES
                    .load(core::sync::atomic::Ordering::Acquire);
            serial_println!(
                "ShivaCore: IOAPIC GSI regression: ticks={} masks={} unmasks={} failures={}",
                PROBE_TICKS,
                masks_after.saturating_sub(masks_before),
                unmasks_after.saturating_sub(unmasks_before),
                failures_after.saturating_sub(failures_before)
            );
            let apic_rate = tsc_per_second.and_then(|tsc| measure_tick_rate(PROBE_TICKS, tsc));
            match (pic_delta, apic_delta) {
                (Some(pic), Some(apic)) if apic > 0 => {
                    serial_println!(
                        "ShivaCore: Tick-Messung {} Ticks: PIC={} TSC, IOAPIC={} TSC, Verhaeltnis={}.{}x",
                        PROBE_TICKS,
                        pic,
                        apic,
                        pic / apic,
                        (pic % apic) * 10 / apic
                    );
                }
                _ => {
                    serial_println!("ShivaCore: WARNUNG -- Tick-Messung ohne Ergebnis.");
                }
            }
            // Beide Zaehler werden an derselben Flanke gelesen, deshalb ist der
            // Vergleich exakt und nicht um einen Tick verschoben.
            match apic_probe {
                Some((_, steps)) => {
                    let drift = i128::from(steps) - i128::from(PROBE_TICKS);
                    serial_println!(
                        "ShivaCore: Zeitquelle: {} Ticks zugestellt, {} MonotonicTime-Schritte (Drift {:+})",
                        PROBE_TICKS,
                        steps,
                        drift
                    );
                }
                None => {
                    serial_println!("ShivaCore: WARNUNG -- Zeitquellenmessung ohne Ergebnis.");
                }
            }
            match (pic_rate, apic_rate) {
                (Some(pic), Some(apic)) => {
                    serial_println!(
                        "ShivaCore: Tick-Rate (PIT soll 100 Hz): PIC={} Hz, IOAPIC={} Hz",
                        pic,
                        apic
                    );
                }
                _ => {
                    serial_println!("ShivaCore: WARNUNG -- PIT-Kalibrierung fehlgeschlagen.");
                }
            }
        }
        _ => {
            serial_println!("ShivaCore: WARNUNG -- kein IOAPIC in der MADT gemeldet.");
        }
    }

    // Heap live testen: Box + Vec muessen funktionieren, ohne zu crashen.
    let boxed = Box::new(41);
    serial_println!("ShivaCore: Box-Test -- Wert: {}", *boxed);

    let mut vec = Vec::new();
    for i in 0..10 {
        vec.push(i);
    }
    serial_println!(
        "ShivaCore: Vec-Test -- Summe 0..10: {}",
        vec.iter().sum::<i32>()
    );

    println!("K-Sprint 2: Paging/Heap OK (Box+Vec getestet)");
    // Real kernel integration gate: execute the canonical kernel initialization
    // from the same UEFI -> kernel_main path after paging/heap are live.
    let kernel_state = shivacore::kernel_init::KernelState::boot()
        .expect("ShivaCore: canonical KernelState::boot() failed");
    serial_println!("ShivaCore: KernelState::boot() -> Done.");

    // P1-4: eine Capability Authority. Der Live-Pfad (Syscall-Gate) bekommt
    // denselben Arc, den Prozessmanager und VFS beim Boot erhalten haben.
    // Belegt wird das ueber die Instanzadresse, nicht ueber eine Annahme.
    let installed = interrupts::install_authority(kernel_state.authority.clone());
    let boot_identity = kernel_state.authority.identity();
    shivacore::security::record(
        "kernel",
        "authority.consolidate",
        &alloc::format!(
            "syscall-gate+process-manager+vfs -> eine Instanz {:#x}, geteilt={}",
            boot_identity,
            installed == boot_identity
        ),
        shivacore::security::AuditResult::Allowed,
    );
    serial_println!(
        "ShivaCore: Capability Authority: eine Instanz @ {:#x}, Gate teilt sie={}, {} Capabilities",
        boot_identity,
        installed == boot_identity,
        kernel_state.authority.count()
    );

    // P1-4-Nachweis ueber zwei Pfade: Capability ueber die Authority des
    // Prozess/VFS-Pfads anlegen und im Live-Gate wiederfinden. Waeren es zwei
    // Tabellen, stuende hier 0.
    {
        use shivacore::capability::{ResourceType, Rights};
        let probe = ats1000::Pid(0x0C0F);
        let probe_cap =
            kernel_state
                .authority
                .create(probe, ResourceType::Device, 0x77, Rights::READ);
        let seen_by_gate = interrupts::cap_count_for(probe);
        let granted_by_gate_authority =
            kernel_state
                .authority
                .check_any(probe, probe_cap.0, Rights::READ);
        kernel_state.authority.revoke(probe_cap);
        serial_println!(
            "ShivaCore: Authority-Crosscheck: cap={:?} ueber Prozess-Pfad angelegt, im Gate sichtbar={}, Rechte bestaetigt={}, nach Widerruf {}",
            probe_cap,
            seen_by_gate == 1,
            granted_by_gate_authority,
            kernel_state.authority.count_for(probe)
        );
    }

    // Fuer den Ressourcenbilanztest: Init bekommt vor dem Ring-3-Sprung eine
    // echte Capability. Ohne sie waere "0 widerrufen" nicht von "nichts zu
    // widerrufen" zu unterscheiden.
    {
        use shivacore::capability::{ResourceType, Rights};
        let init_pid = ats1000::Pid(1000);
        let cap = kernel_state.authority.create(
            init_pid,
            ResourceType::IpcChannel,
            0x10,
            Rights::READ | Rights::WRITE,
        );
        serial_println!(
            "ShivaCore: Init-Capability fuer die Bilanz: {:?} fuer PID=1000, im Gate sichtbar={}",
            cap,
            interrupts::cap_count_for(init_pid)
        );
    }

    // P1-3C: Kanal- und Handle-Bestand vor dem Ring-3-Sprung. Kanal 0x10
    // gehoert nur Init (zwei Nachrichten, ein Wartender), Kanal 0x11 ist mit
    // PID 1002 geteilt. Beim Exit muss der eine sterben und der andere fuer
    // 1002 offen bleiben.
    {
        use shivacore::ipc_lifecycle::{CHANNELS, HANDLES, HandleKind};
        let init = ats1000::Pid(1000);
        {
            let mut channels = CHANNELS.lock();
            channels.open(0x10, init);
            channels.enqueue(0x10, 0xA1);
            channels.enqueue(0x10, 0xA2);
            channels.wait(0x10, ats1000::Pid(1001));
            channels.open(0x11, init);
            channels.attach(0x11, ats1000::Pid(1002));
            channels.enqueue(0x11, 0xB1);
            // P1-3D: der echte Eingabekanal laeuft durch dieselbe Registry.
            // PID 1002 liest ihn per Syscall, Init ist zusaetzlicher
            // Teilnehmer — sein Exit darf den Kanal deshalb NICHT toeten.
            channels.open_with(
                shivacore::syscall::KERNEL_INPUT_CHANNEL,
                ats1000::Pid(1002),
                32,
            );
            channels.attach(shivacore::syscall::KERNEL_INPUT_CHANNEL, init);
        }
        {
            let mut handles = HANDLES.lock();
            handles.open(init, HandleKind::Channel, 0x10);
            handles.open(init, HandleKind::Channel, 0x11);
            handles.open(init, HandleKind::Process, 1001);
        }
        let (open, shared, messages) = CHANNELS.lock().snapshot();
        serial_println!(
            "ShivaCore: IPC-Bestand vor Ring 3: {} Kanaele ({} geteilt, {} Nachrichten), {} Handles fuer PID=1000",
            open,
            shared,
            messages,
            HANDLES.lock().count_for(init)
        );
    }

    // Real USER-001 smoke path: install executable user pages and enter CPL3
    // through IRETQ. The payload loops forever so timer IRQs can observe a
    // genuine ring-3 CPU context without executing privileged instructions.
    //
    // Mit Ramdisk laeuft hier das erste echte Programm: der Code kommt aus dem
    // ELF auf dem Datentraeger, nicht aus diesem Quelltext. Ohne Ramdisk bleibt
    // der eingebaute Platzhalter, damit ein nacktes Image weiter bootet.
    let (user_binary, user_addr_space, source) = match ramdisk_program.take() {
        Some(binary) => {
            let mut space = userspace::UserAddressSpace::default();
            // Seitenbuendig: der ELF-Einstiegspunkt liegt typischerweise bei
            // 0x400010. Unbuendig uebernommen wies map_user_binary jedes
            // gueltige Ramdisk-Programm als InvalidAddress ab (Boot-Panic).
            space.code_base = binary.entry_point & !0xFFF;
            (binary, space, "Ramdisk")
        }
        None => (
            userspace::UserBinary::from_bytes(
                "ring3-smoke",
                alloc::vec![
                    0x48, 0xB8, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // RAX=0x1000
                    0x48, 0xBB, 0x01, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // RBX=0x1001
                    0x49, 0xBC, 0x12, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // R12=0x1012
                    0xEB, 0xFE, // loop forever until timer preemption
                ],
                0x0040_0000,
            ),
            userspace::UserAddressSpace::default(),
            "eingebaut",
        ),
    };
    unsafe {
        // Eigener Adressraum: anlegen, aktivieren, dann laden. Das Laden
        // schreibt das Abbild ueber die VIRTUELLE Adresse — ohne aktive
        // Zieltabelle landete es in der Boot-Tabelle und der Prozess saehe
        // seine eigenen Seiten nie.
        let mut process_space = shivacore::addr_space::AddressSpace::create(
            phys_mem_offset,
            &mut frame_allocator,
            &user_addr_space.mapped_regions(),
            boot_cr3_frame,
        )
        .expect("ShivaCore: kein Adressraum fuer PID 1000");
        process_space.install();
        process_space
            .map_binary(
                &mut frame_allocator,
                phys_mem_offset,
                &user_binary,
                &user_addr_space,
            )
            .expect("ShivaCore: USER-001 user page mapping failed");
        // P1-3B: alle Frames dieses Adressraums anmelden — Wurzel, untere
        // Tabellen und die vom Mapper geholten Nutzerseiten. Angemeldet wird
        // nach dem Abbilden, sonst fehlen die Zwischentabellen, die der Mapper
        // selbst anlegt.
        shivacore::reclaim::RECLAIMER
            .register_tables(shivacore::ats1000::Pid(1000), process_space.all_frames());
        cr3_first = process_space.frame().start_address().as_u64();
    }
    // W^X-Nachweis zur Laufzeit: die tatsaechlich programmierten PTE-Flags der
    // drei Nutzerregionen werden aus der Prozess-Seitentabelle zurueckgelesen.
    // Die Argumente des Mappers sind eine Absicht, der Eintrag ist ein Beleg.
    {
        use x86_64::structures::paging::PageTableFlags;
        let stack_pages = (user_addr_space.stack_size + 0xFFF) / 0x1000;
        let stack_base = user_addr_space.stack_base - stack_pages * 0x1000;
        let root = x86_64::PhysAddr::new(cr3_first);
        let mut violations = 0u32;
        for (name, base) in [
            ("Code", user_addr_space.code_base),
            ("Daten", user_addr_space.data_base),
            ("Stack", stack_base),
        ] {
            let read = unsafe {
                userspace::page_flags(phys_mem_offset, root, x86_64::VirtAddr::new(base))
            };
            match read {
                Some(flags) => {
                    let write = flags.contains(PageTableFlags::WRITABLE);
                    let execute = !flags.contains(PageTableFlags::NO_EXECUTE);
                    if write && execute {
                        violations += 1;
                    }
                    serial_println!(
                        "ShivaCore: W^X-Nachweis PID=1000 {} @ {:#x}: W={} X={} NX={}",
                        name,
                        base,
                        write,
                        execute,
                        flags.contains(PageTableFlags::NO_EXECUTE)
                    );
                }
                None => serial_println!(
                    "ShivaCore: W^X-Nachweis PID=1000 {} @ {:#x}: nicht abgebildet",
                    name,
                    base
                ),
            }
        }
        serial_println!(
            "ShivaCore: W^X-Nachweis PID=1000: {} Verstoesse (schreibbar und ausfuehrbar)",
            violations
        );
    }
    // Exit-Cleanup-Selbsttest: derselbe zentrale Pfad wie beim echten Exit.
    // Verifiziert Capabilities, IPC-Kanal, Handles und Console-Ownership an
    // einer isolierten PID, ohne einen laufenden Prozess zu beenden.
    {
        let result = interrupts::self_test_cleanup();
        serial_println!(
            "ShivaCore: Exit-Cleanup-Selbsttest: {} Caps {}/{}/{}, Kanal angelegt/Nachricht/entfernt={}/{}/{}, Handles {}/{}/{}, Console claim/reclaim={}/{}",
            if result.passed { "PASS" } else { "FAIL" },
            result.capabilities_before,
            result.capabilities_revoked,
            result.capabilities_after,
            result.channel_created,
            result.message_queued,
            result.channel_removed,
            result.handles_before,
            result.handles_revoked,
            result.handles_after,
            result.console_claimed,
            result.console_reclaimed
        );
    }
    // Zombie-Reaping-Selbsttest: beendet einen synthetischen Prozess und
    // sammelt ihn ein, damit der Pfad eine Laufzeitspur hat.
    {
        let (before, zombies, after) = interrupts::self_test_reap();
        serial_println!(
            "ShivaCore: Zombie-Reaping-Selbsttest: {} Eintraege vorher, {} Zombies, {} nachher",
            before,
            zombies,
            after
        );
    }

    // Audit-Zusammenfassung: Anzahl der Ereignisse und Zustand der Hash-Kette.
    // Ohne diese Zeile waere "Audit aktiv" eine Behauptung.
    {
        let entries = shivacore::security::KERNEL_AUDIT.entries();
        let mut actions: alloc::vec::Vec<&str> = alloc::vec::Vec::new();
        for entry in &entries {
            if !actions.contains(&entry.action.as_str()) {
                actions.push(entry.action.as_str());
            }
        }
        serial_println!(
            "ShivaCore: Audit-Log: {} Ereignisse, Kette {}, letzter Eintrag {} [{}]",
            entries.len(),
            if shivacore::security::audit_chain_intact() {
                "intakt"
            } else {
                "GEBROCHEN"
            },
            entries
                .last()
                .map(|e| e.action.clone())
                .unwrap_or_else(|| alloc::string::String::from("keiner")),
            actions.join(", ")
        );
    }

    let user_pid = ats1000::Pid(1000);
    // Nur die eingebaute Nutzlast setzt RAX/RBX/R12 auf ein bekanntes Muster.
    // Laeuft hier das Programm aus der Ramdisk, waere die SCHED-001-Pruefung
    // dauerhaft im Aufwaermzustand und wuerde nichts beweisen.
    interrupts::expect_register_pattern(1000, source == "eingebaut");
    let user_ctx = userspace::UserContext::new(user_pid, &user_binary, user_addr_space);
    serial_println!(
        "ShivaCore: USER-001 mapped PID={} RIP={:#x} RSP={:#x} (Quelle: {})",
        user_pid.0,
        user_ctx.rip,
        user_ctx.rsp,
        source
    );

    // Second real Ring-3 image. Both processes intentionally share the current
    // kernel page table for this first scheduler gate; the scheduler switches
    // the CPU IRET frame while CR3/address-space switching remains a later gate.
    let user_binary_2 = userspace::UserBinary::from_bytes(
        "ring3-smoke-2",
        alloc::vec![
            0x48, 0xB8, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // RAX=0x2000
            0x48, 0xBB, 0x01, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // RBX=0x2001
            0x49, 0xBC, 0x12, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // R12=0x2012
            0xEB, 0xFE, // loop forever until timer preemption
        ],
        0x0040_1000,
    );
    // Keep the first scheduler gate on the current shared CR3, but allocate
    // a disjoint virtual region for PID 1001. This prevents the second mapping
    // from colliding with PID 1000's code/data/stack pages. Full CR3 switching
    // remains the next isolation gate.
    let user_addr_space_2 = userspace::UserAddressSpace {
        code_base: 0x0140_0000,
        code_size: 0x0010_0000,
        data_base: 0x0150_0000,
        data_size: 0x0010_0000,
        stack_base: 0x07FF_F000,
        stack_size: 0x0001_0000,
        heap_base: 0x0160_0000,
        heap_size: 0x0020_0000,
    };
    let user_binary_2 = userspace::UserBinary {
        entry_point: 0x0140_0000,
        ..user_binary_2
    };
    unsafe {
        let mut process_space = shivacore::addr_space::AddressSpace::create(
            phys_mem_offset,
            &mut frame_allocator,
            &user_addr_space_2.mapped_regions(),
            boot_cr3_frame,
        )
        .expect("ShivaCore: kein Adressraum fuer PID 1001");
        process_space.install();
        process_space
            .map_binary(
                &mut frame_allocator,
                phys_mem_offset,
                &user_binary_2,
                &user_addr_space_2,
            )
            .expect("ShivaCore: second USER-001 user page mapping failed");
        // P1-3B: alle Frames dieses Adressraums anmelden — Wurzel, untere
        // Tabellen und die vom Mapper geholten Nutzerseiten. Angemeldet wird
        // nach dem Abbilden, sonst fehlen die Zwischentabellen, die der Mapper
        // selbst anlegt.
        shivacore::reclaim::RECLAIMER
            .register_tables(shivacore::ats1000::Pid(1001), process_space.all_frames());
        cr3_second = process_space.frame().start_address().as_u64();
    }
    let user_pid_2 = ats1000::Pid(1001);
    let user_ctx_2 = userspace::UserContext::new(user_pid_2, &user_binary_2, user_addr_space_2);

    // Dritter Ring-3-Prozess: holt Tastenereignisse ueber IpcReceive ab.
    //
    // Die eingefrorene ABI hat keinen Pufferzeiger, aber einen 64-Bit-Rueck-
    // gabewert. Ein Tastenereignis passt dort hinein (Scancode in Bits 0..8,
    // Zeichen in Bits 16..24), deshalb braucht der Kanal keinen ABI-Zusatz.
    //
    // Der Cap-Slot ist eine Immediate im Code: die Nummer vergibt die
    // Capability-Tabelle, deshalb wird sie hier erfragt und in den Bytes
    // eingesetzt, nicht hartkodiert.
    //
    // Maschinencode:
    //   48 BF imm64        mov  rdi, <cap-slot>     (Cap fuer den Eingabekanal)
    //   BE 11 00 00 00     mov  esi, 0x11           (IpcReceive)
    //   41 B9 00 00 01 00  mov  r9d, 0x00010000     (ABI 1.0)
    //   48 C7 C2 01 00 00 00  mov rdx, 1            (Kanal-ID des Eingabekanals)
    //   CD 80              int  0x80
    //   EB FC              jmp  zurueck auf int 0x80
    //
    // Mit einem zweiten Ramdisk-Programm (Anmeldefenster) gehoert die Tastatur
    // dem Greeter. Zwei Leser an einem Kanal wuerden sich die Tasten teilen,
    // und das Anmeldefeld saehe nur die Haelfte. Ohne Greeter bleibt der
    // bisherige Pfad: PID 1002 liest, der Kernel legt ein Testereignis ab.
    let greeter_present = ramdisk_second.is_some();
    let input_cap = if greeter_present {
        0
    } else {
        interrupts::grant_input_read(ats1000::Pid(1002))
            .expect("ShivaCore: Leserecht auf den Eingabekanal")
    };
    // P1-3D-Nachweis: ein Tastenereignis auf demselben Weg wie der echte IRQ —
    // ablegen im Geraete-FIFO. Die Pumpe im Tick schiebt es in den Kanal der
    // Registry, PID 1002 holt es per Syscall. Erst hier, nicht frueher: ohne
    // angemeldeten Nutzerkonsument liest der Kernel das FIFO selbst.
    if !greeter_present {
        interrupts::INPUT_QUEUE
            .lock()
            .push(shivacore::input_queue::InputEvent::new(0x1E, Some('a')));
    }
    // ABI 2.0.0: Der Prozess baut einen Argumentblock in seiner Datenseite und
    // uebergibt den Zeiger. Das Abbild der Anweisungen wird hier aufgebaut, und
    // alle Spruenge und der Platz der Capability werden aus der jeweils
    // aktuellen Laenge berechnet. Von Hand gezaehlte Offsets waren zuvor um ein
    // Byte verrutscht; mit dieser Bauart kann das nicht mehr passieren, weil es
    // keinen festen Offset mehr gibt.
    fn store_qword_at(address: u32, value: u32) -> [u8; 12] {
        let a = address.to_le_bytes();
        let v = value.to_le_bytes();
        [
            0x48, 0xC7, 0x04, 0x25, a[0], a[1], a[2], a[3], v[0], v[1], v[2], v[3],
        ]
    }
    fn mov_rdi(value: u64) -> [u8; 10] {
        let v = value.to_le_bytes();
        [0x48, 0xBF, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]]
    }

    const DATA_BASE: u32 = 0x0190_0000;
    // Adresse in der Stackseite des Prozesses: ein Schreibzugriff dorthin
    // beweist, dass Ring 3 seinen Stack benutzen darf.
    const STACK_PROBE: u32 = 0x07FD_FFC0;

    let mut syscall_loop: alloc::vec::Vec<u8> = alloc::vec::Vec::new();
    syscall_loop.extend_from_slice(&store_qword_at(STACK_PROBE, 1));

    // Block: Groesse, Opcode/Flags, Capability, Kanal, arg1, Puffer, Laenge.
    syscall_loop.extend_from_slice(&store_qword_at(DATA_BASE, 56));
    // Ohne Greeter holt diese Schleife Tastenereignisse ab (IpcReceive).
    // Mit Greeter gibt sie die CPU ab (Yield), statt mit einem fremden
    // Cap-Handle abgelehnt zu werden: ein Fehlschlag im Kreis waere nur
    // Rauschen im Audit-Log.
    let third_process_opcode: u32 = if greeter_present { 0x0001 } else { 0x0011 };
    syscall_loop.extend_from_slice(&store_qword_at(DATA_BASE + 8, third_process_opcode));
    let capability_slot = syscall_loop.len() + 2;
    syscall_loop.extend_from_slice(&mov_rdi(0));
    syscall_loop.extend_from_slice(&[0x48, 0x89, 0x3C, 0x25, 0x10, 0x00, 0x90, 0x01]);
    for (offset, value) in [(24u32, 1u32), (32, 0), (40, 0), (48, 0)] {
        syscall_loop.extend_from_slice(&store_qword_at(DATA_BASE + offset, value));
    }

    let loop_entry = syscall_loop.len();
    syscall_loop.extend_from_slice(&mov_rdi(DATA_BASE as u64));
    syscall_loop.extend_from_slice(&[0x48, 0xC7, 0xC6, 0x38, 0x00, 0x00, 0x00]);
    syscall_loop.extend_from_slice(&[0x48, 0xBA, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00]);
    syscall_loop.extend_from_slice(&[0xCD, 0x80]);
    let jump_back = (loop_entry as isize - (syscall_loop.len() as isize + 2)) as i8;
    syscall_loop.extend_from_slice(&[0xEB, jump_back as u8]);
    syscall_loop[capability_slot..capability_slot + 8].copy_from_slice(&input_cap.to_le_bytes());

    let mut user_binary_3 =
        userspace::UserBinary::from_bytes("ring3-input", syscall_loop, 0x0180_0000);
    // Datenseite anfordern: map_user_binary legt sie nur an, wenn Daten da sind.
    user_binary_3.data = alloc::vec![0u8; 64];
    let user_addr_space_3 = userspace::UserAddressSpace {
        code_base: 0x0180_0000,
        code_size: 0x0010_0000,
        data_base: 0x0190_0000,
        data_size: 0x0010_0000,
        stack_base: 0x07FE_0000,
        stack_size: 0x0000_8000,
        heap_base: 0x01A0_0000,
        heap_size: 0x0010_0000,
    };
    unsafe {
        let mut process_space = shivacore::addr_space::AddressSpace::create(
            phys_mem_offset,
            &mut frame_allocator,
            &user_addr_space_3.mapped_regions(),
            boot_cr3_frame,
        )
        .expect("ShivaCore: kein Adressraum fuer PID 1002");
        process_space.install();
        process_space
            .map_binary(
                &mut frame_allocator,
                phys_mem_offset,
                &user_binary_3,
                &user_addr_space_3,
            )
            .expect("ShivaCore: third USER-001 user page mapping failed");
        // P1-3B: alle Frames dieses Adressraums anmelden — Wurzel, untere
        // Tabellen und die vom Mapper geholten Nutzerseiten. Angemeldet wird
        // nach dem Abbilden, sonst fehlen die Zwischentabellen, die der Mapper
        // selbst anlegt.
        shivacore::reclaim::RECLAIMER
            .register_tables(shivacore::ats1000::Pid(1002), process_space.all_frames());
        cr3_third = process_space.frame().start_address().as_u64();
    }
    // Vierter Prozess: das zweite Programm aus dem Verzeichnis. Eigener
    // Adressraum, weil ein gemeinsames Codesegment mit dem Init sonst
    // ueberschrieben wuerde; der Code ist lagerelativ, deshalb darf er wandern.
    let user_ctx_4 = ramdisk_second.map(|binary| {
        let base: u64 = 0x01C0_0000;
        let space = userspace::UserAddressSpace {
            code_base: base,
            code_size: 0x0010_0000,
            data_base: 0x01D0_0000,
            data_size: 0x0010_0000,
            stack_base: 0x07F0_0000,
            stack_size: 0x0000_8000,
            heap_base: 0x01E0_0000,
            heap_size: 0x0010_0000,
        };
        let name = binary.name.clone();
        let mut process_space = unsafe {
            shivacore::addr_space::AddressSpace::create(
                phys_mem_offset,
                &mut frame_allocator,
                &space.mapped_regions(),
                boot_cr3_frame,
            )
        }
        .expect("ShivaCore: kein Adressraum fuer PID 1003");
        // P1-3B: Die Seitentabellen-Frames dieses Prozesses bei der
        // verzoegerten Freigabe anmelden. Angemeldet wird beim Bau des
        // Adressraums, freigegeben erst nach dem Prozessende.
        process_space.install();
        unsafe {
            process_space
                .map_binary(
                    &mut frame_allocator,
                    phys_mem_offset,
                    &binary,
                    &space,
                )
                .expect("ShivaCore: vierter Prozess nicht abbildbar");
        }
        shivacore::reclaim::RECLAIMER.register_tables(
            shivacore::ats1000::Pid(1003),
            process_space.all_frames(),
        );
        cr3_fourth = process_space.frame().start_address().as_u64();
        // Startvertrag fuer das Anmelde-Programm: die beiden Cap-Nummern
        // stehen als zwei Worte am Anfang seines Stapels. Die Nummern vergibt
        // die Capability-Tabelle; der Prozess kann sie nicht erraten, sondern
        // liest sie beim Einstieg. Ohne diesen Vertrag muesste der Kernel
        // Nummern hartkodieren, die er selbst vergibt.
        let console_cap = interrupts::grant_console(ats1000::Pid(1003)).unwrap_or(0);
        let input_cap = interrupts::grant_input_read(ats1000::Pid(1003)).unwrap_or(0);
        let start_rsp = space.stack_base - 16;
        // Der Adressraum dieses Prozesses ist an dieser Stelle aktiv (oben
        // installiert und abgebildet), deshalb ist der Stapel ueber seine
        // virtuelle Adresse erreichbar.
        unsafe {
            let slot = start_rsp as *mut u64;
            core::ptr::write_volatile(slot, console_cap);
            core::ptr::write_volatile(slot.add(1), input_cap);
        }
        // Als Dienst eintragen, BEVOR der Scheduler sichtbar wird: ein Exit
        // vor dem Eintrag waere ein stiller Verlust, und ein Dienst, den der
        // Kernel nicht kennt, verschwindet beim ersten Beenden.
        // Startzustand der Daten hinterlegen, BEVOR der Dienst laeuft: beim
        // Zuruecksetzen wird genau dieses Abbild wiederhergestellt.
        if !crate::services::store_image(
            u64::from(ats1000::Pid(1003).0),
            space.data_base,
            &binary.data,
        ) {
            serial_println!(
                "ShivaCore: Abbild von '{}' nicht hinterlegt ({} Bytes ueber der Grenze) — Beenden setzt die Daten nicht zurueck",
                name,
                binary.data.len()
            );
        }
        crate::services::register(
            u64::from(ats1000::Pid(1003).0),
            &name,
            0x01C0_0000,
            start_rsp,
            space.stack_base - space.stack_size,
            [console_cap, input_cap],
            crate::services::DEFAULT_RESTART_LIMIT,
        );
        let mut context = userspace::UserContext::new(ats1000::Pid(1003), &binary, space);
        context.rsp = start_rsp;
        context.rbp = start_rsp;
        serial_println!(
            "ShivaCore: vierter Prozess PID=1003 aus Ramdisk-Programm '{}' RIP={:#x} Konsole-Cap={} Eingabe-Cap={}",
            name,
            context.rip,
            console_cap,
            input_cap
        );
        context
    });

    let user_pid_3 = ats1000::Pid(1002);
    let user_ctx_3 = userspace::UserContext::new(user_pid_3, &user_binary_3, user_addr_space_3);
    serial_println!(
        "ShivaCore: USER-001 dritter Prozess PID={} RIP={:#x} (Syscall-Schleife)",
        user_pid_3.0,
        user_ctx_3.rip
    );

    // Der Scheduler wird erst unmittelbar vor dem IRETQ global sichtbar.
    // Bis hier koennen Bootdiagnostik, Frame-Reclaim und Audit-Operationen
    // ungestoert laufen. Ein frueh publizierter Scheduler laesst den Timer-IRQ
    // waehrend dieser Kernelarbeit in dieselben globalen Locks/Seriellogik
    // eintreten. Die kurze Publikationsphase bleibt interruptfrei, damit der
    // IRQ nicht waehrend des "scheduler armed"-Logs reentrant wird.
    serial_println!(
        "ShivaCore: Adressraeume je Prozess: PID={} -> {:#x}, PID={} -> {:#x}, PID={} -> {:#x}, PID=1003 -> {:#x}",
        user_pid.0,
        cr3_first,
        user_pid_2.0,
        cr3_second,
        user_pid_3.0,
        cr3_third,
        cr3_fourth
    );
    // Kernel-Arbeit wieder in der Boot-Tabelle erledigen, damit spaetere
    // Abbildungen (Geraete) nicht versehentlich in einer Prozesstabelle landen.
    shivacore::addr_space::restore(boot_cr3_frame, boot_cr3_flags);

    // P1-3B: Der Frame-Allocator geht an die Laufzeit. Ab hier gibt es genau
    // eine Instanz fuer physischen Speicher, die auch die verzoegerte Freigabe
    // benutzt (try_lock im Tick, kein Blockieren).
    {
        let mut slot = crate::memory::FRAME_ALLOCATOR.lock();
        *slot = Some(frame_allocator);
    }

    // Aufbauender Weg: den Bootbezug veroeffentlichen (Speicherabstand und
    // Kernel-Wurzel), damit ein spaeterer Prozessstart denselben Weg benutzen
    // kann wie der Bootpfad. Danach baut der Selbsttest einen Adressraum ueber
    // genau diese Funktion und gibt ihn wieder frei — ein Bau ohne Start.
    spawn_build::publish_boot_reference(
        phys_mem_offset_raw,
        boot_cr3_frame.start_address().as_u64(),
    );
    {
        let probe_slot = 0u64;
        let layout = shivacore::spawn::layout_for_slot(probe_slot).expect("Platz 0 muss es geben");
        let binary = userspace::UserBinary::from_bytes(
            "aufbau-selbsttest",
            alloc::vec![0xF4],
            layout.code_base,
        );
        match spawn_build::build_space(probe_slot, &binary, 0x0C21) {
            Ok(built) => {
                // Der Raum wird nicht gestartet: seine Frames gehen zurueck.
                shivacore::reclaim::RECLAIMER.queue_process(shivacore::ats1000::Pid(0x0C21));
                let freed = {
                    let mut slot = crate::memory::FRAME_ALLOCATOR.lock();
                    match slot.as_mut() {
                        Some(allocator) => shivacore::reclaim::RECLAIMER
                            .drain_with(|frame| allocator.deallocate_frame(frame)),
                        None => 0,
                    }
                };
                serial_println!(
                    "ShivaCore: Aufbauender Weg: Adressraum gebaut (Platz={}, Wurzel={:#x}, {} Frames), {} Frames wieder freigegeben",
                    probe_slot,
                    built.cr3,
                    built.frames,
                    freed
                );
            }
            Err(error) => serial_println!("ShivaCore: Aufbauender Weg: nicht gebaut ({:?})", error),
        }
    }
    // Selbsttest der Seitentabellen-Frame-Freigabe: zwei echte Frames holen,
    // als Adressraum eines synthetischen Prozesses anmelden, einsammeln und die
    // Freiliste pruefen. Freigegeben wird nur, was vorher aus demselben
    // Allocator kam.
    {
        use shivacore::ats1000::Pid as KernelPid;
        use x86_64::structures::paging::FrameAllocator;
        let probe_pid = KernelPid(0x0C20);
        let (first, second) = {
            let mut slot = crate::memory::FRAME_ALLOCATOR.lock();
            let allocator = slot
                .as_mut()
                .expect("Frame-Allocator muss installiert sein");
            (allocator.allocate_frame(), allocator.allocate_frame())
        };
        match (first, second) {
            (Some(first), Some(second)) => {
                shivacore::reclaim::RECLAIMER
                    .register_tables(probe_pid, alloc::vec![first, second]);
                let queued = shivacore::reclaim::RECLAIMER.queue_process(probe_pid);
                let freed = {
                    let mut slot = crate::memory::FRAME_ALLOCATOR.lock();
                    match slot.as_mut() {
                        Some(allocator) => shivacore::reclaim::RECLAIMER
                            .drain_with(|frame| allocator.deallocate_frame(frame)),
                        None => 0,
                    }
                };
                let (free_list, double_free, reused, total) = {
                    let mut slot = crate::memory::FRAME_ALLOCATOR.lock();
                    let allocator = slot.as_mut().expect("Frame-Allocator");
                    // Doppelfreigabe muss abgewiesen werden.
                    let blocked_before = allocator.double_free_blocked();
                    let _ = allocator.deallocate_frame(first);
                    let blocked = allocator.double_free_blocked() - blocked_before;
                    // Und die Freiliste muss wieder vergeben: der zurueckgegebene
                    // Frame kommt aus dem Vorrat, den wir gerade freigegeben haben.
                    let reused = allocator
                        .allocate_frame()
                        .map(|frame| frame == first || frame == second)
                        .unwrap_or(false);
                    (
                        allocator.free_list_len(),
                        blocked,
                        reused,
                        allocator.freed_total(),
                    )
                };
                serial_println!(
                    "ShivaCore: Frame-Freigabe-Selbsttest: {} angemeldet, {} freigegeben, Freiliste={}, Wiederbenutzung={}, Doppelfreigabe abgewiesen={}, freigegeben gesamt={}",
                    queued,
                    freed,
                    free_list,
                    reused,
                    double_free,
                    total
                );
            }
            _ => serial_println!(
                "ShivaCore: Frame-Freigabe-Selbsttest: kein Frame verfuegbar (uebersprungen)"
            ),
        }
    }
    {
        let entries = shivacore::security::KERNEL_AUDIT.entries();
        let mut actions: alloc::vec::Vec<&str> = alloc::vec::Vec::new();
        for entry in &entries {
            if entry.action.starts_with("memory.") && !actions.contains(&entry.action.as_str()) {
                actions.push(entry.action.as_str());
            }
        }
        serial_println!(
            "ShivaCore: Audit-Log nach Frame-Freigabe: {} Ereignisse, Kette {}, memory-Eintraege [{}]",
            entries.len(),
            if shivacore::security::audit_chain_intact() {
                "intakt"
            } else {
                "GEBROCHEN"
            },
            actions.join(", ")
        );
    }

    serial_println!(
        "ShivaCore: USER-001 entering PID={} with timer preemption target PID={}",
        user_pid.0,
        user_pid_2.0
    );
    // IF bleibt bis zum IRETQ deaktiviert: `without_interrupts` wuerde
    // beim Verlassen der Closure IF wiederherstellen und damit ein Timer-IRQ
    // nach Scheduler-Publikation, aber vor CR3-Installation/Ring-3-Einstieg
    // erlauben. Das User-RFLAGS (0x202, IF=1) aktiviert Interrupts atomar
    // durch den anschliessenden IRETQ-Frame.
    x86_64::instructions::interrupts::disable();
    interrupts::init_user_scheduler(
        &user_ctx,
        &user_ctx_2,
        &user_ctx_3,
        user_ctx_4.as_ref(),
        (user_pid, cr3_first),
        (user_pid_2, cr3_second),
        (user_pid_3, cr3_third),
        (ats1000::Pid(1003), cr3_fourth),
    );
    // Der erste Sprung nach Ring 3 passiert ohne Kontextwechsel davor: die
    // Tabelle von PID 1000 muss hier ausdruecklich gesetzt werden.
    shivacore::addr_space::install_raw(cr3_first);
    unsafe { userspace::enter_ring3(&user_ctx) }

    serial_println!("{}", kernel_state.boot_log());
    serial_println!("ShivaCore: kernel init chain connected to kernel_main.");

    serial_println!("ShivaCore: K-Sprint 2 abgeschlossen. Uebergabe an Idle-Loop.");

    loop {
        x86_64::instructions::hlt();
    }
}

/// Validate firmware-provided ACPI data before any ACPI address is used by a driver.
/// Every read is bounded by a physical-memory region reported in BootInfo; the
/// accepted table size is capped to avoid unbounded firmware-controlled reads.
fn validate_acpi_boot_tables(
    boot_info: &BootInfo,
    physical_memory_offset: u64,
) -> Result<(usize, Option<shivacore::madt::MadtSummary>, Option<u64>), &'static str> {
    let physical_memory = crate::acpi_memory::AcpiPhysicalMemory::new(
        physical_memory_offset,
        &boot_info.memory_regions,
    )
    .map_err(|_| "invalid ACPI physical-memory direct-map configuration")?;
    const RSDP_V1_LEN: usize = 20;
    const RSDP_V2_MIN_LEN: usize = 36;
    const MAX_RSDP_LEN: usize = 4096;
    const SDT_HEADER_LEN: usize = 36;
    const MAX_SDT_LEN: usize = 1024 * 1024;

    let rsdp_address = boot_info
        .rsdp_addr
        .into_option()
        .ok_or("bootloader did not provide an RSDP address")?;
    let rsdp_v1 = physical_memory
        .read(rsdp_address, RSDP_V1_LEN)
        .map_err(|_| "RSDP physical read rejected")?;
    if &rsdp_v1[0..8] != b"RSD PTR " {
        return Err("invalid RSDP signature");
    }
    if !acpi_checksum_valid(rsdp_v1) {
        return Err("invalid RSDP v1 checksum");
    }

    let revision = rsdp_v1[15];
    let (root_address, root_signature) = if revision >= 2 {
        let prefix = physical_memory
            .read(rsdp_address, RSDP_V2_MIN_LEN)
            .map_err(|_| "RSDP v2 prefix read rejected")?;
        let rsdp_length =
            u32::from_le_bytes([prefix[20], prefix[21], prefix[22], prefix[23]]) as usize;
        if !(RSDP_V2_MIN_LEN..=MAX_RSDP_LEN).contains(&rsdp_length) {
            return Err("RSDP extended length is outside supported bounds");
        }
        let extended = physical_memory
            .read(rsdp_address, rsdp_length)
            .map_err(|_| "RSDP v2 read rejected")?;
        if !acpi_checksum_valid(extended) {
            return Err("invalid RSDP extended checksum");
        }
        let xsdt = u64::from_le_bytes([
            extended[24],
            extended[25],
            extended[26],
            extended[27],
            extended[28],
            extended[29],
            extended[30],
            extended[31],
        ]);
        if xsdt != 0 {
            (xsdt, b"XSDT")
        } else {
            let rsdt =
                u32::from_le_bytes([extended[16], extended[17], extended[18], extended[19]]) as u64;
            (rsdt, b"RSDT")
        }
    } else {
        let rsdt = u32::from_le_bytes([rsdp_v1[16], rsdp_v1[17], rsdp_v1[18], rsdp_v1[19]]) as u64;
        (rsdt, b"RSDT")
    };

    if root_address == 0 {
        return Err("RSDP contains a null root-table address");
    }
    let root_header = physical_memory
        .read(root_address, SDT_HEADER_LEN)
        .map_err(|_| "ACPI root header read rejected")?;
    if &root_header[0..4] != root_signature {
        return Err("root-table signature does not match RSDP revision");
    }
    let root_length = sdt_length(root_header, MAX_SDT_LEN)?;
    let root_table = physical_memory
        .read(root_address, root_length)
        .map_err(|_| "ACPI root table read rejected")?;
    if !acpi_checksum_valid(root_table) {
        return Err("root-table checksum invalid");
    }

    let entry_size = if root_signature == b"XSDT" { 8 } else { 4 };
    if (root_length - SDT_HEADER_LEN) % entry_size != 0 {
        return Err("root-table entries are misaligned");
    }

    let entry_count = (root_length - SDT_HEADER_LEN) / entry_size;
    if entry_count == 0 {
        return Err("root table contains no ACPI table entries");
    }
    let mut validated = 1usize; // RSDT/XSDT
    let mut madt = None;
    let mut hpet = None;
    for entry in root_table[SDT_HEADER_LEN..root_length].chunks_exact(entry_size) {
        let address = if entry_size == 8 {
            u64::from_le_bytes([
                entry[0], entry[1], entry[2], entry[3], entry[4], entry[5], entry[6], entry[7],
            ])
        } else {
            u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]) as u64
        };
        if address == 0 {
            return Err("root table contains a null child-table address");
        }
        let header = physical_memory
            .read(address, SDT_HEADER_LEN)
            .map_err(|_| "ACPI child header read rejected")?;
        let length = sdt_length(header, MAX_SDT_LEN)?;
        let table = physical_memory
            .read(address, length)
            .map_err(|_| "ACPI child table read rejected")?;
        if !acpi_checksum_valid(table) {
            return Err("referenced ACPI table checksum invalid");
        }
        if table.len() >= 4 && table[0..4] == shivacore::madt::MADT_SIGNATURE {
            let summary =
                shivacore::madt::summarize(table).map_err(|_| "MADT entries are malformed")?;
            madt = Some(summary);
        }
        if table.len() >= 4 && table[0..4] == shivacore::acpi_devices::HPET_SIGNATURE {
            hpet = Some(
                shivacore::acpi_devices::hpet_address(table)
                    .map_err(|_| "HPET address structure is malformed")?,
            );
        }
        validated = validated
            .checked_add(1)
            .ok_or("ACPI table count overflow")?;
    }
    Ok((validated, madt, hpet))
}

fn sdt_length(header: &[u8], maximum: usize) -> Result<usize, &'static str> {
    if header.len() < 8 {
        return Err("truncated ACPI table header");
    }
    let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if !(36..=maximum).contains(&length) {
        return Err("ACPI table length is outside supported bounds");
    }
    Ok(length)
}

fn acpi_checksum_valid(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) == 0
}

#[alloc_error_handler]
fn alloc_error_handler(layout: core::alloc::Layout) -> ! {
    panic!("Allokation fehlgeschlagen: {:?}", layout)
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    use core::sync::atomic::{AtomicBool, Ordering};
    // Ein Panic im Panic-Handler wuerde sonst endlos rekursiv laufen.
    static IN_PANIC: AtomicBool = AtomicBool::new(false);
    if !IN_PANIC.swap(true, Ordering::SeqCst) {
        serial_println!("ShivaCore: KERNEL PANIC -- {}", info);
        // Auch ein Panic gehoert in die Audit-Kette, nicht nur auf die
        // serielle Konsole. Der Eintrag ist der letzte vor dem Halt.
        let message = alloc::format!("{}", info);
        shivacore::security::record(
            "kernel",
            "kernel.panic",
            &message,
            shivacore::security::AuditResult::Error,
        );
        serial_println!(
            "ShivaCore: Panic-Audit: {} Ereignisse, Kette {}, letzter Eintrag {}",
            shivacore::security::recorded_events(),
            if shivacore::security::audit_chain_intact() {
                "intakt"
            } else {
                "GEBROCHEN"
            },
            shivacore::security::KERNEL_AUDIT
                .entries()
                .last()
                .map(|e| e.action.clone())
                .unwrap_or_else(|| alloc::string::String::from("keiner"))
        );
    }
    loop {
        x86_64::instructions::hlt();
    }
}

/// Mappt ein MMIO-Fenster (LAPIC oder IOAPIC) als Geraetespeicher.
/// Eine 4-KiB-Seite deckt LAPIC (bis 0x3F0) wie IOAPIC (bis 0x10) ab.
/// Liest den PIT-Kanal 0 (latch, dann LSB/MSB). Der Zaehler laeuft rueckwaerts
/// und wird bei 0 mit dem Divisor neu geladen.
fn pit_read_counter() -> u16 {
    use x86_64::instructions::port::Port;
    unsafe {
        let mut command: Port<u8> = Port::new(0x43);
        let mut channel0: Port<u8> = Port::new(0x40);
        command.write(0x00); // Kanal 0 festhalten
        let low = channel0.read() as u16;
        let high = channel0.read() as u16;
        (high << 8) | low
    }
}

/// Kalibriert den TSC gegen den PIT. Der PIT laeuft mit der in `init_pics`
/// programmierten Frequenz; damit wird der TSC zu einer absoluten Zeitbasis,
/// die unabhaengig von der Interrupt-Zustellung ist.
fn format_hex(value: u8) -> alloc::string::String {
    alloc::format!("0x{:X}", value)
}

fn calibrate_tsc(periods: u32) -> Option<u64> {
    const PIT_HZ: u64 = 100;
    let mut previous = pit_read_counter();
    let start = unsafe { core::arch::x86_64::_rdtsc() };
    let mut seen = 0u32;
    let mut guard: u64 = 0;
    while seen < periods {
        let current = pit_read_counter();
        // Rueckwaertslaufender Zaehler: ein Sprung nach oben ist ein Neuladen.
        if current > previous && current - previous > 1000 {
            seen += 1;
        }
        previous = current;
        guard += 1;
        if guard > 200_000_000 {
            return None;
        }
    }
    let end = unsafe { core::arch::x86_64::_rdtsc() };
    let elapsed = end.saturating_sub(start);
    let periods = u64::from(periods);
    // TSC pro Sekunde = elapsed / (periods / PIT_HZ)
    Some(elapsed.saturating_mul(PIT_HZ) / periods)
}

/// Misst, wie viele Ticks pro Sekunde tatsaechlich zugestellt werden.
/// `tsc_per_second` stammt aus der PIT-Kalibrierung.
fn measure_tick_rate(target: u64, tsc_per_second: u64) -> Option<u64> {
    let (delta, _) = measure_ticks(target)?;
    if delta == 0 {
        return None;
    }
    Some(target.saturating_mul(tsc_per_second) / delta)
}

/// Misst den TSC-Abstand fuer eine feste Zahl zugestellter Timer-Ticks.
/// Ohne bekannte TSC-Frequenz ist nur der Vergleich zweier Wege aussagekraeftig.
fn measure_ticks(target: u64) -> Option<(u64, u64)> {
    use core::sync::atomic::Ordering;

    // Erst an einer Tick-Flanke ausrichten. Ohne diesen Schritt enthaelt das
    // gemessene Intervall bis zu eine volle Periode Wartezeit auf den ersten
    // Tick und die Rate wird systematisch zu niedrig geschaetzt (bei 20 Ticks
    // bis zu 5 Prozent).
    let mut seen = crate::interrupts::TIMER_TICKS.load(Ordering::Acquire);
    let mut guard: u64 = 0;
    while crate::interrupts::TIMER_TICKS.load(Ordering::Acquire) == seen {
        guard += 1;
        if guard > 50_000_000_000 {
            return None;
        }
        core::hint::spin_loop();
    }
    seen = crate::interrupts::TIMER_TICKS.load(Ordering::Acquire);
    let mono_start = shivacore::syscall::monotonic_ticks();
    let start = unsafe { core::arch::x86_64::_rdtsc() };
    while crate::interrupts::TIMER_TICKS.load(Ordering::Acquire) < seen + target {
        guard += 1;
        if guard > 50_000_000_000 {
            serial_println!(
                "ShivaCore: Tick-Messung: Schranke erreicht, nur {} von {} Ticks (Spins={})",
                crate::interrupts::TIMER_TICKS.load(Ordering::Acquire) - seen,
                target,
                guard
            );
            return None;
        }
        core::hint::spin_loop();
    }
    let end = unsafe { core::arch::x86_64::_rdtsc() };
    let mono_end = shivacore::syscall::monotonic_ticks();
    Some((end.saturating_sub(start), mono_end.wrapping_sub(mono_start)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MmioPteState {
    physical_page_base: u64,
    writable: bool,
    no_execute: bool,
    pat_index: u8,
    leaf_level: u8,
}

/// Error encountered while inspecting or validating an x86-64 MMIO PTE path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioPteError {
    /// A page-table address or hierarchy level is invalid.
    InvalidTableAddress,
    /// A traversed entry is not present.
    NonPresentEntry { level: u8, raw: u64 },
    /// The mapped physical page differs from the expected MMIO page.
    PhysicalFrameMismatch { expected: u64, actual: u64 },
    /// Effective page permissions do not allow writes.
    NotWritable,
    /// The effective page permissions allow instruction execution.
    Executable,
    /// The PAT selector is not supported by the current backend.
    UnsupportedPatIndex { index: u8 },
    /// A 2-MiB or 1-GiB leaf is unsupported by the 4-KiB MMIO backend.
    UnsupportedHugePage { level: u8 },
    /// A page-table entry already exists without ownership from this mapper.
    ExistingMapping,
}

/// leaf_level: 1 = 1-GiB, 2 = 2-MiB, 3 = 4-KiB.
/// Effective WRITABLE is the AND of all levels; effective NX is their OR.
fn decode_mmio_pte_path(
    entries: [u64; 4],
    leaf_level: u8,
    virtual_address: u64,
) -> Result<MmioPteState, MmioPteError> {
    const PRESENT: u64 = 1;
    const WRITABLE: u64 = 1 << 1;
    const PWT: u64 = 1 << 3;
    const PCD: u64 = 1 << 4;
    const PAT_4K: u64 = 1 << 7;
    const PAT_HUGE: u64 = 1 << 12;
    const NX: u64 = 1 << 63;
    const ADDRESS_4K: u64 = 0x000F_FFFF_FFFF_F000;
    const ADDRESS_2M: u64 = 0x000F_FFFF_FFE0_0000;
    const ADDRESS_1G: u64 = 0x000F_FFFF_C000_0000;

    if !(1..=3).contains(&leaf_level) {
        return Err(MmioPteError::InvalidTableAddress);
    }
    let mut writable = true;
    let mut no_execute = false;
    for level in 0..=usize::from(leaf_level) {
        let entry = entries[level];
        if entry & PRESENT == 0 {
            return Err(MmioPteError::NonPresentEntry {
                level: level as u8,
                raw: entry,
            });
        }
        writable &= entry & WRITABLE != 0;
        no_execute |= entry & NX != 0;
    }
    let leaf = entries[usize::from(leaf_level)];
    let (physical_address, pat_bit) = match leaf_level {
        1 => (
            (leaf & ADDRESS_1G) | (virtual_address & ((1u64 << 30) - 1)),
            PAT_HUGE,
        ),
        2 => (
            (leaf & ADDRESS_2M) | (virtual_address & ((1u64 << 21) - 1)),
            PAT_HUGE,
        ),
        3 => (leaf & ADDRESS_4K, PAT_4K),
        _ => unreachable!(),
    };
    let pat_index = (((leaf & pat_bit != 0) as u8) << 2)
        | (((leaf & PCD != 0) as u8) << 1)
        | ((leaf & PWT != 0) as u8);
    Ok(MmioPteState {
        physical_page_base: physical_address & !0xfff,
        writable,
        no_execute,
        pat_index,
        leaf_level,
    })
}

/// Reads the active CR3 hierarchy. TranslateResult::flags in x86_64 0.15.5
/// contains leaf flags only; parent restrictions must be combined separately.
unsafe fn inspect_mmio_pte(
    physical_memory_offset: x86_64::VirtAddr,
    page_table_root: u64,
    virtual_address: u64,
) -> Result<Option<MmioPteState>, MmioPteError> {
    use core::ptr::read_volatile;
    use x86_64::VirtAddr;

    const PRESENT: u64 = 1;
    const HUGE_PAGE: u64 = 1 << 7;
    const ADDRESS_MASK: u64 = 0x000F_FFFF_FFFF_F000;
    let indices = [
        ((virtual_address >> 39) & 0x1ff) as usize,
        ((virtual_address >> 30) & 0x1ff) as usize,
        ((virtual_address >> 21) & 0x1ff) as usize,
        ((virtual_address >> 12) & 0x1ff) as usize,
    ];
    let mut table_physical = page_table_root;
    let mut entries = [0u64; 4];

    for level in 0..4 {
        let table_virtual_raw = physical_memory_offset
            .as_u64()
            .checked_add(table_physical)
            .ok_or(MmioPteError::InvalidTableAddress)?;
        let table_virtual =
            VirtAddr::try_new(table_virtual_raw).map_err(|_| MmioPteError::InvalidTableAddress)?;
        let entry_pointer = unsafe { (table_virtual.as_u64() as *const u64).add(indices[level]) };
        let entry = unsafe { read_volatile(entry_pointer) };
        if entry == 0 {
            return Ok(None);
        }
        if entry & PRESENT == 0 {
            return Err(MmioPteError::NonPresentEntry {
                level: level as u8,
                raw: entry,
            });
        }
        entries[level] = entry;
        if level == 0 && entry & HUGE_PAGE != 0 {
            return Err(MmioPteError::InvalidTableAddress);
        }
        let huge_leaf = (level == 1 || level == 2) && entry & HUGE_PAGE != 0;
        if huge_leaf || level == 3 {
            return decode_mmio_pte_path(entries, level as u8, virtual_address).map(Some);
        }
        table_physical = entry & ADDRESS_MASK;
        if table_physical == 0 {
            return Err(MmioPteError::InvalidTableAddress);
        }
    }
    Err(MmioPteError::InvalidTableAddress)
}

/// The active MMIO backend requires PAT index 3, validated as UC at boot.
fn validate_existing_mmio_page(
    state: MmioPteState,
    expected_page_base: u64,
) -> Result<(), MmioPteError> {
    if state.leaf_level != 3 {
        return Err(MmioPteError::UnsupportedHugePage {
            level: state.leaf_level,
        });
    }
    if state.physical_page_base != expected_page_base {
        return Err(MmioPteError::PhysicalFrameMismatch {
            expected: expected_page_base,
            actual: state.physical_page_base,
        });
    }
    if !state.writable {
        return Err(MmioPteError::NotWritable);
    }
    if !state.no_execute {
        return Err(MmioPteError::Executable);
    }
    if state.pat_index != globus_devices::mmio::MMIO_UC_PAT_INDEX {
        return Err(MmioPteError::UnsupportedPatIndex {
            index: state.pat_index,
        });
    }
    Ok(())
}

/// Uses the same 4-KiB-only validation for mapping and unmapping.
fn validate_mmio_unmap_page(
    state: MmioPteState,
    expected_page_base: u64,
) -> Result<(), MmioPteError> {
    validate_existing_mmio_page(state, expected_page_base)
}

/// The current backend never adopts a PTE it did not install itself.
/// Shared mappings require explicit per-page provenance, which is not yet
/// represented by the canonical registry; therefore every pre-existing leaf
/// is rejected before the registry or page tables are mutated.
fn validate_mmio_map_target(
    existing: Option<MmioPteState>,
    expected_page_base: u64,
) -> Result<(), MmioPteError> {
    if let Some(state) = existing {
        validate_existing_mmio_page(state, expected_page_base)?;
        return Err(MmioPteError::ExistingMapping);
    }
    Ok(())
}

/// Current page-table backend supports local invalidation only. Both mapping
/// and unmapping are restricted to a single online CPU until an acknowledged
/// cross-CPU TLB shootdown protocol is wired into the address-space lifecycle.
fn validate_mmio_cpu_topology(online_cpus: usize) -> Result<(), usize> {
    if online_cpus == 1 {
        Ok(())
    } else {
        Err(online_cpus)
    }
}

/// Failure returned by the fail-closed MMIO unmap backend.
#[derive(Debug)]
pub enum MmioUnmapError {
    /// Registry lifecycle transition failed.
    Registry(globus_devices::mmio_registry::MmioRegistryError),
    /// The page-table entry failed validation.
    Pte {
        page_base: u64,
        source: MmioPteError,
    },
    /// A page in the reserved unmap plan has no mapping.
    MissingMapping { page_base: u64 },
    /// The page-table mapper refused to remove a preflighted page.
    MapperUnmapFailed { page_base: u64 },
    /// The removed frame did not match the identity-mapped MMIO page.
    RemovedFrameMismatch { page_base: u64, actual: u64 },
    /// Safe local TLB invalidation is insufficient while multiple CPUs are active.
    TlbShootdownUnavailable { online_cpus: usize },
}

/// Removes only fully preflighted 4-KiB MMIO leaves.
///
/// This backend currently requires a single active CPU because no cross-CPU
/// TLB shootdown protocol is implemented. The registry lock is held only inside
/// its short metadata methods. If a
/// failure occurs after the first PTE removal, the reservation is deliberately
/// left active (quarantined): restoring registry availability would expose a
/// partially unmapped window to new users. Device frames returned by unmap are
/// intentionally discarded and are never passed to the RAM frame allocator.
pub fn unmap_mmio_mapping(
    registry: &globus_devices::mmio_registry::SynchronizedMmioMappingRegistry,
    handle: globus_devices::mmio_registry::MmioMappingHandle,
    mapper: &mut x86_64::structures::paging::mapper::OffsetPageTable,
    physical_memory_offset: x86_64::VirtAddr,
    page_table_root: u64,
) -> Result<globus_devices::mmio_registry::MmioUnmapPlan, MmioUnmapError> {
    use globus_devices::mmio_registry::MmioUnmapReservation;
    use x86_64::VirtAddr;
    use x86_64::structures::paging::{Mapper, Size4KiB, page::Page};

    validate_mmio_cpu_topology(crate::interrupts::online_cpus())
        .map_err(|online_cpus| MmioUnmapError::TlbShootdownUnavailable { online_cpus })?;

    let reservation: MmioUnmapReservation = registry
        .reserve_unmap(handle)
        .map_err(MmioUnmapError::Registry)?;

    // Phase 1: inspect every page before the first page-table mutation.
    for &page_base in reservation.pages() {
        let inspected =
            unsafe { inspect_mmio_pte(physical_memory_offset, page_table_root, page_base) }
                .map_err(|source| MmioUnmapError::Pte { page_base, source });
        let state = match inspected {
            Ok(Some(state)) => state,
            Ok(None) => {
                let _ = registry.abort_unmap(reservation.clone());
                return Err(MmioUnmapError::MissingMapping { page_base });
            }
            Err(error) => {
                let _ = registry.abort_unmap(reservation.clone());
                return Err(error);
            }
        };
        if let Err(source) = validate_mmio_unmap_page(state, page_base) {
            let _ = registry.abort_unmap(reservation.clone());
            return Err(MmioUnmapError::Pte { page_base, source });
        }
    }

    // Phase 2: remove each validated 4-KiB leaf and invalidate its translation.
    // Any failure now leaves the registry reservation active by design.
    for &page_base in reservation.pages() {
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(page_base));
        let (frame, flush) = match mapper.unmap(page) {
            Ok(result) => result,
            Err(_) => {
                registry
                    .quarantine_unmap(reservation.clone())
                    .map_err(MmioUnmapError::Registry)?;
                return Err(MmioUnmapError::MapperUnmapFailed { page_base });
            }
        };
        flush.flush();
        let actual = frame.start_address().as_u64();
        if actual != page_base {
            registry
                .quarantine_unmap(reservation.clone())
                .map_err(MmioUnmapError::Registry)?;
            return Err(MmioUnmapError::RemovedFrameMismatch { page_base, actual });
        }
    }

    // Commit only after every PTE is gone and every corresponding TLB entry
    // has been invalidated. No returned device frame is deallocated.
    match registry.complete_unmap(reservation.clone()) {
        Ok(plan) => Ok(plan),
        Err(error) => {
            registry
                .quarantine_unmap(reservation)
                .map_err(MmioUnmapError::Registry)?;
            Err(MmioUnmapError::Registry(error))
        }
    }
}

/// Reads a model-specific register from the current CPU.
///
/// # Safety
/// Caller must execute at CPL0 on a CPU that advertises the corresponding MSR.
unsafe fn read_msr(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    unsafe {
        core::arch::asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    (u64::from(high) << 32) | u64::from(low)
}

/// Validates active PAT and programmed MTRR memory-type encodings, then
/// returns PTE bits selecting PAT entry 3 (UC).
fn validate_mmio_cache_configuration() -> x86_64::structures::paging::PageTableFlags {
    use globus_devices::mmio::{
        MMIO_UC_PTE_BITS, MmioCachePolicy, is_valid_mtrr_type, pat_selector_for_policy,
        validate_mtrr_default_type, validate_mtrr_type_register,
    };
    use x86_64::structures::paging::PageTableFlags;

    let features = unsafe { core::arch::x86_64::__cpuid(1) };
    const PAT: u32 = 1 << 16;
    const MTRR: u32 = 1 << 12;
    if features.edx & PAT == 0 || features.edx & MTRR == 0 {
        panic!("ShivaCore: CPU lacks required PAT/MTRR support for device MMIO");
    }

    let pat = unsafe { read_msr(0x277) }; // IA32_PAT
    let selector = pat_selector_for_policy(pat, MmioCachePolicy::Uncacheable)
        .unwrap_or_else(|error| panic!("ShivaCore: unsupported IA32_PAT layout: {:?}", error));
    assert_eq!(selector, globus_devices::mmio::MMIO_UC_PAT_INDEX);

    let mtrr_cap = unsafe { read_msr(0x0fe) }; // IA32_MTRRCAP
    let mtrr_default = unsafe { read_msr(0x2ff) }; // IA32_MTRR_DEF_TYPE
    validate_mtrr_default_type(mtrr_default)
        .unwrap_or_else(|error| panic!("ShivaCore: invalid IA32_MTRR_DEF_TYPE: {:?}", error));

    let variable_count = (mtrr_cap & 0xff) as u32;
    for index in 0..variable_count {
        let base_msr = 0x200 + index * 2;
        let mask_msr = base_msr + 1;
        let base = unsafe { read_msr(base_msr) };
        let mask = unsafe { read_msr(mask_msr) };
        if mask & (1 << 11) != 0 {
            let memory_type = (base & 0xff) as u8;
            if !is_valid_mtrr_type(memory_type) {
                panic!(
                    "ShivaCore: invalid variable MTRR type in pair {}: {}",
                    index, memory_type
                );
            }
        }
    }

    const FIXED_MTRRS: [u32; 11] = [
        0x250, 0x258, 0x259, 0x268, 0x269, 0x26a, 0x26b, 0x26c, 0x26d, 0x26e, 0x26f,
    ];
    let mtrr_enabled = mtrr_default & (1 << 11) != 0;
    let fixed_supported = mtrr_cap & (1 << 8) != 0;
    let fixed_enabled = mtrr_default & (1 << 10) != 0;
    if mtrr_enabled && fixed_supported && fixed_enabled {
        for msr in FIXED_MTRRS {
            let value = unsafe { read_msr(msr) };
            validate_mtrr_type_register(value).unwrap_or_else(|error| {
                panic!("ShivaCore: invalid fixed MTRR {:#x}: {:?}", msr, error)
            });
        }
    }

    // PAT UC has precedence over every valid MTRR type. WC remains disabled:
    // it requires per-range MTRR compatibility analysis.
    PageTableFlags::from_bits_truncate(MMIO_UC_PTE_BITS)
}

/// Maps an identity-based MMIO range. Existing PTEs are rejected because the
/// current registry does not yet carry per-page ownership/provenance metadata.
struct MappedMmioWindow {
    address: x86_64::VirtAddr,
    handle: globus_devices::mmio_registry::MmioMappingHandle,
    size: u64,
}

/// A failed MMIO map transaction. A quarantined registry entry must remain
/// unavailable until a separate recovery path proves the page-table state.
#[derive(Debug)]
struct MmioMapError {
    reason: alloc::string::String,
    rollback_error: Option<alloc::string::String>,
    quarantined: bool,
}

impl MmioMapError {
    fn preflight(reason: alloc::string::String) -> Self {
        Self {
            reason,
            rollback_error: None,
            quarantined: false,
        }
    }
}

/// Physical-address validation failures for the x86-64 identity MMIO mapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MmioPhysicalAddressError {
    UnsupportedAddressWidth(u8),
    EmptyRange,
    AddressOverflow,
    OutsidePhysicalAddressWidth { address: u64, bits: u8 },
    NonCanonicalIdentityAddress(u64),
}

/// Reads MAXPHYADDR from CPUID. Extended leaf 0x80000008 is mandatory for
/// this backend; silently assuming 52 bits would accept addresses the CPU may
/// not implement.
fn max_physical_address_bits() -> Result<u8, MmioPhysicalAddressError> {
    let maximum = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) }.eax;
    if maximum < 0x8000_0008 {
        return Err(MmioPhysicalAddressError::UnsupportedAddressWidth(0));
    }
    let bits = (unsafe { core::arch::x86_64::__cpuid(0x8000_0008) }.eax & 0xff) as u8;
    if !(32..=52).contains(&bits) {
        return Err(MmioPhysicalAddressError::UnsupportedAddressWidth(bits));
    }
    Ok(bits)
}

/// Validates the complete physical range and both ends of its identity-mapped
/// virtual range before constructing PhysAddr/VirtAddr or touching page tables.
fn validate_mmio_identity_range(
    base: u64,
    size: u64,
    physical_address_bits: u8,
) -> Result<(), MmioPhysicalAddressError> {
    if size == 0 {
        return Err(MmioPhysicalAddressError::EmptyRange);
    }
    if !(32..=52).contains(&physical_address_bits) {
        return Err(MmioPhysicalAddressError::UnsupportedAddressWidth(
            physical_address_bits,
        ));
    }
    let end = base
        .checked_add(size)
        .ok_or(MmioPhysicalAddressError::AddressOverflow)?;
    let physical_limit = 1u64 << physical_address_bits;
    if base >= physical_limit {
        return Err(MmioPhysicalAddressError::OutsidePhysicalAddressWidth {
            address: base,
            bits: physical_address_bits,
        });
    }
    if end > physical_limit {
        return Err(MmioPhysicalAddressError::OutsidePhysicalAddressWidth {
            address: end - 1,
            bits: physical_address_bits,
        });
    }
    for address in [base, end - 1] {
        if x86_64::VirtAddr::try_new(address).is_err() {
            return Err(MmioPhysicalAddressError::NonCanonicalIdentityAddress(
                address,
            ));
        }
    }
    Ok(())
}

/// Maps and registers an identity-based MMIO range. Registry ownership is
/// established before page-table changes; callers must acquire a lease before
/// publishing device access to interrupt or driver paths. The current backend
/// requires exactly one online CPU until acknowledged remote TLB shootdown is
/// implemented; the topology guard runs before registry or PTE mutation.
fn map_mmio_range(
    mapper: &mut x86_64::structures::paging::mapper::OffsetPageTable,
    frame_allocator: &mut crate::memory::BootInfoFrameAllocator,
    physical_memory_offset: x86_64::VirtAddr,
    page_table_root: u64,
    base: u64,
    size: u64,
    cache_flags: x86_64::structures::paging::PageTableFlags,
) -> Result<MappedMmioWindow, MmioMapError> {
    use globus_devices::mmio::{MMIO_GRANULE, MmioCachePolicy, MmioMappingGeometry};
    use x86_64::structures::paging::{
        FrameAllocator, Mapper, PageTableFlags, PhysFrame, Size4KiB, page::Page,
    };
    use x86_64::{PhysAddr, VirtAddr};

    validate_mmio_cpu_topology(crate::interrupts::online_cpus()).map_err(|online_cpus| {
        MmioMapError::preflight(alloc::format!(
            "MMIO page-table mutation requires a single online CPU; found {}",
            online_cpus
        ))
    })?;

    // Validate the entire requested range before registry mutation or PTE writes.
    let physical_address_bits = max_physical_address_bits().map_err(|error| {
        MmioMapError::preflight(alloc::format!("MAXPHYADDR discovery failed: {:?}", error))
    })?;
    validate_mmio_identity_range(base, size, physical_address_bits).map_err(|error| {
        MmioMapError::preflight(alloc::format!(
            "physical range 0x{:X}+0x{:X} rejected: {:?}",
            base,
            size,
            error
        ))
    })?;
    let geometry = MmioMappingGeometry::new(base, size).map_err(|error| {
        MmioMapError::preflight(alloc::format!(
            "invalid MMIO geometry 0x{:X}+0x{:X}: {:?}",
            base,
            size,
            error
        ))
    })?;
    let page_count = geometry.mapped_size() / MMIO_GRANULE;
    let flags = PageTableFlags::PRESENT
        | PageTableFlags::WRITABLE
        | PageTableFlags::NO_EXECUTE
        | cache_flags;

    // Phase 1: preflight every page. No registry record or page-table mutation
    // exists yet, so any failure leaves the address space unchanged.
    for index in 0..page_count {
        let page_base = geometry
            .page_base()
            .checked_add(index * MMIO_GRANULE)
            .ok_or_else(|| MmioMapError::preflight("MMIO page address overflow".into()))?;
        let existing =
            unsafe { inspect_mmio_pte(physical_memory_offset, page_table_root, page_base) }
                .map_err(|error| {
                    MmioMapError::preflight(alloc::format!(
                        "invalid MMIO PTE at 0x{:X}: {:?}",
                        page_base,
                        error
                    ))
                })?;
        validate_mmio_map_target(existing, page_base).map_err(|error| {
            MmioMapError::preflight(alloc::format!(
                "MMIO target page 0x{:X} is not exclusively owned by this mapper: {:?}",
                page_base,
                error
            ))
        })?;
    }

    // Phase 2: reserve the logical range before installing any new PTE.
    let handle = MMIO_MAPPING_REGISTRY
        .register(base, size, MmioCachePolicy::Uncacheable)
        .map_err(|error| {
            MmioMapError::preflight(alloc::format!(
                "MMIO registry rejected 0x{:X}+0x{:X}: {:?}",
                base,
                size,
                error
            ))
        })?;

    // Phase 3: install every page. Every successful leaf is tracked so a
    // later failure can roll back exactly the PTEs created by this transaction.
    let mut installed_pages = Vec::new();
    let mut failure: Option<alloc::string::String> = None;
    for index in 0..page_count {
        let page_base = geometry
            .page_base()
            .checked_add(index * MMIO_GRANULE)
            .expect("validated MMIO page address overflow");
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(page_base));
        let frame = PhysFrame::<Size4KiB>::containing_address(PhysAddr::new(page_base));
        match unsafe { mapper.map_to(page, frame, flags, frame_allocator) } {
            Ok(flush) => {
                flush.flush();
                installed_pages.push(page_base);
            }
            Err(error) => {
                failure = Some(alloc::format!(
                    "map_to failed at 0x{:X}: {:?}",
                    page_base,
                    error
                ));
                break;
            }
        }

        let installed =
            unsafe { inspect_mmio_pte(physical_memory_offset, page_table_root, page_base) };
        match installed {
            Ok(Some(state)) => {
                if let Err(error) = validate_existing_mmio_page(state, page_base) {
                    failure = Some(alloc::format!(
                        "new PTE rejected at 0x{:X}: {:?}",
                        page_base,
                        error
                    ));
                    break;
                }
            }
            Ok(None) => {
                failure = Some(alloc::format!(
                    "new PTE missing after map_to at 0x{:X}",
                    page_base
                ));
                break;
            }
            Err(error) => {
                failure = Some(alloc::format!(
                    "new PTE inspection failed at 0x{:X}: {:?}",
                    page_base,
                    error
                ));
                break;
            }
        }
    }

    if let Some(cause) = failure {
        // A local INVLPG is sufficient only before other CPUs can execute this
        // address space. Otherwise retain the mapping reservation quarantined.
        let mut rollback_error: Option<alloc::string::String> = None;
        if crate::interrupts::online_cpus() == 1 {
            for &page_base in installed_pages.iter().rev() {
                let page = Page::<Size4KiB>::containing_address(VirtAddr::new(page_base));
                match mapper.unmap(page) {
                    Ok((frame, flush)) => {
                        // unmap has already changed the PTE: always consume the
                        // flush token, even when the returned frame is unexpected.
                        flush.flush();
                        if frame.start_address().as_u64() != page_base {
                            rollback_error = Some(alloc::format!(
                                "rollback frame mismatch at 0x{:X}: got 0x{:X}",
                                page_base,
                                frame.start_address().as_u64()
                            ));
                            break;
                        }
                    }
                    Err(error) => {
                        rollback_error = Some(alloc::format!(
                            "rollback unmap failed at 0x{:X}: {:?}",
                            page_base,
                            error
                        ));
                        break;
                    }
                }
            }
        } else if !installed_pages.is_empty() {
            rollback_error = Some(alloc::format!(
                "rollback requires cross-CPU TLB shootdown (online CPUs={})",
                crate::interrupts::online_cpus()
            ));
        }

        let mut quarantined = false;
        match MMIO_MAPPING_REGISTRY.reserve_unmap(handle) {
            Ok(reservation) => {
                if rollback_error.is_none() {
                    if let Err(error) = MMIO_MAPPING_REGISTRY.complete_unmap(reservation.clone()) {
                        let quarantine = MMIO_MAPPING_REGISTRY.quarantine_unmap(reservation);
                        quarantined = quarantine.is_ok();
                        rollback_error = Some(alloc::format!(
                            "registry rollback failed: {:?}; quarantine result: {:?}",
                            error,
                            quarantine
                        ));
                    }
                } else {
                    let quarantine = MMIO_MAPPING_REGISTRY.quarantine_unmap(reservation);
                    quarantined = quarantine.is_ok();
                    if let Err(error) = quarantine {
                        rollback_error = Some(alloc::format!(
                            "could not quarantine partial mapping: {:?}",
                            error
                        ));
                    }
                }
            }
            Err(error) => {
                rollback_error = Some(alloc::format!(
                    "registry reservation failed; mapping record remains registered but not quarantined: {:?}",
                    error
                ));
            }
        }

        return Err(MmioMapError {
            reason: cause,
            rollback_error,
            quarantined,
        });
    }

    Ok(MappedMmioWindow {
        address: VirtAddr::new(geometry.physical_base()),
        handle,
        size,
    })
}

#[cfg(test)]
mod mmio_physical_address_tests {
    use super::*;

    #[test]
    fn maxphyaddr_accepts_last_byte_but_rejects_crossing_range() {
        let limit = 1u64 << 36;
        assert_eq!(
            validate_mmio_identity_range(limit - 0x1000, 0x1000, 36),
            Ok(())
        );
        assert_eq!(
            validate_mmio_identity_range(limit - 0x1000, 0x1001, 36),
            Err(MmioPhysicalAddressError::OutsidePhysicalAddressWidth {
                address: limit,
                bits: 36,
            })
        );
    }

    #[test]
    fn maxphyaddr_rejects_overflow_and_empty_ranges() {
        assert_eq!(
            validate_mmio_identity_range(u64::MAX - 0x7ff, 0x1000, 52),
            Err(MmioPhysicalAddressError::AddressOverflow)
        );
        assert_eq!(
            validate_mmio_identity_range(0xfee0_0000, 0, 36),
            Err(MmioPhysicalAddressError::EmptyRange)
        );
    }

    #[test]
    fn identity_mapping_rejects_noncanonical_virtual_addresses() {
        let address = 1u64 << 47;
        assert_eq!(
            validate_mmio_identity_range(address, 0x1000, 48),
            Err(MmioPhysicalAddressError::NonCanonicalIdentityAddress(
                address
            ))
        );
    }

    #[test]
    fn unsupported_physical_address_width_fails_closed() {
        assert_eq!(
            validate_mmio_identity_range(0xfee0_0000, 0x1000, 53),
            Err(MmioPhysicalAddressError::UnsupportedAddressWidth(53))
        );
    }
}

#[cfg(test)]
mod mmio_pte_tests {
    use super::*;
    const PRESENT: u64 = 1;
    const WRITABLE: u64 = 1 << 1;
    const PWT: u64 = 1 << 3;
    const PCD: u64 = 1 << 4;
    const PAT_4K: u64 = 1 << 7;
    const HUGE: u64 = 1 << 7;
    const NX: u64 = 1 << 63;

    fn path(leaf: u64) -> [u64; 4] {
        [
            PRESENT | WRITABLE,
            PRESENT | WRITABLE,
            PRESENT | WRITABLE,
            leaf,
        ]
    }

    #[test]
    fn effective_writable_is_intersection_of_all_levels() {
        let mut entries = path(PRESENT | WRITABLE | NX | 0x20_0000);
        entries[2] &= !WRITABLE;
        let state = decode_mmio_pte_path(entries, 3, 0x20_0000).unwrap();
        assert!(!state.writable);
        assert!(state.no_execute);
    }

    #[test]
    fn effective_nx_is_union_of_all_levels() {
        let mut entries = path(PRESENT | WRITABLE | 0x20_0000);
        entries[1] |= NX;
        let state = decode_mmio_pte_path(entries, 3, 0x20_0000).unwrap();
        assert!(state.no_execute);
    }

    #[test]
    fn four_kib_identity_frame_and_pat_selector_are_decoded() {
        let entries = path(PRESENT | WRITABLE | NX | PWT | PCD | PAT_4K | 0x20_0000);
        let state = decode_mmio_pte_path(entries, 3, 0x20_0123).unwrap();
        assert_eq!(state.physical_page_base, 0x20_0000);
        assert_eq!(state.pat_index, 7);
        assert_eq!(state.leaf_level, 3);
    }

    #[test]
    fn huge_page_identity_translation_uses_leaf_offset_and_pat_bit_twelve() {
        let entries = [
            PRESENT | WRITABLE,
            PRESENT | WRITABLE | HUGE | (1 << 12) | 0x4000_0000,
            0,
            0,
        ];
        let state = decode_mmio_pte_path(entries, 1, 0x4000_2345).unwrap();
        assert_eq!(state.physical_page_base, 0x4000_2000);
        assert_eq!(state.pat_index, 4);
        assert_eq!(state.leaf_level, 1);
    }

    #[test]
    fn mmio_page_table_mutations_require_exactly_one_online_cpu() {
        assert_eq!(validate_mmio_cpu_topology(1), Ok(()));
        assert_eq!(validate_mmio_cpu_topology(0), Err(0));
        assert_eq!(validate_mmio_cpu_topology(2), Err(2));
        assert_eq!(validate_mmio_cpu_topology(8), Err(8));
    }

    #[test]
    fn map_preflight_rejects_preexisting_4k_mapping_without_adopting_it() {
        let state = MmioPteState {
            physical_page_base: 0x20_0000,
            writable: true,
            no_execute: true,
            pat_index: globus_devices::mmio::MMIO_UC_PAT_INDEX,
            leaf_level: 3,
        };
        assert_eq!(
            validate_mmio_map_target(Some(state), 0x20_0000),
            Err(MmioPteError::ExistingMapping)
        );
        assert_eq!(validate_mmio_map_target(None, 0x20_0000), Ok(()));
    }

    #[test]
    fn map_and_unmap_preflight_reject_both_huge_page_sizes() {
        for level in [1, 2] {
            let state = MmioPteState {
                physical_page_base: 0x20_0000,
                writable: true,
                no_execute: true,
                pat_index: globus_devices::mmio::MMIO_UC_PAT_INDEX,
                leaf_level: level,
            };
            assert_eq!(
                validate_existing_mmio_page(state, 0x20_0000),
                Err(MmioPteError::UnsupportedHugePage { level })
            );
            assert_eq!(
                validate_mmio_map_target(Some(state), 0x20_0000),
                Err(MmioPteError::UnsupportedHugePage { level })
            );
            assert_eq!(
                validate_mmio_unmap_page(state, 0x20_0000),
                Err(MmioPteError::UnsupportedHugePage { level })
            );
        }
    }

    #[test]
    fn unmap_preflight_accepts_only_validated_4k_identity_leaf() {
        let state = MmioPteState {
            physical_page_base: 0x20_0000,
            writable: true,
            no_execute: true,
            pat_index: globus_devices::mmio::MMIO_UC_PAT_INDEX,
            leaf_level: 3,
        };
        assert_eq!(validate_mmio_unmap_page(state, 0x20_0000), Ok(()));
    }

    #[test]
    fn non_present_level_is_rejected() {
        let mut entries = path(PRESENT | WRITABLE | NX | 0x20_0000);
        entries[1] = 0;
        assert!(matches!(
            decode_mmio_pte_path(entries, 3, 0x20_0000),
            Err(MmioPteError::NonPresentEntry { level: 1, .. })
        ));
    }
}
