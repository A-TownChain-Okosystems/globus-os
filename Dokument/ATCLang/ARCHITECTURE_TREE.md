# ATCLang – Dokumentationsarchitekturbaum

Diese Struktur ordnet die ATCLang-Architekturdokumentation. Sie ist keine Aufforderung, alle vorgeschlagenen Source-Verzeichnisse anzulegen.

## Einstieg und Governance
- README.md
- DOKUMENTATIONSINDEX.md
- ARCHITECTURE_TREE.md
- ARCHITEKTUR_DECISIONS.md
- ARCHITEKTUR_KONFLIKTE.md
- IMPLEMENTIERUNGSABGLEICH.md

## Sprache und Frontend
- SPRACHSPEZIFIKATION.md
- SYNTAX_UND_GRAMMATIK.md
- SEMANTIK_UND_TYPEN.md

## Compiler und Backend
- COMPILER_PIPELINE.md
- IR_SPEZIFIKATION.md
- OPTIMIERUNGS_MODELL.md
- BYTECODE_UND_ARTIFAKT.md
- ATC_VM_BACKEND.md

## Runtime und Bibliotheken
- RUNTIME_UND_HOST_INTERFACE.md
- STANDARD_BIBLIOTHEK.md
- GAS_UND_RESSOURCENMODELL.md

## Sicherheit und Qualität
- DETERMINISMUS_MODELL.md
- SECURITY_UND_SUPPLY_CHAIN.md
- KONFORMITAET_UND_TESTS.md
- REPRODUCIBLE_BUILDS.md

## Umsetzung
- PHASENPLAN.md

Normative Spezifikationen bleiben im atclang-Repository und in atc-standards. Jede Implementierungsaussage benötigt Source-Pfad, Symbol, Blob-SHA und passenden Test-/CI-Nachweis.
