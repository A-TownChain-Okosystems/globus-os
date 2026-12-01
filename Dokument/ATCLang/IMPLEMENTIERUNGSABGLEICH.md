# ATCLang – Implementierungsabgleich und Repository-Baseline

> Audittyp: READ-ONLY  
> Dokumentationsstand: 2026-12-01  
> Kein Source-Code geändert.

## 1. Geprüfte Stände
| Quelle | Branch/Revision | Befund |
|---|---|---|
| atclang | main / 516482abbfa93196ed44ed4c718d63ca43654d5f | eigenständige Rust-Toolchain-Quelle |
| atc-standards | main / 5ef28537b8d076dd9548b86ca53819d869a34d1a | normative Governance-/Sprachstandards |
| a-townchain | main / bd79758a6045bef09472e2dc1fce98551f15fb04 | Monorepo-Mirror unter ai/atclang |
| globus-os | PR #149 / 349ce85861612b895aa6ecc04d96cea6fa521d23 | Zielbranch dieser Architektur-Dokumentation |

## 2. Eigenständiges atclang-Repository
Der rekursive Tree enthält 141 Dateien. Aktive Rust-Kernpfade umfassen lexer.rs, parser.rs, ast.rs, ir.rs, lower.rs, bytecode.rs, artifact.rs, vm.rs und main.rs unter crates/atc-core/src. Ein separater Optimizer-Crate ist im aktuellen Tree nicht vorhanden.

## 3. Monorepo-Mirror-Divergenz
a-townchain/ai/atclang enthält 151 Dateien: 141 Pfade existieren auch im eigenständigen atclang-Repository; 127 gemeinsame Dateien besitzen identische Blob-SHAs; 14 gemeinsame Dateien unterscheiden sich; 10 Dateien existieren nur im Mirror.

Abweichende gemeinsame Dateien: CHANGELOG.md, STATUS.md, crates/atc-core/src/ast.rs, lexer.rs, lib.rs, lower.rs, main.rs, parser.rs, tests/cli.rs, tests/contract_e1_failclosed.rs, docs/ENGINEERING_AUDIT.md, docs/EXECUTION_STATE_MODEL.md, docs/reference/python/src-atclang.md und examples/atc8300.atc.

Zusätzliche Mirror-Dateien: VENDORED.md, crates/atc-core/src/abi.rs, project.rs, semantics.rs, storage.rs, types.rs, tests/cli_contract_rejection.rs, contract_lowering.rs, contract_sources.rs und specs/language/GENERIC-STRUCTS-CANDIDATE.md.

Synchronisationsrichtung und Freigabeautorität zwischen beiden Bäumen müssen formal bestätigt werden. Bis dahin darf der Mirror nicht ungeprüft als Implementierungs-SSOT verwendet werden.

## 4. Normative Baseline
- ATC-STD-100 v2.0.0: Rust für Systems-/Security-/Consensus-/Execution-TCB; ATCLang für native Anwendungsschicht; Compiler/Toolchain Rust-first.
- ATC-STD-201 v1.0.1 und ATC-STD-202 v1.2.0: Repository-Struktur, Klassifikation, Ownership und Abhängigkeitsrichtung.
- ATC-BC-001 v1.0.0-FROZEN: ATCB v1.
- ATC-IR-001 v0.1.0-DRAFT: IR nicht eingefroren.
- ATC-ABI-001, ATC-STDLIB-001 und ATCB-ATVM-EXECUTION-001 v0.1.0-DRAFT: Schnittstellen nicht vollständig normiert.

## 5. Implementierungsstatus
Language Spec G1: laut Spezifikation PASSED. Semantics Spec G2: laut Spezifikation accepted; vollständige Rust-Implementierung nicht nachgewiesen. ATCB v1: Format frozen; strukturelle Verifikation für die Teilmenge vorhanden. IR: Draft. Contract Support: laut STATUS.md null; E1 lehnt Contract-Quellen fail-closed ab. ATC-VM-Integration: Release-Gate OPEN. Stdlib, ABI, Gas, Capabilities, State Transition, Fuzzing, Reproducible Builds und unabhängiges Security Audit: offene Gates.

## 6. CI-Snapshot
Auf atclang-HEAD 516482abbfa93196ed44ed4c718d63ca43654d5f wurden vier erfolgreiche Runs vom 30.11.2026 gefunden: Code Quality, Cargo Update, Cargo Security Audit und CodeQL. Ein vollständiger Test-/Conformance-Run auf diesem exakten HEAD wurde in der abgefragten Run-Liste nicht nachgewiesen. Keine Aussage über nicht abgefragte oder spätere Runs.

## 7. Schlussfolgerung
Architektur-Baseline dokumentierbar, aber keine Produktionsfreigabe. Vor Umsetzung sind Mirror-Drift, Ausführungsgrenze, Artefaktformat, IR-/ABI-/Gas-Spezifikationen und aktuelle Conformance-Evidence zu schließen.
