# GlobusOS – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `GlobusOS`  
> Keine Implementierungs- oder Releasefreigabe.

## Vorgesehene Kanten
1. ShivaCore über system/shivacore-api und definierte IPC-/Capability-Verträge
2. Hardware über HAL, Bus- und Geräte-Service-Schnittstellen
3. Anwendungen über dokumentierte GlobusOS-APIs/SDKs
4. ATC-Wallet, Blockchain, VM, ATCLang und Aurora über ihre jeweiligen Schnittstellen/SSOTs

## Schichtregeln
- Services konsumieren Kernelmechanismen; Kernel konsumiert keine GlobusOS-Policy.
- Service-to-service-Abhängigkeiten müssen explizit und geordnet sein.
- Bootkritische Dienste, optionale Dienste und Recovery-Abhängigkeiten separat modellieren.
- Hardware-Backends, Treiber, Userland-Clients und SDKs als getrennte Knoten erfassen.

Status: DOMAIN_GRAPH_BASELINED / PACKAGE_AND_RUNTIME_GRAPH_OPEN. Benötigt werden Package-/Cargo-Graph, IPC-Edges, Service-Manifest-Edges, Feature-/Target-Edges, Zyklusbericht und SHA-gebundenes Graphartefakt.

---
Governance: Änderungen mit Owner, Datum, Grund, Standardsreferenzen und SHA-gebundener Evidence nachführen.