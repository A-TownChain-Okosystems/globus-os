# Genesis Engine – Runtime

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Genesis-Engine`  
> Keine Engine-/Releasefreigabe.

## Runtime-Lifecycle
1. Projektmanifest und Engine-/Plugin-Versionen validieren
2. Editor- und Projektzustand laden; Asset-Datenbank synchronisieren
3. Render-/Audio-/Input-/Physics-Subsysteme initialisieren
4. Szenen und Gameplay-Scripts laden und ausführen
5. AI-Features nur über Policy-/Approval-gebundene API aktivieren
6. Build-/Exportgraph ausführen und Artefakte samt Manifest erzeugen

## Runtime-Verträge
Editor vs packaged runtime, scene loading, asset streaming, frame scheduling, async jobs, resource ownership, plugin lifecycle, crash recovery, save consistency, build cancellation and export reproducibility spezifizieren.

## Release Evidence
Engine SHA, toolchain versions, platform profile, asset manifest/digests, plugin inventory, build logs, test matrix, output artifact SHA-256 und runtime smoke tests auflisten.

Status: RUNTIME_BASELINE / PLATFORM_AND_BUILD_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Engine-/API-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.