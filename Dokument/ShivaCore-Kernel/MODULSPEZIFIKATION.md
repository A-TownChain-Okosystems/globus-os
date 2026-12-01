# ShivaCore Kernel – Modulspezifikation

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ShivaCore-Kernel`  
> Keine Implementierungs- oder Releasefreigabe.

## Fachlicher Modul-Katalog
| Modulbereich | Verantwortung | Ownership |
|---|---|---|
| Boot-/Architektur-Entry | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| HAL und CPU-Architektur | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Speicherverwaltung und AddressSpace | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Prozess-/Thread-Grundmechanismen | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Syscall-Entry und Dispatcher | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Capability-/Autorisierungsmechanismen | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| IPC-Kernmechanismen | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Interrupts und Timer | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Synchronisationsprimitive | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |
| Kernel-Diagnostik | Kernelmechanismus im jeweiligen Scope | TO_BE_MAPPED |

## Bindende Grenzen
- system/shivacore-api bleibt einzige ABI-SSOT
- GlobusOS konsumiert Kernelmechanismen über definierte ABI-/IPC-Grenzen
- Konkrete Gerätetreiber verbleiben im GlobusOS-Service-Space
- DA-HEFT-/Accelerator-Planung und Ring-3-Scheduling bleiben getrennt

## Pflichtfelder je Modul
Modul-ID, Owner, kanonischer Pfad/Crate, öffentliche Symbole, ABI-Version, direkte/transitive Abhängigkeiten, cfg/Features/Targets, externe Consumer, Lifecycle, Fehlervertrag, Tests, Source-HEAD und Blob-SHA.

## Migration Gate
Beide Kompilierungswurzeln (Library und Boot-Binary), Makros, generierte Inputs, Tests und externe Consumer müssen vollständig erfasst sein. Ungeklärte Ownership bedeutet BLOCKED. Keine leeren Platzhalter als implementierte Funktionen.

---
Governance: Änderungen mit Owner, Datum, Grund, betroffenen Standards und Evidence nachführen.