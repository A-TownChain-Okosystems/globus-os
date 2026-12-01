# ATCLang – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| ATCLANG-001 | ATCLang ist Compiler-/Sprachschicht, nicht Blockchain oder VM. | INHERITED_PENDING_SSOT_REVIEW |
| ATCLANG-002 | Das Bytecodeziel ist die kanonische ATC-VM; keine konkurrierende Instruktionsdefinition. | INHERITED_PENDING_SSOT_REVIEW |
| ATCLANG-003 | Compileroptimierungen dürfen beobachtbare deterministische Semantik nicht verändern. | INHERITED_PENDING_SSOT_REVIEW |
| ATCLANG-004 | System-/Konsens-TCB-Sprachen und Tooling-Sprachen müssen durch normative Standards getrennt werden. | INHERITED_PENDING_SSOT_REVIEW |
| ATCLANG-005 | Sprachänderungen benötigen Spec-Version, Kompatibilitätsregeln und Conformance-Suite. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Regeln
Normative Sprachentscheidungen benötigen Version, Grammatik-/Semantikänderung, Migrations-/Kompatibilitätsregeln, Compiler-/VM-Auswirkung, Security Review und Conformance-Evidence. Unbestätigte Designannahmen bleiben PROPOSED oder INHERITED_PENDING_SSOT_REVIEW.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.