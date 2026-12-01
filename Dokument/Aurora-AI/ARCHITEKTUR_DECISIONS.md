# Aurora-AI – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| AURORA-001 | Aurora-AI bleibt eigenständige Architekturdomäne, nicht Bestandteil des Blockchain-Konsenses oder ShivaCore-TCB. | INHERITED_PENDING_SSOT_REVIEW |
| AURORA-002 | Native Modell-/Runtime-Ownership bleibt eindeutig; keine unautorisierte Fremd-Runtime als SSOT. | INHERITED_PENDING_SSOT_REVIEW |
| AURORA-003 | Tool-Side-Effects benötigen explizite Autorisierung und nachvollziehbare Herkunft. | INHERITED_PENDING_SSOT_REVIEW |
| AURORA-004 | Memory braucht Owner, Provenance, Retention, Zugriffskontrolle und überprüfbare Löschpfade. | INHERITED_PENDING_SSOT_REVIEW |
| AURORA-005 | ModelHub-Adapter und Runtime-Tool-Execution benötigen jeweils eindeutige SSOT und versionierte Verträge. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Regeln
Model architecture, tokenizer, runtime backend, memory schema, tool authority, data retention and release signing decisions require owner, version, alternatives, risk assessment, provenance, evaluation impact and explicit approval. Keine Leitplanke wird ohne Quellenprüfung als ACCEPTED ausgegeben.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.