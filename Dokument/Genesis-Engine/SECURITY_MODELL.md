# Genesis Engine – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Genesis-Engine`  
> Keine Engine-/Releasefreigabe.

## Sicherheitskontrollen
- Projekt-/Asset-Import als untrusted input
- Plugin-Sandbox, Signatur und Capability-Scopes
- Script-/Gameplay-Isolation und Ressourcenlimits
- Build-Supply-Chain, reproduzierbare Artefakte und Secret Hygiene
- AI-gestützte Aktionen mit Approval und Workspace-Grenzen
- Netzwerk-/Multiplayer- und Asset-Provenance-Risiken

## Threat Model
Malicious assets, malformed scene files, shader/compiler inputs, malicious plugins, script escape, compromised build dependencies, secret leakage and unauthorized AI-generated modifications.

## Invarianten
Importierte Daten sind untrusted. Plugins erhalten minimale explizite Rechte. Scripts und Editor extensions dürfen nicht implizit Host authority erben. Build artifacts sind provenance-bound. AI writes/commands müssen workspace-scoped und approval-gated sein.

Status: SECURITY_BASELINE / PLUGIN_AND_BUILD_ENFORCEMENT_OPEN.

---
Governance: Änderungen mit Owner, Engine-/API-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.