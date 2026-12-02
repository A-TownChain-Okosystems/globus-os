# GlobusOS – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `GlobusOS`  
> Keine Implementierungs- oder Releasefreigabe.

## Schutzziele und Trust Boundaries
- Service-Isolation und minimale Capabilities
- Treiber und Geräteprotokolle außerhalb des Kernel-TCB
- Identity-/Session- und Wallet-Schlüsselgrenzen
- Signed Packages, Update-Authentizität und Rollback-Schutz
- Netzwerk-Policy, IPC-Autorisierung und Auditierbarkeit
- Secure Boot/TPM/IOMMU als offene Hardware-/E2E-Evidence-Gates

## Threat Model
Bedrohungen umfassen kompromittierte User-Apps, fehlerhafte/kompromittierte Treiber, bösartige Geräte, manipulierte Pakete/Updates, gestohlene Identitäts-/Wallet-Geheimnisse und fehlerhafte Service-Abhängigkeiten.

Für jeden Service: Asset, Angreiferfähigkeiten, IPC-/Device-Einstiegspunkte, Capability-Matrix, Isolation, Secret-Lifecycle, Audit, Update-/Rollback- und Recovery-Verhalten festlegen.

Status: SECURITY_BASELINE / ENFORCEMENT_EVIDENCE_OPEN. Secure Boot, IOMMU, NVMe-Persistenz, Ethernet/TCP-IP und Hardware-Key-Custody sind nicht durch diese Baseline als implementiert bestätigt.

---
Governance: Änderungen mit Owner, Datum, Grund, Standardsreferenzen und SHA-gebundener Evidence nachführen.