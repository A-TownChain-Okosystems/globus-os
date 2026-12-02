# ShivaCore Kernel – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ShivaCore-Kernel`  
> Keine Implementierungs- oder Releasefreigabe.

## Verantwortung
Privilegierte Mechanismen für Isolation, Adressräume, Prozess-/Thread-Grundfunktionen, Syscall-Einstieg, IPC-Grundlagen, Interrupt-/Timerbehandlung und kontrollierte Hardwareprimitive.

## Modulbereiche
- Boot-/Architektur-Entry
- HAL und CPU-Architektur
- Speicherverwaltung und AddressSpace
- Prozess-/Thread-Grundmechanismen
- Syscall-Entry und Dispatcher
- Capability-/Autorisierungsmechanismen
- IPC-Kernmechanismen
- Interrupts und Timer
- Synchronisationsprimitive
- Kernel-Diagnostik

## Architekturgrenzen
- system/shivacore-api bleibt einzige ABI-SSOT
- GlobusOS konsumiert Kernelmechanismen über definierte ABI-/IPC-Grenzen
- Konkrete Gerätetreiber verbleiben im GlobusOS-Service-Space
- DA-HEFT-/Accelerator-Planung und Ring-3-Scheduling bleiben getrennt

## Prinzipien
- Minimale privilegierte TCB; Mechanismen im Kernel, Policy möglichst außerhalb.
- Eindeutige Implementierungs- und ABI-SSOT; keine parallelen Kernelmechanismen.
- Native Implementation First; Ownership und Abhängigkeiten vor Migration katalogisieren.
- Ist-Stand, Zielanforderung und Evidenz strikt trennen.

## Status
ARCHITECTURE_BASELINE / REVIEW REQUIRED. Die Modulbereiche sind ein fachlicher Katalog, kein Implementierungsnachweis. M0 bleibt gemäß bestehendem Audit PARTIAL; diese Dokumentation hebt keine Migrationssperre auf.

---
Governance: Änderungen mit Owner, Datum, Grund, betroffenen Standards und Evidence nachführen.