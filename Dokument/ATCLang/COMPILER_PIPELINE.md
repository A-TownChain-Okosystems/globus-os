# ATCLang – Compilerpipeline

> Status: IMPLEMENTATION BASELINE / FULL PIPELINE OPEN  
> Source HEAD: atclang main 516482abbfa93196ed44ed4c718d63ca43654d5f

## 1. Zielpipeline
1. Source- und Package-Ingestion
2. Lexer und Parser
3. AST-Aufbau und Source-Mapping
4. Namens- und semantische Prüfung
5. Typ-/Effektvalidierung
6. ATC-IR-Erzeugung
7. IR-Validierung
8. semantikerhaltende Optimierung
9. ATCB-v1-Codegenerierung
10. unabhängige Bytecode-/Artefaktvalidierung
11. Übergabe an die kanonische ATC-VM

## 2. Aktuelle Source-Zuordnung
| Verantwortung | Source-Pfad im atclang-Repository | Befund |
|---|---|---|
| Lexer | crates/atc-core/src/lexer.rs | vorhanden |
| Parser | crates/atc-core/src/parser.rs | vorhanden |
| AST | crates/atc-core/src/ast.rs | vorhanden |
| Lowering | crates/atc-core/src/lower.rs | eingeschränkte Teilmenge |
| IR | crates/atc-core/src/ir.rs | vorhanden; ATC-IR-001 Draft |
| Bytecode/Verifier | crates/atc-core/src/bytecode.rs | ATCB-v1-Baseline |
| Artefakt | crates/atc-core/src/artifact.rs | vorhanden; Vertrag offen |
| Lokaler Interpreter | crates/atc-core/src/vm.rs | eingeschränkte Stack-Ausführung |
| CLI | crates/atc-core/src/main.rs | vorhanden |

## 3. Zustandsmodell
PARSED, TYPE_CHECKED, SEMANTICALLY_VALIDATED, BYTECODE_GENERATED, BYTECODE_VERIFIED, DEPLOYABLE und EXECUTABLE sind getrennte Zustände. Ein früher Zustand impliziert keinen späteren.

## 4. Fail-Closed-Regel
Das E1-Gate verhindert, dass nicht unterstützte Contract-Quellen zu einem Ersatzprogramm oder scheinbar erfolgreichen Artefakt werden. Contract-Unterstützung ist laut Status weiterhin null. Diese Ablehnung ist eine Sicherheitskontrolle, keine Contract-Implementierung.

## 5. Provenienz
Jedes Kompilat muss an Source-Hash, Sprachversion, Compiler-Commit, Compilerflags, Dependency-Lock, Zielprofil, ATCB-Version und Bytecode-Hash gebunden sein.

## 6. Offen
Vollständige Semantik vor Codegen, gefreeztes IR, Contract-Lowering, Artefakt-/ABI-Vertrag und Integration mit der kanonischen ATC-VM bleiben offen.
