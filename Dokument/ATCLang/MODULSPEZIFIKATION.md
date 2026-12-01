# ATCLang – Modulspezifikation

> Status: INITIAL_BASELINE / SOURCE MAPPING PARTIAL  
> Keine Sprach-/Compilerfreigabe.

| Modulbereich | Source-Baseline | Verantwortung | Status |
|---|---|---|---|
| Lexer | crates/atc-core/src/lexer.rs | Tokenisierung | vorhanden |
| Parser | crates/atc-core/src/parser.rs | Syntaxanalyse | vorhanden; Konformität offen |
| AST | crates/atc-core/src/ast.rs | Syntaxrepräsentation | vorhanden |
| Semantik/Typen | normative specs/semantics; Rust-Mapping offen | Namens-/Typ-/Effektprüfung | PARTIAL / MAPPING OPEN |
| IR | crates/atc-core/src/ir.rs | Backend-neutrale Darstellung | vorhanden; ATC-IR-001 Draft |
| Lowering | crates/atc-core/src/lower.rs | AST/IR zu Bytecode-Teilmenge | eingeschränkt |
| Optimierung | kein separater Optimizer-Pfad im Standalone-Tree nachgewiesen | semantikerhaltende Optimierung | NOT MAPPED |
| Bytecode | crates/atc-core/src/bytecode.rs | ATCB v1 Encoding/Verifier-Baseline | vorhanden |
| Artefakt | crates/atc-core/src/artifact.rs | Artefaktvalidierung | vorhanden; Vertrag Draft |
| Lokaler Interpreter | crates/atc-core/src/vm.rs | lokale Teilmengenausführung | Rolle muss begrenzt werden |
| Standardbibliothek | specs/stdlib und native bindings | standardisierte APIs | Draft / partial |
| CLI | crates/atc-core/src/main.rs | Compiler-CLI | vorhanden |
| ATC-VM | separate kanonische VM unter a-townchain/components/vm | Contract-Ausführung | E2E-Integration OPEN |

## Pflichtfelder je Modul
Normative Spec-ID/Version, Source-Pfad, Symbole, Blob-SHA, Owner, Verbraucher, Feature-/Target-Bedingungen, öffentliche API, Fehlervertrag, Security-Invarianten, Tests, Actions-Evidence und Artefakt-Hash.

## Ownership-Regeln
Genau eine kanonische Compilerimplementierung und eine kanonische ATC-VM-Ausführungsautorität. Keine parallele ABI-, Bytecode- oder Host-API-Definition. Mirror-Dateien sind keine eigenständige Ownership. Ein vorhandener Source-Pfad belegt nur Existenz, nicht Vollständigkeit oder Reifegrad.
