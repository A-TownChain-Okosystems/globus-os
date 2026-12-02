# ATCLang – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Keine zusätzliche normative Freigabe durch dieses Register.

| ID | Leitplanke | Status |
|---|---|---|
| ATCLANG-001 | ATCLang ist Sprache und Compiler, nicht Blockchain oder kanonische VM. | INHERITED_PENDING_SSOT_REVIEW |
| ATCLANG-002 | ATCB v1 ist das durch ATC-BC-001 eingefrorene Bytecodeformat. | FROZEN_REFERENCE |
| ATCLANG-003 | Compileroptimierungen müssen deterministisch und semantikerhaltend sein. | BASELINED_PENDING_CONFORMANCE |
| ATCLANG-004 | Rust ist gemäß ATC-STD-100 v2.0.0 Compiler-/Toolchain-Sprache; ATCLang ist Anwendungssprache. | APPROVED_BY_ATC_STD_100_V2 |
| ATCLANG-005 | ATC-VM bleibt alleinige kanonische Contract-Ausführungsautorität. | ARCHITECTURE_BOUNDARY / E2E_OPEN |
| ATCLANG-006 | atclang und a-townchain/ai/atclang benötigen eine eindeutige Mirror-/SSOT-Regel. | OPEN_P0 |
| ATCLANG-007 | ATC-IR, ABI, Stdlib, Gas und Execution Contract bleiben bis zum Spec-Freeze Drafts. | OPEN |
| ATCLANG-008 | Lokaler Stack-Interpreter in atc-core ist keine automatische Freigabe einer zweiten Produktions-VM. | OPEN_ROLE_CLASSIFICATION |
| ATCLANG-009 | ATCA-Artifact und ATCE/0x02 Envelope müssen normativ abgeglichen werden. | OPEN_P1 |

Jede neue Architekturentscheidung benötigt Kontext, Entscheidung, Alternativen, Folgen, betroffene Standards, Owner, Datum, Migrationsplan und Evidence. Ein Eintrag hier ändert keinen Standard. Normative Konflikte müssen über atc-standards gelöst werden.
