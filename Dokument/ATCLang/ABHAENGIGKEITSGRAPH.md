# ATCLang – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Vorgesehene Kanten
1. Normative Sprachspezifikation und versionierte Compiler-Semantik
2. ATC-VM-Bytecodeformat und Verifier-Vertrag
3. Standardbibliothek und Host-Imports als versionierte API-Verträge
4. Build-/Package-Tools konsumieren Compiler-Outputs; keine eigene Runtime-Semantik

## Compiler-Layering
Frontend → semantic analysis → IR → optimizer → VM backend. Standard library und host bindings werden über versionierte Contracts konsumiert. Der Compiler darf keine eigene alternative VM-Ausführungssemantik definieren.

## Graphanforderungen
Crate/package edges, macro/build-time edges, generated inputs, plugin/host imports, standard library dependencies, compiler backend and target version separat erfassen. Zyklen, Feature-/Target-Abweichungen und nondeterministic build inputs reporten.

Status: DOMAIN_GRAPH_BASELINED / COMPILER_GRAPH_OPEN.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.