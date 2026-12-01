# GlobusOS – Architecture Tree

```text
Dokument/GlobusOS/
├── 00-Governance/
├── 01-Architecture/
├── 02-ShivaCore/
├── 03-System/
├── 04-Security/
├── 05-Runtime/
├── 06-Hardware/
├── 07-Interfaces/
├── 08-Dependencies/
├── 09-Decisions/
├── 10-Testing/
└── DOKUMENTATIONSINDEX.md
```

## Drei synchronisierte Sichten
1. **Source Tree:** tatsächliche Rust-Pakete und Implementierungen. Bestehende Packages bleiben erhalten, bis ein Audit Änderungen freigibt.
2. **Architecture Tree:** Layer, Verantwortlichkeiten, Ownership, Grenzen und Abhängigkeiten.
3. **Documentation Tree:** Spezifikationen, ADRs, Teststrategie und Evidence-Referenzen.

## Verbindliche Grenzen
- ShivaCore: Microkernel und zentrale TCB.
- GlobusOS: Betriebssystem, Services, Treiber und Userland.
- A-TownChain: eigenständige Blockchain, keine Kernel-Komponente.
- KAI-OS: übergeordnete kryptografische KI-Betriebssystemarchitektur, keine zweite Kernelimplementierung.

## Bekannte SSOT-Anker
- Kernel: `modules/atc-shivacore/kernel/`
- ABI: `system/shivacore-api/`
- Memory/Process/IPC/Security/Runtime: vorhandene Packages unter `system/`; genaue Kernel-/User-Space-Grenzen sind symbolweise zu belegen.

## Reifegrad
Diese Struktur ist eine Dokumentationsbaseline. Sie bestätigt keine vollständige Implementierung, Service-Isolation, Hardwarekompatibilität, Secure Boot oder Boot-to-Login-Verifikation.