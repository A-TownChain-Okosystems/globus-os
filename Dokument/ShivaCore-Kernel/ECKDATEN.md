# ShivaCore Kernel – Eckdaten

- Rolle: Microkernel.
- Kernel-SSOT: globus-os/modules/atc-shivacore/kernel/.
- ABI-SSOT: system/shivacore-api.
- Library- und Boot-Binary-Compile-Roots sind getrennt zu inventarisieren.
- M0 ist laut bestehendem Audit PARTIAL; M1/M2 bleiben bis zum Gate BLOCKED.

## Verbindliche Prüffelder
Target-Architekturen, ABI-Version, Boot-Protokoll, Memory-Layout, CPU-Features, Compile-Roots, Feature-Flags und unterstützte Konfigurationen jeweils mit Quelle, exaktem SHA und Test-Evidence dokumentieren. Historische Auditwerte nicht als aktuellen Status übernehmen.