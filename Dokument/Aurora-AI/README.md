# Aurora-AI – Dokumentationsbereich

**Architekturrolle:** eigenständiges KI-System mit Modell-, Inferenz-, Agenten-, Tool- und Forschungsarchitektur.

Hierher gehören Modellarchitektur, Tokenizer, Training/Fine-Tuning, Inferenzruntime, Memory-/Provenance-Modell, Tool-Ausführung und Autorisierung, Agenten, ModelHub/Adapter, Evaluierung, Safety, Release-Signaturen und Forschung.

## Verbindliche Grenzen
- Aurora-AI bleibt eine eigenständige Domäne und wird nicht in den ShivaCore-TCB oder den Blockchain-Konsens verschoben.
- Tool-Side-Effects benötigen explizite Autorisierung und nachvollziehbare Audit-Evidenz.
- Modell-, Runtime-, Memory- und Tool-Execution-Ownership müssen jeweils eindeutig sein.
- Modell- und Release-Claims benötigen reproduzierbare Artefakt- und Digest-Nachweise.

## Geplante Dokumentgruppen
`architecture/`, `models/`, `training/`, `inference-runtime/`, `agents-tools/`, `memory-provenance/`, `evaluation-safety/`, `research/`.
