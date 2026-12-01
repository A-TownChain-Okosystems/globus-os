# ShivaCore Kernel – Architekturbaum-Migration

> Status: MIGRATION_PREPARATION – keine Code- oder Pfadänderung in diesem Commit  
> Baseline: `main` @ `b4d506cbff0c0d370fe0ef5507114b66159f175f`  
> Arbeitsbranch: `refactor/shivacore-kernel-architecture`  
> Scope: `modules/atc-shivacore/kernel/`

## 1. Ziel und Migrationsregel

Der bestehende ShivaCore-Kernel wird schrittweise in eine fachlich gruppierte Verzeichnisstruktur überführt. Bestehende Implementierungen, öffentliche Pfade, Boot-Verhalten, ABI-Verträge und Tests bleiben erhalten. Es werden keine leeren Platzhalter als implementierte Funktionen bewertet.

Die Migration ist zunächst eine Strukturmigration. Sie implementiert nicht automatisch fehlende Kernel-Funktionen wie vollständiges CSpace/Capability-Derivation, Endpoint/Notification/Call/Reply, SMP-AP-Startup oder globus-init.

## 2. Verbindliche Architekturgrenzen

- ShivaCore bleibt ein capability-basierter Microkernel und minimale TCB.
- GlobusOS-Service-Space enthält VFS, komplexe Dateisysteme, Netzwerk, GPU/Audio/USB sowie Gerätetreiber.
- Kernel-seitige PCI/PCIe-Erkennung, IRQ-Routing, DMA-Autorisierungsmechanismen und HAL-Primitiven dürfen im Kernel bleiben; konkrete Gerätetreiber nicht.
- Die ABI-SSOT bleibt `system/shivacore-api`; keine parallele ABI-Implementierung unter `kernel/src/abi/`.
- Prozessadressräume verwenden die Memory-Implementierung als einzige SSOT.
- `scheduler.rs` (DA-HEFT/Accelerator-/Lastverteilung) und `user_sched.rs` (Ring-3-Prozess-Scheduling) bleiben getrennte Verantwortlichkeiten.
- Kernel-Crate darf keine Abhängigkeiten zu Aurora, A-TownChain, Genesis oder sonstigen Userspace-Produkten erhalten.

Normative Grundlage: AD-012/AD-013 und SC-ARCH-001 bis SC-ARCH-010 im Architektur-Gate.

## 3. Ist-Baseline (HEAD)

Aktiver Quellbaum unter `kernel/src/` enthält unter anderem:

- Core/Boot: `kernel_init.rs`, `system.rs`, `fault.rs`, `diagnostics.rs`, `main.rs`
- Architektur/CPU: `gdt.rs`, `interrupts.rs`, `apic.rs`, `ioapic.rs`, `hal/cpu.rs`
- Memory: `addr_space.rs`, `vmm.rs`, `memory_manager.rs`, `reclaim.rs`, `memory.rs`, `allocator.rs`
- Execution: `process.rs`, `userspace.rs`, `spawn.rs`, `elf_loader.rs`, `user_sched.rs`
- Capability/Security: `capability.rs`, `cap_authority.rs`, `kernel_caps.rs`, `security.rs`, `dma_auth.rs`, `entropy_gate.rs`
- IPC: `ipc.rs`, `ipc_lifecycle.rs`
- Syscalls: `syscall.rs`, `syscall_gate.rs`
- IRQ/Time: `irq.rs`, `irq_bridge.rs`, `irq_routing.rs`, `timer.rs`
- Discovery/Boot resources: `boot_devices.rs`, `pci_scan.rs`, `input_queue.rs`, `key_events.rs`, `keymap.rs`
- Weitere bestehende Module: `atcfs.rs`, `ats1000.rs`, `console_owner.rs`, `cross_subsystem.rs`, `identity_check.rs`, `identity_file.rs`, `identity_gate.rs`, `keccak.rs`, `ramdisk.rs`, `screen.rs`, `serial.rs`, `services.rs`, `spawn_build.rs`, `vfs.rs`, `framebuffer.rs`.

Die Inventarliste ist eine Zuordnungshilfe, keine Freigabe, jedes Modul im Kernel zu behalten. Insbesondere sind `atcfs.rs`, `vfs.rs`, `security.rs`, `services.rs` und weitere Service-nahe Module separat gegen die TCB-Grenze zu prüfen.

## 4. Zielzuordnung

