# ATCLang – Dokumentations- und Entwicklungsphasen

> Status: PLAN / NO CODE CHANGE AUTHORIZATION

| Phase | Schwerpunkt | Ergebnis / Gate |
|---|---|---|
| 0 | Read-only Repository-Audit | Branch, HEAD, Tree, Workspace, Ownership und Evidence vollständig |
| 1 | SSOT-/Mirror-Reconciliation | atclang gegenüber a-townchain/ai/atclang verbindlich zugeordnet |
| 2 | Sprachspezifikation | Grammar, Syntax, Semantik und Typregeln konform |
| 3 | Frontend | Lexer/Parser/AST mit negativen Tests und Source Maps |
| 4 | Semantic Engine | Name/Type/Effect/Ownership-Verträge und Diagnosen |
| 5 | ATC-IR | Spec-Freeze, Validator, Serialisierung, Golden Vectors |
| 6 | Backend und ATCB | deterministisches Lowering, ATCB-v1-Vektoren, unabhängige Verifikation |
| 7 | ATC-VM-Integration | kanonischer VM-Verifier und E2E-Ausführung; kein zweiter VM-Owner |
| 8 | ABI, Artefakt, Stdlib, Host, Gas | eingefrorene Verträge, Capability- und Ressourcen-Enforcement |
| 9 | Security und Determinismus | Fuzzing, Mutation, Differential, Reproducible Builds, unabhängiges Audit |
| 10 | Developer Tooling | CLI, Formatter, Linter, LSP, Debug-Metadaten, Package Tooling |
| 11 | Release | vollständige Conformance, Kompatibilitätsmatrix, signierte Artefakte und Freigabe |

## Gate-Regeln
Keine Phase wird allein durch Dokumentation geschlossen. Jede Phase benötigt Owner, normative Referenz, Source-Pfade/Symbole, Tests, exakten Commit-SHA und Evidence. P0-Findings blockieren abhängige Implementierung. Contract-E2E ist erst nach ATCB-, ABI-, VM-, Gas-, Host- und State-Transition-Konformität zulässig. Self-hosting ist kein Startkriterium.
