# ShivaCore – Modul- und Ownership-Spezifikation

> Status: MODULE_CATALOG_BASELINE / SYMBOL_AUDIT_OPEN  
> Baseline: `main` @ `b4d506cbff0c0d370fe0ef5507114b66159f175f`

## 1. Zweck

Dieses Dokument definiert die fachliche Ownership der bestehenden Kernel-Module als Audit- und Migrationsrahmen. Die Zuordnung ist vorläufig, solange nicht alle Symbole, cfg-Zweige, Makros, Tests und externen Aufrufer geprüft wurden. Ein Dateiname allein begründet keine Ownership.

## 2. Modulgruppen

| Fachbereich | Vorhandene Quellen aus M0-Inventar | Ownership-Regel / Prüffrage |
|---|---|---|
| Kernel Core | `kernel_init.rs`, `system.rs`, `fault.rs`, `diagnostics.rs` | Lifecycle, Kernelzustand und Fehlerpfad; Panic-/Fault-Verantwortung anhand konkreter Symbole trennen |
| Architektur / CPU | `gdt.rs`, `interrupts.rs`, `apic.rs`, `ioapic.rs`, `hal/cpu.rs` | CPU-/Plattformdetails; nur x86-spezifische Mechanismen hier |
| Memory | `addr_space.rs`, `vmm.rs`, `memory_manager.rs`, `memory.rs`, `allocator.rs`, `reclaim.rs` | eine kanonische AddressSpace- und Mapping-Ownership; Allocator-/Frame-/VM-Rollen anhand Symbole klären |
| Process / Executable | `process.rs`, `userspace.rs`, `spawn.rs`, `spawn_build.rs`, `elf_loader.rs` | Prozesslebenszyklus und ausführbare Images; Mapping bleibt Memory-Ownership |
| Scheduling | `user_sched.rs`, `scheduler.rs` | `user_sched.rs`: Ring-3-Scheduling; `scheduler.rs`: DA-HEFT-/Accelerator-/Lastverteilung. Keine Zusammenlegung ohne neue Architekturentscheidung |
| Capability / Security | `capability.rs`, `cap_authority.rs`, `kernel_caps.rs`, `security.rs`, `dma_auth.rs`, `entropy_gate.rs` | Capability authority und Enforcement eindeutig zuordnen; DMA-Autorisierung nicht mit konkretem Treiber verwechseln |
| IPC | `ipc.rs`, `ipc_lifecycle.rs` | IPC-Objekt-/Lebenszyklus-Ownership; vollständige Endpoints/Notifications/Call/Reply nur mit Code-/Testbeleg behaupten |
| Syscall | `syscall.rs`, `syscall_gate.rs` | Dispatch/Validation; ABI-Datentypen und Verträge bleiben in `system/shivacore-api` |
| IRQ / Timer | `irq.rs`, `irq_bridge.rs`, `irq_routing.rs`, `timer.rs` | IRQ- und Zeitmechanismen; Hardware-Controller-Details an arch-/HAL-Grenze |
| Discovery / Boot Resources | `boot_devices.rs`, `pci_scan.rs` | Enumeration/Discovery und Ressourcenübergabe; keine konkreten Gerätetreiber |
| Console / Input | `console_owner.rs`, `input_queue.rs`, `key_events.rs`, `keymap.rs`, `screen.rs`, `framebuffer.rs`, `serial.rs` | TCB-Fremdverantwortung und Boot-Diagnostik prüfen; UI-/Input-Policy ggf. in Service-Space |
| Storage / VFS-nahe Module | `atcfs.rs`, `vfs.rs`, `ramdisk.rs` | besonders kritisch gegen Microkernel-TCB prüfen; keine automatische Kernel-Ownership aus Bestand ableiten |
| Sonstige / Cross-cutting | `ats1000.rs`, `cross_subsystem.rs`, `identity_check.rs`, `identity_file.rs`, `identity_gate.rs`, `keccak.rs`, `lkm.rs`, `services.rs` | Zweck, Abhängigkeiten und TCB-Zugehörigkeit symbolgenau feststellen; keine ungeprüfte Zielablage |

## 3. Zwei Kompilierungswurzeln – Pflicht zur getrennten Prüfung

- Library root: `src/lib.rs`; öffentliche Module und test-only Module sind im M0-Inventar erfasst.
- Boot binary root: `src/main.rs`; eigene private Module umfassen unter anderem `allocator`, `framebuffer`, `gdt`, `hal`, `identity_gate`, `interrupts`, `memory`, `serial`, `services` und `spawn_build`.
- Gleichnamige lokale Module in beiden Roots sind getrennte Kompilierungseinheiten.
- Jeder Umzug muss alle `crate::`-Pfade, `shivacore::`-Consumer, cfgs, Makros, Build-Skripte, Tests und Image-Build-Aufrufe berücksichtigen.

## 4. Ownership-Matrix – Pflichtfelder für M1

Für jedes Modul und anschließend jedes relevante öffentliche Symbol sind folgende Felder zu pflegen:

| Feld | Anforderung |
|---|---|
| Source | aktueller Pfad und Blob-SHA |
| Compilation root | Library, Boot-Binary, beide oder test-only |
| Owner | genau ein fachlicher Owner |
| Responsibility | konkrete Mechanismen, nicht nur Dateiname |
| Consumers | interne und externe Aufrufer |
| Dependencies | direkte Imports und relevante transitive Abhängigkeiten |
| cfg/build | Feature-, Target-, Macro- und Generated-Code-Bedingungen |
| Target path | vorgeschlagener kanonischer Pfad |
| Compatibility | erforderliche Re-Exports und öffentliche Pfade |
| Evidence | Tests, CI-Run/Job/Step und exakter Commit-SHA |
| Status | CONFIRMED, PROVISIONAL, DUPLICATE_RISK, SERVICE_SPACE_REVIEW oder BLOCKED |

## 5. Verbindliche Duplikatprüfungen

1. AddressSpace und Mapping-Ownership: eine Implementierung.
2. ABI: `system/shivacore-api` bleibt SSOT.
3. Isolation/Enforcement: keine konkurrierenden Prozess- und Security-Implementierungen.
4. Syscall: architekturspezifischer Entry getrennt vom generischen Dispatcher.
5. Synchronisation: generische Primitive getrennt von IPC-spezifischem Lifecycle.
6. Capability: Authority, object representation und enforcement eindeutig; keine zweite CSpace.
7. Scheduler: DA-HEFT nicht als CPU-/Ring-3-Scheduler umdeuten.

## 6. Statusregel

Dieses Dokument ist ein Ownership-Katalog, kein Implementierungsnachweis. Ein Modul wird erst als MIGRATION_READY klassifiziert, wenn seine Symbole, beide Kompilierungswurzeln, externe Consumer, cfgs, Tests und Ziel-Ownership vollständig nachvollzogen sind.
