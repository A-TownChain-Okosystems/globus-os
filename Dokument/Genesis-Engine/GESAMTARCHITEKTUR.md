# Genesis Engine – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Genesis-Engine`  
> Keine Engine-/Releasefreigabe.

## Verantwortung
Games- und Software-Entwicklungsplattform mit Editor, Szenen-/Asset-Verwaltung, Rendering, Physik, Audio, Scripting, Build-/Export und KI-gestützten Entwicklungsfunktionen.

## Modulbereiche
- Project System/Editor Shell
- Scene Graph/Entity Component Model
- Asset Pipeline/Content Registry
- Rendering Backend/GPU Abstraction
- Physics/Simulation
- Audio Engine
- Scripting/Gameplay Runtime
- Build/Packaging/Export
- Platform Abstraction/Input
- Plugin/Extension System
- Aurora AI Integration
- Testing/Profiling/Diagnostics

## Integrationsverträge
- Plattform- und Geräteschnittstellen über GlobusOS/SDK
- Grafik-/Audio-/Input-Backends über dokumentierte Adapter
- Scripting-Sprachen und Runtime über versionierte Engine-Verträge
- Aurora über autorisierte AI APIs; kein direkter Modell-/Toolzugriff ohne Policy
- Exportziele und Paketformate als versionierte Plattformprofile

## Architekturmodell
Project/editor layer → scene/asset model → rendering/physics/audio/scripting subsystems → platform adapters → build/export pipeline. Aurora-Funktionen laufen über kontrollierte APIs.

## Prinzipien
Modulare Engine-Subsysteme, eindeutige Project-/Asset-Ownership, versionierte Plugin- und Platform-Contracts, reproduzierbare Builds und klare Trennung zwischen Editor- und Runtime-Umgebung.

Status: ARCHITECTURE_BASELINE / REVIEW REQUIRED.

---
Governance: Änderungen mit Owner, Engine-/API-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.