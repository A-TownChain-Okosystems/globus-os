# ATCLang – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Sicherheitsziele
- Parser-Robustheit und Ressourcenlimits
- Typ-/Effektregeln und sichere Standardwerte
- Deterministische Compiler-Ausgabe und reproduzierbare Builds
- Keine nicht deklarierte Host-Side-Effects
- Import-/Package-Provenance und Abhängigkeitsprüfung
- Bytecode-Verifier als unabhängige VM-Sicherheitsgrenze

## Threat Model
Bösartige/fehlerhafte Source-Files, übergroße Parser-Eingaben, Dependency Confusion, kompromittierte Packages, unsichere Host Imports und Compiler Miscompilation sind zu betrachten.

## Invarianten
- Compiler akzeptiert nur klar versionierte Spracheingaben und Module.
- Typ-/Effektregeln und Bytecode-Emission sind reproduzierbar.
- Host-Side-Effects sind explizit und im Zielruntime-Vertrag sichtbar.
- VM-Verifier bleibt unabhängige Sicherheitsgrenze.

Status: SECURITY_BASELINE / COMPILER_ASSURANCE_OPEN. Erforderlich: fuzzing, negative tests, deterministic rebuilds, differential tests und verifier conformance.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.