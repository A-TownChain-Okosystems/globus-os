# ATC-VM – Dokumentationsbereich

**Architekturrolle:** kanonische virtuelle Maschine und deterministische Ausführungsumgebung für ATC-Bytecode.

Hierher gehören Bytecodeformat, Instruktionssatz, Decoder/Verifier, Stack- und Speichersemantik, Gas-/Ressourcenmodell, deterministische Ausführung, Host-Interfaces, Fehlerverhalten, Compilerintegration, Golden Vectors und Konformitätsnachweise.

## Verbindliche Grenzen
- Es gibt genau eine kanonische ATC-VM-Implementierung.
- ATCLang kompiliert auf das definierte VM-Format; es ersetzt nicht die VM.
- Blockchain-Integration konsumiert die VM über eine explizite Schnittstelle.
- Aurora-AI ist keine Container- oder Ausführungsebene für VM-Bytecode.

## Geplante Dokumentgruppen
`bytecode/`, `instruction-set/`, `runtime/`, `verification/`, `host-interface/`, `conformance-tests/`, `evidence/`.
