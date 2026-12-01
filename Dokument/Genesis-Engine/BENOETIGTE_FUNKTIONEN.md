# Genesis Engine – Benötigte Funktionen

- Projekt-/Editor-Shell und Szenen-/Entity-System.
- Asset Import, Registry, Streaming und Content Pipeline.
- Renderer, Shader Compiler, GPU-Abstraktion und Profiling.
- Physik, Simulation, Audio, Input und Plattformadapter.
- Scripting-/Gameplay-Runtime und Debugging.
- Plugin-System mit Sandbox und Capability-Scopes.
- Aurora-Integration über Policy-/Approval-gebundene APIs.
- Build-/Packaging-/Exportpipeline, Tests und reproduzierbare Artefakte.

## Abnahme
Jede Funktion benötigt Subsystem-Owner, API-Version, Daten-/Ressourcen-Lifecycle, Threading-Vertrag, Plattformbackend, Tests und Artefakt-SHA. Build-Reproduzierbarkeit, Plugin-Sandbox, Import-Fuzzing und Runtime-Smoke-Tests sind Release-Gates.