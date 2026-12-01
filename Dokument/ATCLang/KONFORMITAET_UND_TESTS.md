# ATCLang – Konformitäts- und Testarchitektur

> Status: TEST STRATEGY BASELINED / FULL CONFORMANCE OPEN

## 1. Testebenen
| Ebene | Abdeckung |
|---|---|
| Lexer | Tokens, Literale, ungültige Zeichen, Quellpositionen |
| Parser | Grammatikproduktionen, Präzedenz, AST, Negativfälle |
| Semantik | Scopes, Typen, Fehlerklassen, Effekte |
| IR | Node-Registry, Typisierung, Kontrollfluss, Serialisierung |
| Optimizer | Semantikerhaltung, deterministische Ausgabe |
| Bytecode | ATCB-Encoding, Opcode-/Operand-Grenzen, Decoder |
| Verifier | Stack, Locals, Calls, Sprünge, Return, malformed input |
| VM-Integration | ATCB-Vector-Kompatibilität mit kanonischer ATC-VM |
| Contract-E2E | Deploy, Call, Storage, Events, Fehler, State Root |
| Security | Fuzzing, Mutation, Resource Limits, Capability Enforcement |
| Reproducibility | Clean builds und identische Artefakthashes |

## 2. Aktuelle Evidence
STATUS.md im eigenständigen atclang-Repository nennt 105 lokal erfolgreiche Rust-Tests zum 12.11.2026. Gleichzeitig stand aktuelle GitHub-Actions-Runtime-Evidence für den damaligen Audit-HEAD noch aus und ATCLang war nicht production-ready.

Für HEAD 516482abbfa93196ed44ed4c718d63ca43654d5f wurden am 30.11.2026 erfolgreiche Runs für Code Quality (46528343765), Cargo Update (46504029639), Cargo Security Audit (46485235835) und CodeQL (46460598355) gefunden. Diese Runs ersetzen keinen vollständigen Test-/Conformance-Run auf dem exakten HEAD.

## 3. E1-Regel
Contract-Quellen werden aktuell fail-closed abgelehnt. Tests müssen sicherstellen, dass nicht unterstützte Contracts weder als erfolgreiches Kompilat noch als ausführbares Ersatzprogramm ausgegeben werden.

## 4. Golden Vectors
Jeder Vector benötigt Source, erwarteten AST/IR/Bytecode, Verifier-Ergebnis, erwartetes VM-Ergebnis, Fehlerklasse und Versionen von Sprache, Compiler, Bytecode und VM. Änderungen benötigen Review und Versionsbezug.

## 5. Release-Kriterium
Conformance ist erst PASS, wenn verpflichtende Vektoren auf unterstützter Toolchain-/VM-Matrix laufen, Negativtests bestehen, keine offenen P0/P1-Diskrepanzen verbleiben und Evidence am exakten Release-SHA hängt.
