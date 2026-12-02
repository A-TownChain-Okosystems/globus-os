# ATCLang – Dokumentationsbereich

**Architekturrolle:** Native Programmiersprache und Rust-basierte Compiler-Toolchain für Smart Contracts und Anwendungen im A-TownChain-Ökosystem.

## Zuständigkeiten

- `atc-standards`: normative Governance und freigegebene Standards.
- `atclang`: kanonische Sprach-/Compiler-Spezifikationen und native Rust-Compilerimplementierung.
- `atc-vm`: alleinige kanonische Contract-Verifikation und -Ausführung.
- `ATC-SDK`: Client- und Entwicklerintegration.
- `A-TownChain`: L1-Protokoll, Ledger, Konsens und Blockchain-State.

ATCLang ist weder Blockchain noch ATC-VM. Compiler, IR, Bytecode, Artifact, ABI, Host-Interfaces und Profile benötigen versionierte Verträge. Ein lokaler Entwicklungs-/Differentialinterpreter darf nicht ohne normative Freigabe zur zweiten produktiven VM werden.

## Dokumentationsnavigation

- [Dokumentationsindex](DOKUMENTATIONSINDEX.md)
- [Architekturbaum](ARCHITECTURE_TREE.md)
- [Gesamtarchitektur](GESAMTARCHITEKTUR.md)
- [Vertiefte Dokumentation](00-Governance/README.md)

## Reifegrad

Diese Dokumente beschreiben Zielarchitektur, bestehende Auditbefunde und offene Verträge. Sie behaupten keine vollständige Implementierung. Laut dem zuletzt dokumentierten Compiler-Audit waren Contract-Support und kanonische VM-E2E offen; die Release-Gates müssen vor jeder Implementierungs- oder Produktionsfreigabe erneut auf exakten HEADs geprüft werden.

**Dokumentationsstatus:** ARCHITECTURE BASELINE / REVIEW REQUIRED.
