# GlobusOS – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `GlobusOS`  
> Keine Implementierungs- oder Releasefreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| GLOBUSOS-001 | GlobusOS ist die OS-/Service-Schicht; keine zweite Kernelimplementierung. | INHERITED_PENDING_SSOT_REVIEW |
| GLOBUSOS-002 | Gerätetreiber und komplexe Hardwareprotokolle sind Service-Space-Verantwortung. | INHERITED_PENDING_SSOT_REVIEW |
| GLOBUSOS-003 | Kernelmechanismen und OS-Policy bleiben getrennt. | INHERITED_PENDING_SSOT_REVIEW |
| GLOBUSOS-004 | Aurora und Blockchain-Komponenten werden nicht in den Kernel-TCB verschoben. | INHERITED_PENDING_SSOT_REVIEW |
| GLOBUSOS-005 | Subsystemreife wird pro Komponente mit SHA-gebundener Evidenz bewertet. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Regeln
PROPOSED, IN_REVIEW, ACCEPTED, REJECTED, SUPERSEDED. ACCEPTED erfordert dokumentierte Autorität, Standardsreferenz mit Version/Klausel, Reviewer, Datum und Folgenanalyse.

Offene Entscheidungen zu Service-Supervision, Device Lifecycle, Update/Rollback, Secure Boot, TPM, IOMMU, Storage-Persistenz und Netzwerk-Stack sind nicht durch diese Datei vorweggenommen.

---
Governance: Änderungen mit Owner, Datum, Grund, Standardsreferenzen und SHA-gebundener Evidence nachführen.