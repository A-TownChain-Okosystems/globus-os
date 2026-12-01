# ATCLang – Dokumentationsbereich

**Architekturrolle:** native Programmiersprache und Compiler für Anwendungen und Smart Contracts im A-TownChain-Ökosystem.

Hierher gehören Sprachspezifikation, Grammatik, Typ- und Effektmodell, Compilerpipeline, Standardbibliothek, Paket-/Modulsystem, Debugging, Toolchain, Sicherheitsmodell, Konformitätstests und Entwicklerdokumentation.

## Verbindliche Grenzen
- ATCLang ist die Quell- und Vertragsebene, nicht die Blockchain und nicht die VM.
- Bytecode-Ziel und Ausführungsvertrag müssen mit der kanonischen ATC-VM abgestimmt sein.
- Compiler, Runtime und VM dürfen keine konkurrierenden Bytecode- oder Semantikdefinitionen führen.

## Geplante Dokumentgruppen
`language-spec/`, `compiler/`, `stdlib/`, `toolchain/`, `security/`, `conformance-tests/`.
