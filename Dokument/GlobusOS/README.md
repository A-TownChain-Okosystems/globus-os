# GlobusOS – Dokumentationsbereich

**Architekturrolle:** vollständiges Betriebssystem oberhalb des ShivaCore-Microkernels.

Hierher gehören Systemarchitektur, Service-Space, User-Space, Init-/Service-Management, Geräteintegration, Storage/VFS, Netzwerk, Grafik/Audio, Identität, Login, Updates, Recovery, Hardware-Kompatibilität, Desktop und OS-Integration.

## Verbindliche Grenzen
- GlobusOS nutzt ShivaCore; es ist keine zweite Kernelimplementierung.
- Konkrete Gerätetreiber und komplexe Hardwaredienste gehören in den Service-Space.
- Kernelmechanismen und OS-Policy sind getrennt zu halten.
- Wallet-, Blockchain-, VM-, Sprach- und Aurora-Integrationen erfolgen über definierte Schnittstellen und erzeugen keine Duplikate ihrer SSOTs.

## Geplante Dokumentgruppen
`architecture/`, `services/`, `hardware/`, `security/`, `identity/`, `userland/`, `audits/`, `evidence/`.
