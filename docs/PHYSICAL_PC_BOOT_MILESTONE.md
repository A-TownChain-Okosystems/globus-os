---
document_id: ATC-DOC-GLOOS-PHY-BOOT-001
title: "GlobusOS Physical PC Boot & Hardware Enablement — Meilenstein G0–G11"
version: 1.0.0
status: active
owner: A-TownChain-Okosystems
copyright: Michael Wroblewski
license: Apache-2.0
created: 2026-12-19
updated: 2026-12-19
standard: ATC-STD-MD-001
baseline_branch: os-architecture
baseline_commit: 4bb01acc4c953fa26d745a2ccb10f66348183c8d
---

# GlobusOS Physical PC Boot & Hardware Enablement

## 1. Zweck und Geltungsbereich

Dieses Dokument legt die verbindliche Entwicklungsreihenfolge **G0–G11** für den Weg
von einem in QEMU startenden Kernel zu einem auf einem physischen x86-64-PC
installierbaren, bedienbaren und betreibbaren Betriebssystem fest, und es definiert je
Phase ein Abnahmekriterium.

Es ist ein **Phasen- und Abnahmeplan**. Es ist kein Reifegradnachweis, keine
Kompatibilitätszusage und keine Aussage darüber, dass eine Phase bereits erreicht ist.

## 2. Verhältnis zu den bestehenden Dokumenten

| Dokument | Rolle |
|---|---|
| [`HARDWARE_QUALIFICATION_MATRIX.md`](HARDWARE_QUALIFICATION_MATRIX.md) | Normativ für Test-IDs, Evidenzstatus und Release-Stufen (L0–L5). |
| [`OS_STANDARD_COMPONENTS.md`](OS_STANDARD_COMPONENTS.md) | Komponentenabdeckung und Trust-Boundaries. |
| [`GLOBUSOS_EVIDENCE_BACKED_GAP_MATRIX.md`](GLOBUSOS_EVIDENCE_BACKED_GAP_MATRIX.md) | Lückenliste mit Evidenzanforderungen. |
| [`../ROADMAP.md`](../ROADMAP.md) | Arbeitspakete, die diese Phasen abarbeiten. |
| [`SYSTEM_ARCHITECTURE.md`](SYSTEM_ARCHITECTURE.md) | Schichtung Hardware → HAL → TCB → IPC/Capabilities → GlobusOS. |

Bei Widerspruch gilt die Qualifikationsmatrix für Test-IDs, Evidenzstatus und
Release-Stufen; dieses Dokument legt nur die **Reihenfolge** und die **Abnahme je
Phase** fest.

## 3. Grundsatz

Entwickelt wird nicht ein Kernel, der in einer virtuellen Maschine startet, sondern
ein eigenständiges Betriebssystem, das auf einem physischen PC installiert, gestartet,
bedient und langfristig betrieben werden kann. Daraus folgen vier Regeln:

1. **QEMU ist kein Hardware-Nachweis.** Ein grüner QEMU-Lauf belegt die Bootkette in
   dieser QEMU-Konfiguration, nicht die Kompatibilität mit realer Intel- oder
   AMD-Hardware.
2. **Erkennung ist kein Treiber.** Ein Gerät im Inventar ist nicht initialisiert, und
   ein initialisiertes Gerät hat noch keinen Datentransfer geleistet.
3. **Keine zweite Kernel- oder Treiberimplementierung.** ShivaCore bleibt die einzige
   Kernel-/HAL-Quelle; Gerätezugriff läuft über die Geräte- und Treiberschicht, nie
   am Capability-Boundary vorbei.
4. **Desktop zuletzt.** Grafik, Login und Anwendungen folgen erst, wenn G0–G6 auf
   echter Hardware belegt sind.

## 4. Die zehn Komponenten und ihr kanonischer Ort

„Stand“ bezeichnet den Zustand im Quellbaum an `baseline_commit`, geprüft am
19.12.2026. Ein Stand in dieser Spalte ist eine Quelltext-Aussage, kein Testnachweis.

