# ShivaCore – Boot-Kette und Runtime

> Status: BOOT_CONTRACT_DOCUMENTED / SHA_MATCHED_BASELINE_OPEN  
> Scope: Kernel-Binary, Boot-Builder, Init-Übergang und Runtime

## 1. Zweck

Dokumentiert die nachzuweisende Boot- und Laufzeitkette. Workflow-YAML und vorhandene Boot-Marker sind Prüfspezifikation, nicht Beleg für einen erfolgreichen Boot auf einem konkreten SHA.

## 2. Build- und Toolchain-Vertrag aus M0

- Kernel-Crate: `shivacore`, Edition 2024, `rust-version = "1.100"`.
- Library root: `src/lib.rs`.
- Boot binary root: `src/main.rs`, über Feature `x86-boot`.
- Kernel CI installiert Rust `1.100.0` und Target `x86_64-unknown-none`.
- Boot-Builder ist aus dem Workspace ausgeschlossen, da sein Bootloader-Abhängigkeits-/Buildpfad Nightly benötigt; Image-Build verwendet `cargo +nightly`.
- Kein zusätzlicher kernel-lokaler Toolchain-Pin ohne Entscheidung der Toolchain-SSOT.

Diese Angaben sind auf der dokumentierten Baseline erhoben und müssen bei Toolchain- oder Manifeständerungen aktualisiert werden.

## 3. Boot-Stufen – Evidence Checkpoints

1. **Build inputs:** Source SHA, Cargo manifests/lockfiles, Features, target triple, Rust toolchain und Boot-Builder Nightly erfassen.
2. **Kernel ELF:** Kernel-Binary für `x86_64-unknown-none` mit `x86-boot` bauen; ELF-Header, Segmente, Alignment und W^X-Vertrag prüfen.
3. **Init image:** Init-Programm bauen und dessen ELF-/ABI-Vertrag validieren.
4. **Image assembly:** BIOS- und UEFI-Images erzeugen; Image-Hashes speichern.
5. **QEMU CPU matrix:** konfigurierte CPU-Modelle und relevante Features getrennt ausführen.
6. **BIOS smoke:** Entry, keine Panic/Reset-Schleife, ACPI, Ring-3, Syscall, Scheduler, Prozessende und Reclamation-Marker prüfen.
7. **UEFI smoke:** dieselben relevanten Übergangs-/Runtime-Verträge für UEFI belegen.
8. **Evidence manifest:** Source SHA, Run-/Job-IDs, Toolchain-/QEMU-Metadaten, Image-/Log-SHA-256 und Residuals speichern.

## 4. Runtime-Verantwortlichkeiten

| Bereich | Architekturrolle | Nachweisbedarf |
|---|---|---|
| Kernel Entry / CPU Setup | architekturspezifischer Einstieg | ELF/Entry-/Register-Checkpoint |
| Memory | frühe und laufende Speicherverwaltung | Mapping-, W^X-, Reclamation-Tests |
| Interrupts / Timer | IRQ- und Zeitgrundlagen | IRQ-/Timer-/EOI-Tests |
| Process / User-Space | User-Mode Übergang und Prozesslebenszyklus | Ring-3-, Spawn-, Exit- und Isolationstests |
| Syscalls | kontrollierte Kernel-API | ABI-Version, Argumentvalidierung, Roundtrip |
| IPC | Prozesskommunikation | End-to-End-Message- und Fehlerpfade |
| Scheduler | Ring-3-Scheduling und separate DA-HEFT-Funktion | Scheduling-/Wakeup-/Fairness-Tests |
| Init | erster User-Space-Prozess | tatsächlicher globus-init-Start und Service-Übergabe |

## 5. Boot-Workflow und Grenzen

Das M0-Audit identifizierte `.github/workflows/shivacore-kernel.yml` mit Kernel-ELF-Build, Init-Build, BIOS-/UEFI-Image-Erstellung, QEMU-CPU-Validierung und Smoke-Test-Markern. Der Workflow ist für Kernel-/Boot-Pfade, Root-Cargo-Datei und Workflow selbst path-gefiltert. Dokumentationsänderungen allein lösen ihn nicht aus.

**Wichtig:** Für die dokumentierte Baseline und den aktuellen PR-HEAD wurde im M0-Audit kein vollständiger erfolgreicher, SHA-gematchter Boot-Lauf mit allen Jobs, Logs, Manifesten und Artefakt-Hashes nachgewiesen. Der Status bleibt daher BOOT_EVIDENCE_OPEN / NOT_VERIFIED.

## 6. Hardware- und SMP-Abgrenzung

QEMU-Erfolg ist kein physischer Hardware-Kompatibilitätsnachweis. Intel-/AMD-Referenzgeräte, Secure Boot, TPM, IOMMU, NVMe, USB und Netzwerk benötigen eigene Geräte-/Firmware-Matrizen und Artefakte. SMP gilt erst als implementiert, wenn AP-Startup, Per-CPU-Daten, IPI und Synchronisierung im aktiven Build und in Tests belegt sind.

## 7. Release-Gate

Ein Boot- oder Runtime-Status darf nur auf exaktem finalen SHA vergeben werden. Erforderlich sind vollständige konfigurierte Matrix, BIOS und UEFI, Logs, Marker, SHA-256-Manifeste, reproduzierbarer Build und dokumentierte Residuals. Workflow-Definition, Zwischenstatus oder ein allgemeiner Workspace-CI-Pass reichen nicht.
