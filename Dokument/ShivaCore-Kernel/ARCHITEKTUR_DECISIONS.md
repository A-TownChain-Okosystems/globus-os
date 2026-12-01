# ShivaCore Kernel – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ShivaCore-Kernel`  
> Keine Implementierungs- oder Releasefreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| SC-KERNEL-001 | ShivaCore bleibt Microkernel; GlobusOS ist das vollständige OS. | INHERITED_PENDING_SSOT_REVIEW |
| SC-KERNEL-002 | system/shivacore-api bleibt einzige ABI-SSOT. | INHERITED_PENDING_SSOT_REVIEW |
| SC-KERNEL-003 | Konkrete Gerätetreiber verbleiben im GlobusOS-Service-Space. | INHERITED_PENDING_SSOT_REVIEW |
| SC-KERNEL-004 | scheduler.rs (DA-HEFT/Accelerator) und user_sched.rs (Ring-3) behalten getrennte Verantwortlichkeiten. | INHERITED_PENDING_SSOT_REVIEW |
| SC-KERNEL-005 | Keine Quellmigration vor Abschluss M0; M0 PARTIAL / M1-M2 BLOCKED laut bestehendem Audit. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Lifecycle
PROPOSED → IN_REVIEW → ACCEPTED oder REJECTED; ersetzte Entscheidungen werden SUPERSEDED. ACCEPTED erfordert normative Quelle, Version, Klausel, Autorität, Freigabe und Datum.

## Pflichtfelder
Kontext, Problem, Alternativen, Entscheidung, Konsequenzen, Security-/Dependency-/Migration-Auswirkungen, Owner, Reviewer, Standardsreferenz und Evidence. Unbestätigte AD-012/AD-013- oder SC-ARCH-Referenzen dürfen nicht stillschweigend als verifiziert markiert werden.

---
Governance: Änderungen mit Owner, Datum, Grund, betroffenen Standards und Evidence nachführen.