| Nr. | Komponente | Kanonischer Ort | Stand |
|---|---|---|---|
| 1 | Firmware (UEFI/BIOS) | `modules/atc-shivacore/boot` (bootloader 0.11, BIOS- und UEFI-Image) | IMPLEMENTIERT für QEMU; echte Firmware nicht getestet |
| 2 | Bootloader | `modules/atc-shivacore/boot`, `modules/atc-bootloader` | IMPLEMENTIERT |
| 3 | Kernel | `modules/atc-shivacore/kernel` | IMPLEMENTIERT bis Ring 3 |
| 4 | HAL | `kernel/src/hal`, `apic.rs`, `ioapic.rs` | TEILWEISE: LAPIC/IOAPIC, kein AP-Start |
| 5 | Gerätetreiber | `system/devices` (Verträge und Modelle), `modules/atc-drivers` | VERTRAG: kein hardwaregebundener Treiber |
| 6 | Speicherverwaltung | `kernel/src/vmm.rs`, `addr_space.rs`, `allocator.rs`, `memory.rs` | IMPLEMENTIERT für Paging und Heap; physische Kartenvalidierung und Isolationstechniken offen |
| 7 | Prozessverwaltung | `kernel/src/process.rs`, `scheduler.rs`, `user_sched.rs`, `spawn.rs` | IMPLEMENTIERT: Scheduler und Ring-3-Prozesse |
| 8 | Dateisystem | `kernel/src/atcfs.rs`, `vfs.rs`, `ramdisk.rs` | TEILWEISE: Ramdisk und ATCFS, kein persistenter Block-Backend |
| 9 | Userspace | `modules/atc-shivacore/init_program`, `modules/atc-globus-shell`, `system/runtime` | TEILWEISE: Init-ELF und Shell-Modul, kein Supervisor mit Diensteverwaltung auf Hardware |
| 10 | Benutzeroberfläche | `kernel/src/framebuffer.rs`, `modules/atc-globus-desktop`, `modules/atc-shivacore/greeter` | TEILWEISE: Textkonsole und Tastatureingabe; Login-Fenster im Bootlauf nicht erreichbar |

Beleg für die letzten beiden Zeilen: [`BOOT_TO_LOGIN_TEST-2026-11-14.md`](BOOT_TO_LOGIN_TEST-2026-11-14.md)
(lokaler QEMU-Lauf auf `8c2fe5a`: acht von acht Meilensteinen bis `USER-001 entering`,
kein Anmeldebildschirm).

## 5. Bootkette

Die Kette muss in dieser Reihenfolge funktionieren; jede Stufe ist ein eigener
Nachweis.

```text
Power-on
  -> UEFI-Initialisierung
  -> Bootloader
  -> Kernel-Start
  -> Hardware-Erkennung (ACPI, PCIe, Speichergeräte)
  -> Systemdienste und Treiber
  -> Root-Dateisystem
  -> Login
  -> Desktop
```

## 6. Phasen G0–G11

„Abnahme“ nennt das Kriterium, „Nachweis“ die Gate-IDs der Qualifikationsmatrix.

| Phase | Ziel | Abnahme | Nachweis | Stand |
|---|---|---|---|---|
| **G0** | UEFI-Bootkette | Kernel wird auf dem Referenzgerät reproduzierbar geladen, mindestens drei Läufe, gleicher Image-Hash | `BOOT-001` | OFFEN auf Hardware; in QEMU IMPLEMENTIERT |
| **G1** | Kernel-Initialisierung | CPU und Basismerkmale sicher dekodiert, GDT/IDT stehen, kein unerwarteter Fault | `CPU-001`, `CPU-002`, `IRQ-001` | in QEMU belegt; Hardware offen |
| **G2** | Speicherverwaltung | Speicherkarte validiert, Paging aktiv, reservierte Bereiche bleiben reserviert, Page-Fault-Pfad negativ getestet | `MEM-001` | in QEMU belegt; Hardware offen |
| **G3** | SMP/AP | Jeder erwartete Kern erreicht seinen Per-CPU-Ready-Zustand; kein Kern wird aus einer deklarierten Topologie gezählt | `SMP-001` | OFFEN: keine INIT-SIPI-Sequenz im Kernel; `system/devices/src/smp.rs` ist ein Vertrag |
| **G4** | PCIe und ACPI | Busse, Brücken und Multifunktionsgeräte begrenzt enumeriert, BARs und MSI/MSI-X geprüft, fehlerhafte Tabellen abgewiesen | `ACPI-001`, `PCI-001` | TEILWEISE: PCI-Scan, RSDP-/MCFG-Validierung; BAR-Programmierung und MSI offen |
| **G5** | NVMe und USB | SSD gelesen, geschrieben und geflusht inklusive Timeout-/Reset-Pfad; USB-Tastatur und -Maus liefern Ereignisse | `STORAGE-001`, `DEV-USB-001` | OFFEN: nur Verträge (`system/devices/src/nvme*.rs`), kein xHCI |
| **G6** | Prozessverwaltung | Ein Userspace-Prozess startet, läuft in Ring 3 und kehrt über den Syscall-Pfad zurück | `RING3-001`, `SCHED-001` | in QEMU belegt; Hardware offen |
| **G7** | Dateisystem | Root-Dateisystem wird eingebunden und überlebt einen Neustart | Persistenztest über Reboot | OFFEN: Ramdisk und ATCFS, kein Block-Backend |
| **G8** | Netzwerk | NIC sendet und empfängt, DHCP oder statische Adresse, Socket-Pfad Ende zu Ende | `DEV-NET-001`, Protokolltests | OFFEN: `system/net` ist Policy-Vertrag, kein Treiber und kein TCP/IP |
| **G9** | Grafik | Ausgabe über Framebuffer-Fallback, Modus gesetzt, Eingabe kommt an | `DEV-GPU-001` | TEILWEISE: Framebuffer-Textkonsole, PS/2-Eingabe |
| **G10** | Sicherheit | Secure Boot akzeptiert gültige und weist manipulierte Images ab, TPM-Messungen stimmen, DMA ist ohne IOMMU-Freigabe gesperrt | `SECURITY-001`, `TPM-001`, `DMA-001` | OFFEN: `dma_auth.rs` ist ein Autorisierungsmodell, keine Hardware-Isolation |
| **G11** | Desktop und Login | Benutzer meldet sich an, Sitzung startet, eine Anwendung läuft | Session- und Login-Test | OFFEN |

