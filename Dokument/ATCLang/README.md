# ATCLang – Dokumentationsbereich

**Architekturrolle:** Native Programmiersprache und Rust-basierte Compiler-Toolchain für Smart Contracts und Anwendungen im A-TownChain-Ökosystem.

## Zuständigkeiten
- ATCLang definiert Sprache, Compiler, Frontend, Semantik, IR, Optimierungs- und Bytecode-Backend sowie Developer Tooling.
- ATC-VM ist die alleinige kanonische Contract-Ausführungsautorität.
- atc-standards hält normative Governance und Standards.
- atclang ist die eigenständige Implementierungs- und Spezifikationsquelle; a-townchain/ai/atclang ist ein Mirror, dessen Drift dokumentiert ist.

## Verbindliche Grenzen
- ATCLang ist nicht Blockchain und nicht ATC-VM.
- Keine zweite produktive VM, Ledger-, Konsens- oder State-Transition-Implementierung.
- Compiler, IR, Bytecode, ABI und Host-Interfaces benötigen versionierte Verträge.
- Nicht unterstützte Contract-Konstrukte werden fail-closed abgelehnt.
- Rust ist gemäß ATC-STD-100 v2.0.0 Implementierungssprache der Toolchain und TCB-Komponenten; ATCLang ist native Anwendungs-/Contract-Sprache.

## Reifegrad
Die Dokumente unterscheiden normative Spezifikation, Teilimplementierung, lokale Tests, CI-Evidence, VM-E2E und Production Readiness. ATCLang ist laut aktuellem Repository-Release-Gate nicht production-ready.

Siehe DOKUMENTATIONSINDEX.md und ARCHITECTURE_TREE.md.
