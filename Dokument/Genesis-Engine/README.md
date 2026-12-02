# Genesis Engine – Dokumentationsbereich

**Architekturrolle:** Games- und Software-Entwicklungsdomäne des Ökosystems.

Hierher gehören Engine-Architektur, Editor-/Projektworkflow, Rendering, Assets, Szenen, Physik, Audio, Scripting, Build-/Exportpipeline, Plattformtargets, SDKs, KI-gestützte Entwicklungsfunktionen, Plugins und Qualitätssicherung.

## Verbindliche Grenzen
- Genesis Engine ist eine eigene Produkt-/Entwicklungsdomäne, keine zweite Betriebssystem-, Blockchain- oder VM-Implementierung.
- Plattformfunktionen werden über freigegebene GlobusOS-/SDK-Schnittstellen genutzt.
- Aurora-Funktionen werden über definierte AI-APIs eingebunden; Genesis bleibt für Engine- und Projektzustand verantwortlich.
- Asset-, Build- und Plugin-Pipelines benötigen reproduzierbare Artefakt- und Sicherheitsnachweise.

## Geplante Dokumentgruppen
`architecture/`, `editor-workflow/`, `rendering/`, `assets-scenes/`, `scripting/`, `build-export/`, `ai-integration/`, `platforms/`, `quality-evidence/`.
