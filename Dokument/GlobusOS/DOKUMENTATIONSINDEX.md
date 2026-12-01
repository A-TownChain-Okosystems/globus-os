# GlobusOS – Dokumentationsindex

> Status: ARCHITECTURE BASELINE / REVIEW REQUIRED · Keine Implementierungs- oder Releasefreigabe.

Die GlobusOS-Architektur ist in fachliche Dokumentationsunterordner gegliedert. Diese Struktur beschreibt Verantwortlichkeiten und Nachweise; sie ist keine Anweisung, den Source Tree parallel umzubauen.

## Dokumentationsbereiche
- [00 Governance](00-Governance/README.md) – Prinzipien, Regeln, Ownership
- [01 Architecture](01-Architecture/README.md) – Systemarchitektur, Layer, Module, Grenzen
- [02 ShivaCore](02-ShivaCore/README.md) – Kernel, ABI, Syscalls, IPC, Capabilities
- [03 System](03-System/README.md) – Memory, Process, Scheduler, Drivers, Storage, Filesystem, Network
- [04 Security](04-Security/README.md) – Security, Threat Model, Isolation, Secure Boot, Key Management
- [05 Runtime](05-Runtime/README.md) – Runtime, Service-/Process-Lifecycle, Initialization
- [06 Hardware](06-Hardware/README.md) – HAL, CPU, SMP, PCIe, NVMe, Compatibility
- [07 Interfaces](07-Interfaces/README.md) – API, ABI, IPC protocols, driver interfaces
- [08 Dependencies](08-Dependencies/README.md) – Dependency graph, build and external dependencies
- [09 Decisions](09-Decisions/README.md) – ADR index and decision governance
- [10 Testing](10-Testing/README.md) – Test strategy, boot, security and hardware evidence

## Bestehende Übersichtsseiten
- [Gesamtarchitektur](GESAMTARCHITEKTUR.md)
- [Modulspezifikation](MODULSPEZIFIKATION.md)
- [Abhängigkeitsgraph](ABHAENGIGKEITSGRAPH.md)
- [Security-Modell](SECURITY_MODELL.md)
- [Runtime](RUNTIME.md)
- [Layer](LAYER.md)
- [Grenzen](GRENZEN.md)
- [Eckdaten](ECKDATEN.md)
- [Benötigte Funktionen](BENOETIGTE_FUNKTIONEN.md)

## SSOT-Grenzen
- ShivaCore Kernel: `modules/atc-shivacore/kernel/`
- Kernel ABI: `system/shivacore-api/`
- Bestehende Systempakete: `system/*` gemäß Root-`Cargo.toml`
- Boot image builder: `modules/atc-shivacore/boot` bleibt wegen Nightly-Anforderung aus dem Stable Workspace ausgeschlossen.

A-TownChain bleibt eigenständige Blockchain. KAI-OS ist die übergeordnete kryptografische KI-Betriebssystemarchitektur und keine zweite Kernelimplementierung.

## Status und nächste Prüfung
Die Unterdokumente sind Architektur- und Prüfbaselines. Source-/Symbolinventare, normative Klauselreferenzen, vollständige Dependency-/Runtime-Graphs und SHA-gebundene E2E-Evidence sind noch zu ergänzen. Geplante Funktionen werden nicht als implementiert ausgewiesen.