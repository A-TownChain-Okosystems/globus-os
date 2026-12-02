# Architekturregeln

1. Keine zweite Kernel-, Syscall-, ABI-, IPC-, Capability- oder AddressSpace-Implementierung.
2. Kernelmechanismen und OS-Policy trennen.
3. Treiber und komplexe Geräteprotokolle grundsätzlich in Service-Space; Kernel-HAL/Bus-Erkennung/IRQ/DMA nur gemäß ShivaCore-Vertrag.
4. Kein Modul allein aufgrund eines Zielbaums anlegen.
5. Source-Moves erst nach Ownership-, Consumer-, Build- und CI-Referenzprüfung.
6. Architekturänderungen nur nach aktuellem Branch-/HEAD-Audit.
7. CI grün ist nicht E2E_VERIFIED oder VERIFIED.
8. Normative Vertragsänderungen benötigen ADR, Standards-SSOT-Abgleich und Migration.
9. A-TownChain, ATC-VM, ATCLang, Aurora-AI und Genesis Engine bleiben getrennte Fachdomänen.