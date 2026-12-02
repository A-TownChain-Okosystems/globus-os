# ATCLang – Dokumentationsindex

> Status: ARCHITECTURE BASELINE / REVIEW REQUIRED  
> Normative Governance-SSOT: `atc-standards`  
> Sprach-/Compiler-Spec- und Implementierungsquelle: `A-TownChain-Okosystems/atclang`  
> Kanonische Contract-Ausführung: `A-TownChain-Okosystems/atc-vm`

## Vertiefte Dokumentation nach Verantwortungsbereich

| Ordner | Inhalt | Einstieg |
|---|---|---|
| `00-Governance/` | Spec-Autorität, Change Control | [README](00-Governance/README.md) |
| `01-Language/` | Profile, Sprach-/Versionskompatibilität | [README](01-Language/README.md) |
| `02-Frontend/` | Lexer, Parser, AST, Source Maps, Diagnostics | [README](02-Frontend/README.md) |
| `03-Semantics/` | Typen, Ownership, Effekte, Validierung | [README](03-Semantics/README.md) |
| `04-IR-Optimization/` | IR-Invarianten und Optimierung | [README](04-IR-Optimization/README.md) |
| `05-Backend-VM/` | Bytecode, Artifact und VM-Grenze | [README](05-Backend-VM/README.md) |
| `06-Runtime-Stdlib/` | Host-Interface und Standardbibliothek | [README](06-Runtime-Stdlib/README.md) |
| `07-Security/` | Compiler-Sicherheit und Determinismus | [README](07-Security/README.md) |
| `08-Tooling/` | CLI, Formatter, Linter, LSP, Debugger, Package | [README](08-Tooling/README.md) |
| `09-Conformance/` | Golden Vectors, Conformance, Release Gates | [README](09-Conformance/README.md) |
| `10-Ecosystem-Integration/` | Standards, Compiler, VM, SDK, Chain | [README](10-Ecosystem-Integration/README.md) |
| `11-Implementation-Evidence/` | Source Ownership, Mirror Drift, Evidence | [README](11-Implementation-Evidence/README.md) |

## Bestehende Architektur-Baseline

- [README.md](README.md)
- [Gesamtarchitektur](GESAMTARCHITEKTUR.md)
- [Modulspezifikation](MODULSPEZIFIKATION.md)
- [Abhängigkeitsgraph](ABHAENGIGKEITSGRAPH.md)
- [Security-Modell](SECURITY_MODELL.md)
- [Runtime](RUNTIME.md)
- [Architecture Decisions](ARCHITEKTUR_DECISIONS.md)
- [Layer](LAYER.md)
- [Grenzen](GRENZEN.md)
- [Eckdaten](ECKDATEN.md)
- [Benötigte Funktionen](BENOETIGTE_FUNKTIONEN.md)

## Sprache, Compiler und Backend

- [Sprachspezifikation](SPRACHSPEZIFIKATION.md)
- [Syntax und Grammatik](SYNTAX_UND_GRAMMATIK.md)
- [Semantik und Typen](SEMANTIK_UND_TYPEN.md)
- [Compiler Pipeline](COMPILER_PIPELINE.md)
- [IR Spezifikation](IR_SPEZIFIKATION.md)
- [Optimierungsmodell](OPTIMIERUNGS_MODELL.md)
- [ATC-VM Backend](ATC_VM_BACKEND.md)
- [Bytecode und Artefakt](BYTECODE_UND_ARTIFAKT.md)

## Runtime, Qualität und Umsetzung

- [Runtime und Host Interface](RUNTIME_UND_HOST_INTERFACE.md)
- [Standardbibliothek](STANDARD_BIBLIOTHEK.md)
- [Gas und Ressourcenmodell](GAS_UND_RESSOURCENMODELL.md)
- [Determinismusmodell](DETERMINISMUS_MODELL.md)
- [Security und Supply Chain](SECURITY_UND_SUPPLY_CHAIN.md)
- [Konformität und Tests](KONFORMITAET_UND_TESTS.md)
- [Reproducible Builds](REPRODUCIBLE_BUILDS.md)
- [Implementierungsabgleich](IMPLEMENTIERUNGSABGLEICH.md)
- [Architekturkonflikte](ARCHITEKTUR_KONFLIKTE.md)
- [Phasenplan](PHASENPLAN.md)
- [Architekturbaum](ARCHITECTURE_TREE.md)

## Normative Bezugspunkte und offene Verträge

Die bisherige Baseline nennt ATC-STD-100 v2.0.0, ATC-STD-201 v1.0.1, ATC-STD-202 v1.2.0 und ATC-BC-001 v1.0.0-FROZEN. ATC-IR, ABI, Standardbibliothek, Gas und VM-Execution-Contract waren im Auditstand Drafts. Vor einer Freigabe müssen Status, Version und Klauseln erneut direkt aus den aktuellen normativen Repositories verifiziert werden.

Diese Dokumentation ist keine normative Spezifikation und keine Implementierungs-/Release-Evidence. Bestehende Root-Dokumente bleiben als Überblicksbasis erhalten; die Unterordner enthalten die vertieften Architekturverträge.