| Zielbereich | Bestehende Quellen / Maßnahme |
|---|---|
| `core/` | `kernel_init.rs` → `core/boot.rs` oder `core/kernel.rs` nach Funktionsanalyse; `system.rs` → `core/kernel.rs`; `fault.rs` → `core/panic.rs` nur soweit Panic-Verantwortung; `diagnostics.rs` → `core/diagnostics.rs`. Shutdown nur bei belegter bestehender Implementierung. |
| `arch/x86_64/` | `gdt.rs`, `interrupts.rs`, `apic.rs`, `ioapic.rs` und CPU-/Register-/Context-/Exception-Code nach Symbol- und cfg-Analyse. Kein künstliches Aufteilen einer Datei ohne klare Modulgrenze. |
| `memory/` | `vmm.rs`, `addr_space.rs`, `memory_manager.rs`, `reclaim.rs`, `memory.rs`, `allocator.rs`. `address_space.rs` nur einmal; keine zweite Prozesskopie. |
| `scheduler/` | `user_sched.rs` als Ring-3-Scheduling; `scheduler.rs` bleibt klar getrennt als DA-HEFT/Accelerator-Planung und wird nicht als CPU-Thread-Scheduler umetikettiert. Thread-/Context-Switch-Dateien nur bei vorhandener Implementierung. |
| `process/` | `process.rs`, `userspace.rs`, `spawn.rs`, `spawn_build.rs`; Prozessadressraum referenziert `memory/`. |
| `security/` | `capability.rs`, `cap_authority.rs`, `kernel_caps.rs`, `dma_auth.rs`, ggf. Teile von `entropy_gate.rs`. `security.rs` wird vor Verschiebung auf TCB-Fremdverantwortung geprüft. |
| `ipc/` | `ipc.rs`, `ipc_lifecycle.rs`; Endpoints, Notifications, Transfer und Synchronization nur entsprechend real vorhandener Semantik. |
| `syscall/` | `syscall.rs`, `syscall_gate.rs`; ABI-Typen bleiben in `system/shivacore-api`. |
| `hal/` | `hal/cpu.rs`, Timer-/MMU-/DMA-/Device-Primitiven nach Prüfung; keine konkreten Treiber. |
| `smp/` | Zielbereich bleibt zunächst BLOCKED/NOT_IMPLEMENTED, bis AP-Startup, Per-CPU-Daten, IPI und Synchronisierung im aktiven Build nachgewiesen sind. Legacy-Code ist kein Implementierungsnachweis. |
| `drivers/` | Kein Kernel-Treiberstack. Nur Discovery/Bus-Enumeration und sichere Mechanismen bleiben kernelintern; Gerätetreiber laufen als GlobusOS-Services. |
| `executable/` | `elf_loader.rs` wird nach ELF-Parsing, Validierung und Mapping-Verantwortung gruppiert; keine Doppelimplementierung. |
| `synchronization/` | Nur tatsächlich vorhandene Kernel-Synchronisationsprimitive. IPC-spezifische Wartelogik bleibt bei IPC, generische Locks/Atomics hier. |
| `abi/` | Kein zweites ABI-Modul; Verweis/Re-Export aus `system/shivacore-api` nur bei API-Kompatibilitätsbedarf. |
| `tests/`, `benches/` | Bestehende Testziele zuerst inventarisieren. Verschiebung erst nach Erfassung aller Cargo-/CI-Aufrufe und Test-Fixtures. |
| `docs/` | Architektur-, Boot-, Memory-, Security-, Capability-, Syscall- und Hardware-Dokumente mit Ist-/Soll-Status und offenen Abweichungen. |

## 5. Korrekturen am vorgeschlagenen Baum

1. `drivers/` darf keine echten Hardwaretreiber im Kernel enthalten (SC-ARCH-002).
2. `abi/` darf keine Kopie der API-Crate enthalten.
3. `memory/address_space.rs` ist die einzige AddressSpace-Implementierung; `process/` enthält keine zweite.
4. `security/isolation.rs` und `process/isolation.rs` dürfen keine parallelen Enforcement-Implementierungen werden. Ownership muss pro Mechanismus eindeutig sein.
5. `ipc/synchronization.rs` und `synchronization/` werden nicht doppelt geführt.
6. `arch/x86_64/syscall.rs` und `syscall/` dürfen keine doppelte Syscall-Implementierung erzeugen. Architekturspezifischer Entry-Code gehört nach `arch/`, Dispatcher/Validation nach `syscall/`.
7. `rust-toolchain.toml` wird erst ergänzt, wenn die repo-weite Toolchain-SSOT und CI-Pinning geprüft sind. Der Kernel deklariert derzeit `rust-version = "1.100"`; daraus allein folgt kein freigegebener Toolchain-Pin.
8. `version.rs`, `config.rs`, `shutdown.rs`, `thread.rs`, `context_switch.rs`, `priority.rs`, `cpu_affinity.rs`, `policies.rs`, `cspace.rs`, `derivation.rs`, `endpoints.rs`, `notifications.rs`, `transfer.rs`, `ap_startup.rs` werden nur erstellt, wenn eine existierende Implementierung oder eine separat freigegebene Spezifikation sie rechtfertigt.

