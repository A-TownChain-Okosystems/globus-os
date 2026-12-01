# ShivaCore – Gesamtarchitektur

> Dokumentstatus: ARCHITECTURE_BASELINE / REVIEW REQUIRED  
> Geltungsbereich: ShivaCore-Microkernel innerhalb von GlobusOS  
> Repository: `A-TownChain-Okosystems/globus-os`  
> Baseline: `main` @ `b4d506cbff0c0d370fe0ef5507114b66159f175f`  
> Dokumentationsbranch: `refactor/shivacore-kernel-architecture`

## 1. Zweck und Architekturrolle

ShivaCore ist der capability-basierte Microkernel und bildet die minimale Kernel-/Trusted-Computing-Base (TCB) von GlobusOS. GlobusOS stellt darauf aufbauend Betriebssystemdienste und Benutzerumgebung bereit. Diese Rollen sind getrennt zu halten: ShivaCore stellt notwendige Mechanismen bereit; komplexe Policy und umfangreiche Gerätedienste gehören grundsätzlich in den Service-Space.

Diese Datei beschreibt die Architekturgrenzen und den belegten Ausgangszustand. Sie ist keine Behauptung, dass alle Zielmechanismen bereits vollständig implementiert oder verifiziert sind.

## 2. Systemkontext

| Ebene | Verantwortung | Abgrenzung |
|---|---|---|
| ShivaCore | minimale privilegierte Mechanismen, Schutzdomänen, Kernel-Einstieg, Speicher-/Prozess-/IPC-/Interrupt-Grundlagen | keine vollständige OS-Service-Sammlung |
| GlobusOS Service-Space | VFS, komplexe Dateisysteme, Netzwerk, GPU/Audio/USB und konkrete Gerätetreiber | läuft außerhalb des Microkernel-TCB, soweit Architektur und Implementierung dies ermöglichen |
| GlobusOS User-Space | Init, Systemdienste, Anwendungen und Benutzerumgebung | nutzt veröffentlichte Kernel-/System-APIs |
| `system/shivacore-api` | kanonische ShivaCore-API-/ABI-Definitionen | keine parallele ABI-Kopie im Kernel |
| Hardware/Architektur | CPU, Interrupt-Controller, MMU und Plattformmechanismen | architekturspezifischer Code bleibt von generischen Kernel-Diensten getrennt |

## 3. Verbindliche Architekturprinzipien

1. **Minimale TCB:** privilegierter Code wird auf notwendige Mechanismen begrenzt.
2. **Capability-basierte Autorisierung:** Zugriff auf Kernelobjekte und Ressourcen muss an explizite Berechtigungen gebunden sein. Die vollständige CSpace-/Derivation-Semantik ist als offener Implementierungsnachweis zu behandeln, solange sie nicht durch Code und Tests belegt ist.
3. **Single Source of Truth:** ABI bleibt in `system/shivacore-api`; AddressSpace- und sonstige Kernmechanismen erhalten jeweils genau eine Implementierungs-Ownership.
4. **Mechanismus/Policy-Trennung:** Kernelmechanismen nicht mit GlobusOS-Service-Policy vermischen.
5. **Native Implementation First:** vorhandene Implementierungen und Schnittstellen erweitern; keine parallelen Ersatzimplementierungen.
6. **Evidence before status:** Verzeichnis, Typ oder Workflow-Definition allein beweist keine Funktion. Status benötigt SHA-gebundene Code- und Testevidenz.
7. **Additive Migration:** öffentliche Pfade, Boot-Verhalten, ABI und externe Verbraucher bleiben während der Strukturmigration kompatibel.

## 4. Layer-Modell und Zielstruktur

Die folgende Struktur ist ein logisches Zielmodell, keine Freigabe zur sofortigen Anlage aller Verzeichnisse:

- `core/`: Kernel-Lifecycle, Initialisierung, Panic und Kernel-Diagnostik.
- `arch/x86_64/`: CPU-spezifischer Entry-, Register-, GDT-, Interrupt- und Context-Code.
- `memory/`: physische/virtuelle Speichermechanismen, AddressSpace und Reclamation.
- `process/`: Prozessobjekte, User-Space-Lifecycle und Spawn-Mechanismen.
- `scheduler/`: Ring-3-Prozess-/Thread-Scheduling; die bestehende DA-HEFT-/Accelerator-Planung bleibt davon getrennt.
- `capability/` bzw. `security/`: Capability-Objekte, Autorität und Enforcement mit eindeutiger Ownership.
- `ipc/`: Interprozesskommunikation und deren Lebenszyklus.
- `syscall/`: System-Call-Dispatch und Validierung; architekturspezifischer Entry-Code verbleibt unter `arch/`.
- `interrupts/`: generische IRQ-Verwaltung und Routing, soweit Kernelmechanismus.
- `hal/`: CPU-/Plattformprimitive, keine konkrete Gerätetreiber-Sammlung.
- `executable/`: ELF-/Executable-Validierung und Ladepfad.
- `synchronization/`: nur generische, tatsächlich implementierte Synchronisationsprimitive.
- `docs/`: Spezifikationen, Architekturentscheidungen und Verifikationsevidenz.

