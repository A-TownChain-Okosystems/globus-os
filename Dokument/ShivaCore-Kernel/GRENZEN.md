# ShivaCore Kernel – Grenzen

- Keine GlobusOS-Service-, Desktop-, Package- oder Userland-Policy im Kernel.
- Keine Blockchain-, VM-, Aurora- oder Genesis-Fachlogik.
- Keine zweite ABI neben system/shivacore-api.
- Konkrete Gerätetreiber verbleiben im GlobusOS-Service-Space; Kernel stellt nur notwendige Discovery-/IRQ-/DMA-Primitive bereit.
- scheduler.rs (DA-HEFT/Accelerator) und user_sched.rs (Ring-3) behalten getrennte Aufgaben.

## Change Control
Grenzänderungen benötigen Architekturentscheidung, SSOT-Abgleich, Threat-/Dependency-Analyse, Migrationsplan und SHA-gebundene Tests. Ungeklärte Ownership bedeutet BLOCKED.