Die Reihenfolge ist bindend: eine Phase beginnt erst, wenn die vorherige ihr
Abnahmekriterium auf dem genannten Ziel erfüllt hat. Ausnahmen sind nur als ADR in
[`decisions/`](decisions/) zulässig.

## 7. Reifegrade

| Stufe | Aussage | Zulässiger Beleg |
|---|---|---|
| **M1** | Firmware startet den Kernel | QEMU oder physische Hardware |
| **M2** | Kernel, Speicher und Prozessverwaltung funktionieren | QEMU oder physische Hardware |
| **M3** | Wesentliche PC-Hardware funktioniert (SMP, PCIe, NVMe, USB) | nur physische Hardware |
| **M4** | Userspace, Dateisystem, Dienste und Netzwerk funktionieren | nur physische Hardware |
| **M5** | Login, Grafik, Eingabe und Anwendungen funktionieren | nur physische Hardware |

Ein Reifegrad ist erreicht, wenn alle Phasen, die er voraussetzt, mit gebundener
Evidenz auf der genannten Zielumgebung belegt sind. Ein erfolgreicher QEMU-Boot
begründet höchstens M1 und M2, und auch das nur ausdrücklich als QEMU-Beleg.

## 8. Nachweisvertrag

Jeder Lauf — CI oder physische Maschine — erzeugt ein Manifest nach
`globusos.hardware-evidence.v1` (Felder: siehe Qualifikationsmatrix §9) und trägt
`test_case_id`, `target_type=QEMU|PHYSICAL`, `source_sha`, `boot_image_sha256`,
`serial_log_sha256` und `result`. Statuswerte und ihre Bedeutung sind in
Qualifikationsmatrix §2 definiert; `PASS` gilt nur für das genannte Ziel.

## 9. Nächstes Arbeitspaket: G0 und G1 auf echter Hardware

1. UEFI-Image auf je einem Intel- und einem AMD-Referenzgerät starten und den
   Serienlog beziehungsweise USB-Debug erfassen.
2. Bootmedium, Boot-Eintrag und Firmware-Einstellungen dokumentieren und den Lauf
   dreimal wiederholen.
3. Fehlerbilder (kein Bild, kein Log, Reset) mit stabiler Signatur festhalten, statt
   sie als Umgebungsfehler zu verbuchen.
4. Danach G2 abschließen und G3 vorbereiten: ohne AP-Start bleibt SMP blockiert und
   damit auch jede Mehrkern-Aussage.

Nicht Teil dieses Pakets: Desktop, Netzwerk, GPU, Paketverwaltung.

## 10. Pflege

- Die Spalte „Stand“ ändert sich nur mit gebundener Evidenz (Commit-SHA, Lauf,
  Artefakt). Ein grüner CI-Lauf auf einem anderen SHA ist kein Beleg.
- Neue Testfälle und Gate-IDs werden ausschließlich in der Qualifikationsmatrix
  angelegt, nicht hier.
- Änderungen an der Phasenreihenfolge oder an einem Abnahmekriterium benötigen eine
  ADR in [`decisions/`](decisions/).