## 5. Architekturgrenzen und verbotene Duplikate

- Keine konkreten Hardwaretreiber im Kernel. PCI/PCIe-Erkennung, IRQ-Routing und DMA-Autorisierungsprimitive dürfen kernelintern sein; konkrete Gerätefunktionalität gehört in GlobusOS-Services.
- Keine zweite ABI-Definition unter `kernel/src/abi/`.
- Keine zweite AddressSpace-Implementierung im Prozess-Subsystem.
- Keine parallelen Isolation-/Enforcement-Implementierungen in Prozess- und Security-Modulen.
- Keine doppelte Syscall-Implementierung zwischen `arch/x86_64/` und `syscall/`.
- IPC-spezifische Wartelogik und generische Synchronisation dürfen nicht als konkurrierende Implementierungen geführt werden.
- `scheduler.rs` (DA-HEFT/Accelerator-/Lastverteilung) und `user_sched.rs` (Ring-3-Scheduling) behalten unterschiedliche Verantwortlichkeiten.
- Keine leeren Platzhalter als implementierte Capability-, IPC-, SMP- oder Init-Funktion deklarieren.

## 6. Aktueller belegter Strukturstand

Das M0-Audit erfasste 59 Rust-Dateien im Kernel-Quellbaum auf der Baseline. Das Crate hat zwei getrennte Kompilierungswurzeln: Library `src/lib.rs` und Boot-Binary `src/main.rs`. Beide besitzen eigene Moduldeklarationen; gleichnamige Module sind nicht automatisch dieselbe Implementierung. Eine Migration muss beide Graphen, cfgs, Makros und externe Verbraucher berücksichtigen.

Die vorhandenen M0-Dokumente enthalten die Dateiliste, Blob-SHAs, Manifest-/Toolchain-Befunde und bekannte externe Verbraucher. Ein vollständiger symbolgenauer Graph und eine reproduzierbare Boot-Baseline sind noch offen.

## 7. Reifegrad und offene Nachweise

| Bereich | Dokumentationsstatus | Implementierungs-/Verifikationsstatus |
|---|---|---|
| Library-/Binary-Modulwurzeln | inventarisiert | vollständige Abhängigkeitsclosure offen |
| Memory/AddressSpace | Ziel-Ownership definiert | Eindeutigkeit und vollständige Symbolanalyse offen |
| Capability/Security | Grenzen dokumentiert | vollständige CSpace-/Derivation-Evidenz offen |
| IPC | Modulbereich dokumentiert | Endpoint/Notification/Call/Reply-Semantik nicht pauschal als vollständig annehmen |
| SMP | Zielbereich benannt | AP-Startup/Per-CPU/IPI-Nachweis offen |
| Gerätetreiber | Service-Space-Grenze definiert | Modul-für-Modul-Klassifikation offen |
| Boot | Workflow-Vertrag dokumentiert | SHA-gematchte vollständige BIOS-/UEFI-/QEMU-Evidenz offen |

## 8. Änderungs- und Freigaberegel

Jede Architekturänderung muss enthalten: Motivation, betroffene Ownership, vorher/nachher-Abhängigkeitsgraph, ABI-/Boot-Auswirkung, Tests, exakten Commit-SHA und bekannte Residuals. Strukturmigrationen erfolgen erst nach M0-Abschluss, zunächst additiv und anschließend subsystemweise. Kein Merge allein aufgrund von `mergeable=true` oder grüner Teil-CI.

## 9. Referenzen

- `SHIVACORE_KERNEL_LAYOUT_MIGRATION.md`
- `SHIVACORE_KERNEL_LAYOUT_M0_INVENTORY.md`
- `SHIVACORE_KERNEL_LAYOUT_M0_CI_TREE_AUDIT.md`
- `SHIVACORE_KERNEL_LAYOUT_PR149_CI_FOLLOWUP_2026-12-01.md`
- Normative Architekturvorgaben: AD-012/AD-013 und SC-ARCH-001 bis SC-ARCH-010 (jeweils gegen aktuelle Standards-SSOT zu prüfen).
