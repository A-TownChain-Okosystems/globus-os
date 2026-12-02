# Genesis Engine – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Genesis-Engine`  
> Keine Engine-/Releasefreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| GENESIS-001 | Genesis Engine bleibt eigenständige Games-/Software-Domäne. | INHERITED_PENDING_SSOT_REVIEW |
| GENESIS-002 | Plattformfunktionen werden über GlobusOS-/SDK-Verträge genutzt; keine OS-Duplikate. | INHERITED_PENDING_SSOT_REVIEW |
| GENESIS-003 | Aurora wird über APIs integriert; Genesis behält Projekt- und Engine-Zustandshoheit. | INHERITED_PENDING_SSOT_REVIEW |
| GENESIS-004 | Plugins und importierte Inhalte sind standardmäßig nicht vertrauenswürdig. | INHERITED_PENDING_SSOT_REVIEW |
| GENESIS-005 | Build-/Exportreproduzierbarkeit und Plattformkonformität sind Release-Gates. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Regeln
Renderer/backend, scene model, asset formats, scripting runtime, plugin security, platform targets and AI integration require alternatives, compatibility, performance/security impact, owner, approval and evidence. Keine Leitplanke ohne Quelle als ACCEPTED kennzeichnen.

---
Governance: Änderungen mit Owner, Engine-/API-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.