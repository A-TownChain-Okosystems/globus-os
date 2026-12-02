# ShivaCore – Abhängigkeits- und Layer-Regeln

> Status: GRAPH_SKELETON / COMPLETE_SYMBOL_GRAPH_OPEN  
> Baseline: `main` @ `b4d506cbff0c0d370fe0ef5507114b66159f175f`

## 1. Zweck

Definiert zulässige Abhängigkeitsrichtungen und das Verfahren zum Aufbau des vollständigen, symbolgenauen Graphen. Der Inhalt ist ein Architekturrahmen; er ersetzt keine compiler-/source-basierte Referenzanalyse.

## 2. Zielgerichtete Layer-Abhängigkeiten

```text
GlobusOS Applications
        |
GlobusOS User-Space Services
        |             \
        |              +--> system APIs / shivacore-api
        v
ShivaCore public kernel interfaces
        |
ShivaCore mechanisms
  |       |       |       |
Memory  IPC   Capability  Scheduler
  |       |       |       |
Arch / HAL / interrupt primitives
        |
Hardware
```

Die Skizze beschreibt konzeptionelle Schichten, nicht den aktuellen vollständigen Importgraphen.

## 3. Zulässige Richtungen

- Anwendungen und Services dürfen veröffentlichte System-/Kernel-Schnittstellen konsumieren, nicht interne Kernelmodule direkt.
- Kernelmechanismen dürfen architekturdefinierte Primitive konsumieren.
- Generische Kernel-Layer dürfen nicht von konkreten GlobusOS-Diensten oder UI-/Netzwerk-/Dateisystem-Policies abhängen.
- `system/shivacore-api` ist die ABI-SSOT; Kernel und externe Verbraucher konsumieren diese API.
- Architekturspezifischer Syscall-Entry ruft den generischen Syscall-Pfad auf; kein zweiter Dispatcher.
- Process referenziert Memory-Mechanismen; Process besitzt keine eigene AddressSpace-Kopie.
- IPC darf generische Synchronisationsprimitive konsumieren; generische Synchronisation darf nicht von IPC-Lifecycle abhängen.
- Konkrete Gerätetreiber sind GlobusOS-Service-Space-Verantwortung. Kernelinterne Discovery, IRQ-Routing und DMA-Autorisierung bleiben auf Mechanismen begrenzt.

## 4. Zu prüfende Hochrisiko-Kanten

| Cluster | Quellen | Prüffrage |
|---|---|---|
| Memory | `addr_space.rs`, `memory.rs`, `memory_manager.rs`, `vmm.rs`, `process.rs`, `reclaim.rs` | Welche Datei besitzt AddressSpace, Mapping, Frame-Allocation und Reclamation tatsächlich? |
| Capability / Security | `capability.rs`, `cap_authority.rs`, `kernel_caps.rs`, `security.rs`, `syscall_gate.rs` | Wo liegen Authority, Checks und Enforcement; gibt es doppelte Gateways? |
| IPC / Scheduling | `ipc.rs`, `ipc_lifecycle.rs`, `scheduler.rs`, `user_sched.rs` | Sind Block-/Wakeup-Pfade, Scheduler-Queues und DA-HEFT sauber getrennt? |
| HAL / IRQ / PCI | `hal/**`, `apic.rs`, `ioapic.rs`, `irq*.rs`, `pci_scan.rs` | Sind Kernelprimitive von konkreten Treibern getrennt? |
| ELF / Spawn | `elf_loader.rs`, `spawn.rs`, `spawn_build.rs`, `userspace.rs` | Wo enden Parsing/Validierung, Mapping und Prozess-Lifecycle? |
| Storage / Services | `atcfs.rs`, `vfs.rs`, `ramdisk.rs`, `services.rs` | Welche Funktionen verletzen möglicherweise die minimale TCB? |

## 5. Vollständigkeitsanforderung für den echten Graphen

Der M1-Graph muss mindestens enthalten:
- beide Crate-Roots (`lib.rs`, `main.rs`) und ihre Moduldeklarationen;
- alle `use`-/Pfadreferenzen einschließlich `crate::`, `self::`, `super::` und externen `shivacore::`-Consumer;
- Makrodefinitionen/-Expansionen, `cfg`-/Feature-/Target-Bedingungen;
- `include!`, `#[path]`, build.rs und generierte Inputs;
- Unit-/Integrationstests, Beispiele, Benchmarks und Test-Fixtures;
- Cargo targets, boot builder, image build, CI workflow commands;
- Symbol-/Typ-/Trait-/Macro-Ownership und indirekte Abhängigkeiten.

Die bisherige Code-Suche mit 34 `crate::`-Treffern, 9 `shivacore::`-Treffern und 2 Makrodateien ist eine begrenzte Suchaufnahme, keine vollständige Graph-Evidenz.

## 6. Evidenzformat

Jede Graphkante wird mit Source path, Zeilen-/Symbolreferenz, Blob-SHA, Target path/symbol, Compilation root und Such-/Build-Methode belegt. Für compilerbasierte Ergebnisse zusätzlich Toolchain, Features, Target triple, Command, Exit-Code und Commit-SHA erfassen.

## 7. Gate

M0 bleibt PARTIAL, solange der symbolgenaue Graph und beide ausführbaren Baselines nicht vollständig vorliegen. Keine Quellcodeverschiebung aufgrund einer bloßen Dateiliste oder einer unvollständigen Textsuche.
