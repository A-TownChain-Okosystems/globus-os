# ATCLang – Modulspezifikation

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Modul-Katalog
| Modulbereich | Verantwortung | Ownership |
|---|---|---|
| Lexer/Parser | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| AST/HIR/IR | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Namensauflösung/Modulgraph | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Typ-/Effektprüfung | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Ownership-/Memory-Semantik | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Optimierungspipeline | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Bytecode-Backend | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Standardbibliothek/Host Bindings | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Package-/Build-Tooling | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Diagnostics/Formatter/Language Server | Sprach-/Compilerfunktion | TO_BE_MAPPED |
| Compiler Conformance | Sprach-/Compilerfunktion | TO_BE_MAPPED |

## Schnittstellen
- Normative Sprachspezifikation und versionierte Compiler-Semantik
- ATC-VM-Bytecodeformat und Verifier-Vertrag
- Standardbibliothek und Host-Imports als versionierte API-Verträge
- Build-/Package-Tools konsumieren Compiler-Outputs; keine eigene Runtime-Semantik

## Pflichtfelder
Spec-Version, Grammar/AST schema, type/effect rules, IR invariants, package identity, compiler flags, target VM version, deterministic output rules, host import ABI, diagnostics contract, source path/symbol ownership, tests and golden vectors.

Eine Modulgliederung allein beweist weder einen vollständigen Compiler noch Sprachkonformität. Alle compiler phases, build targets, generated code und external consumers müssen inventarisiert werden.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.