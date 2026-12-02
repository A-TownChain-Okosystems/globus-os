# ATCLang – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Verantwortung
Programmiersprache und Compiler für Anwendungen und Smart Contracts im A-TownChain-Ökosystem.

## Compiler- und Sprachbausteine
- Lexer/Parser
- AST/HIR/IR
- Namensauflösung/Modulgraph
- Typ-/Effektprüfung
- Ownership-/Memory-Semantik
- Optimierungspipeline
- Bytecode-Backend
- Standardbibliothek/Host Bindings
- Package-/Build-Tooling
- Diagnostics/Formatter/Language Server
- Compiler Conformance

## Integrationsverträge
- Normative Sprachspezifikation und versionierte Compiler-Semantik
- ATC-VM-Bytecodeformat und Verifier-Vertrag
- Standardbibliothek und Host-Imports als versionierte API-Verträge
- Build-/Package-Tools konsumieren Compiler-Outputs; keine eigene Runtime-Semantik

## Compilerpipeline
Source → Lexer/Parser → AST/HIR/IR → Name-/Type-/Effect-Checks → Optimierung → ATC-VM-Bytecode + Metadaten → unabhängiger VM-Verifier.

## Prinzipien
Sprachsemantik ist normativ zu versionieren. Compiler und VM haben getrennte Verantwortlichkeiten. Optimierungen müssen Semantik und Determinismus erhalten. Status: ARCHITECTURE_BASELINE / REVIEW REQUIRED.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.