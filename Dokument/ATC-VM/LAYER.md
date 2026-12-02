# ATC-VM – Layer

Deterministische Ausführungsschicht zwischen ATCLang-Bytecode und Blockchain-State-Transition. Die VM verifiziert und führt Bytecode aus; die Chain kontrolliert den Commit.

## VM-Schichten
1. Bytecode-Container und Versionierung
2. Decoder und strukturelle Validierung
3. Verifier und statische Sicherheitsprüfung
4. Execution Context, Stack, Memory und Storage
5. Interpreter/Execution Engine und Gas
6. Deterministische Host-API
7. Chain-Adapter für Ergebnis und State Diff

Die Blockchain bleibt Owner von Transaktions- und Blockcommit.