## 6. Migrationsphasen und Gates

### M0 – Inventar und Referenzgraph
- Alle aktiven Kernel-Quelldateien, Cargo-Targets, Features, cfg-Blöcke und externen Modulpfade erfassen.
- Alle Verwendungen von `shivacore::...`, `crate::...`, Makros, Include-Pfaden und CI-Kommandos erfassen.
- Ausgangs-Build-/Test-/Boot-Baseline auf exakt fixiertem SHA dokumentieren.

### M1 – Additive Modul-Fassaden
- Neue `mod.rs`-Fassaden und explizite Pfadzuordnungen einführen, ohne Dateien zu verschieben.
- Öffentliche Modulpfade und externe Verbraucher erhalten.
- `cargo check`, Kernel-Tests, Boot-Image-Build und relevante CI ausführen.

### M2 – Bereichsweise Datei-Migration
- Ein Bereich pro Commit; erst nach erfolgreichem M1-Gate.
- Referenzen und Re-Exports im selben Commit aktualisieren.
- Keine parallele Implementierung, keine Löschung ohne Referenznachweis.

### M3 – TCB-Bereinigung
- Service-Verantwortlichkeiten aus Kernel entfernen oder in GlobusOS-Service-Space verschieben – nur mit eigener, getesteter Schnittstelle und Architekturfreigabe.
- VFS/ATCFS/Security-/Service-Logik besonders kritisch prüfen.

### M4 – Verifikation
- Vollständige Workspace-CI, Kernel-Tests, Boot-Kette, ELF-Vertrag, Syscall-/Capability-/IPC-Tests und Regressionen.
- Hardware- und SMP-Claims getrennt nachweisen.
- Ergebnisse auf exaktem finalen HEAD dokumentieren.

## 7. Abnahmekriterien

- Keine unbeabsichtigte Änderung an Boot-Verhalten, Syscall-ABI, Capability-Semantik oder ELF-Vertrag.
- Alle aktiven Quellmodule haben genau eine Ownership und einen kanonischen Pfad.
- Keine zyklischen Layer-Abhängigkeiten; Kernel bleibt unabhängig von GlobusOS-Services.
- Keine echten Gerätetreiber im Kernel-Crate.
- Keine zweite ABI- oder AddressSpace-Implementierung.
- Vollständige Tests und Boot-Gates auf exaktem SHA erfolgreich.
- Dokumentierte Residuals für noch nicht implementierte Zielbereiche.
- Keine Einstufung als VERIFIED allein aufgrund grüner CI.

## 8. Aktuelle Blocker / Nicht-Ziele

- PR #148 ist ein unabhängiger Draft auf Branch `security/rustsec-2026-0620-remediation`; diese Migration basiert auf dem bestätigten `main`-HEAD und verändert PR #148 nicht.
- Die Existenz von `processors_enabled` oder Legacy-`smp.rs` beweist kein SMP-AP-Startup.
- Vollständige CSpace-/CNode-Derivation und vollständige IPC-Endpoint-/Notification-/Call-/Reply-Semantik sind nicht durch eine Verzeichnisverschiebung erledigt.
- globus-init als normativer Initial Task ist eine separate Boot-/Userspace-Implementierungsaufgabe.
- Diese Dokumentation ist kein Nachweis einer bereits durchgeführten Code-Migration.

## 9. Evidence

- Repository: `A-TownChain-Okosystems/globus-os`
- Baseline branch: `main`
- Baseline commit: `b4d506cbff0c0d370fe0ef5507114b66159f175f`
- Kernel manifest blob: `9043f13a948d55e9e039524b6cdb97b7801d69c7`
- Kernel module registry blob: `4752af44d3552e49ba60b3cf7870642257124687`
- Normative architecture: AD-012/AD-013, SC-ARCH-001 … SC-ARCH-010
- Read-only tree inventory: Git tree `b4d506cbff0c0d370fe0ef5507114b66159f175f`

