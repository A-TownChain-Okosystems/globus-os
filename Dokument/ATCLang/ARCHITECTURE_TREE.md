# ATCLang – Dokumentationsarchitekturbaum

Diese Struktur organisiert die fachliche Dokumentation. Sie ist kein Auftrag, alle logischen Komponenten sofort als Source-Verzeichnisse oder Cargo-Crates anzulegen.

```text
Dokument/ATCLang/
├── 00-Governance/
├── 01-Language/
├── 02-Frontend/
├── 03-Semantics/
├── 04-IR-Optimization/
├── 05-Backend-VM/
├── 06-Runtime-Stdlib/
├── 07-Security/
├── 08-Tooling/
├── 09-Conformance/
├── 10-Ecosystem-Integration/
├── 11-Implementation-Evidence/
├── README.md
├── DOKUMENTATIONSINDEX.md
├── GESAMTARCHITEKTUR.md
├── MODULSPEZIFIKATION.md
├── ABHAENGIGKEITSGRAPH.md
├── SECURITY_MODELL.md
├── RUNTIME.md
└── weitere bestehende Überblicks- und Auditdokumente
```

## Verantwortungsfluss

Language Specification → Frontend → Semantic Analysis → IR → Optimization → ATC-VM Backend → versioniertes Bytecode-/Artifact-Format → unabhängige ATC-VM-Verifikation und Ausführung.

Standardbibliothek und Host-Interfaces sind versionierte Verträge. Developer Tooling konsumiert dieselbe Sprach-/Compilerimplementierung. Conformance und Evidence verbinden Anforderungen, Quellcode, Tests und Release-Artefakte.

## SSOT-Grenzen

- `atc-standards`: normative Governance und freigegebene Standards.
- `atclang`: kanonische Sprach-/Compiler-Spezifikationen und Compilerimplementierung gemäß Repository-Governance.
- `atc-vm`: alleinige kanonische Contract-Verifikation und -Ausführung.
- `ATC-SDK`: Client- und Entwicklerintegration.
- `A-TownChain`: L1-Protokoll, Ledger und Konsens.
- Dieses Verzeichnis: Architektur- und Auditdokumentation, keine Implementierungs-SSOT.

## Architekturregeln

1. Keine zweite produktive VM oder Blockchain-State-Engine.
2. Keine Tool-spezifischen Parser oder divergierenden Sprachregeln.
3. Jede IR-Stufe und Transformation besitzt prüfbare Invarianten.
4. Nicht unterstützte Features und inkompatible Versionen werden fail-closed abgelehnt.
5. Compiler-Output ist untrusted input für den unabhängigen VM-Verifier.
6. Source Tree, Dokumentationsbaum, Modulkatalog und Ownership-Matrix müssen synchronisiert werden.
7. Jede Implementierungsaussage wird an Source-Pfad, Symbol, Blob-SHA, Tests und exakte CI-/Artifact-Evidence gebunden.
