# Genesis Engine – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Genesis-Engine`  
> Keine Engine-/Releasefreigabe.

## Vorgesehene Kanten
1. Plattform- und Geräteschnittstellen über GlobusOS/SDK
2. Grafik-/Audio-/Input-Backends über dokumentierte Adapter
3. Scripting-Sprachen und Runtime über versionierte Engine-Verträge
4. Aurora über autorisierte AI APIs; kein direkter Modell-/Toolzugriff ohne Policy
5. Exportziele und Paketformate als versionierte Plattformprofile

## Engine-Schichten
Editor/Project System → Scene/Asset Model → Runtime Subsystems → Platform Adapters. Build graph konsumiert explizite Asset-, Code- und Toolchain-Inputs. AI integrations sind API-bound und policy-gated.

## Graphanforderungen
Subsystem- und Package-Edges, plugin imports, scripting APIs, asset dependencies, shader compilation, platform backends, build tasks und generated artifacts getrennt erfassen. Zyklen und untrusted plugin edges markieren.

Status: DOMAIN_GRAPH_BASELINED / ENGINE_BUILD_GRAPH_OPEN.

---
Governance: Änderungen mit Owner, Engine-/API-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.