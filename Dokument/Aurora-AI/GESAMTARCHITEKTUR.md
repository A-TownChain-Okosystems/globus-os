# Aurora-AI – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Verantwortung
Eigenständiges KI-System für Modellarchitektur und -releases, Tokenisierung, Training/Fine-Tuning, Inferenz, Agentenorchestrierung, Memory/Provenance und autorisierte Tool-Ausführung.

## Domänenmodule
- Model Architecture/Registry
- Tokenizer/Data Pipeline
- Training/Fine-Tuning
- Inference Engine/Runtime
- ModelHub/Adapter
- Agenten/Orchestrierung
- Tool Registry/Execution Runtime
- Memory/Provenance/Retention
- Policy/Consent/Approval Engine
- Evaluation/Safety/Red Team
- Release Signing/Artifact Verification

## Integrationsverträge
- Model-/Tokenizer-/Dataset-Versionen und Provenance-Verträge
- OS-Ressourcen über GlobusOS APIs; keine Kernel-TCB-Erweiterung
- Tools über explizite Connector-/Capability-Schnittstellen
- Genesis und Clients über versionierte AI APIs
- Keine Autorität über Blockchain-Konsens oder VM-State

## Architekturmodell
Model/Tokenizer/Adapter supply chain → inference runtime → agent orchestration → policy/approval gate → tool execution; Memory/Provenance und Evaluation wirken als querschnittliche, kontrollierte Dienste.

## Prinzipien
AI ist nicht implizit autorisiert. Model-, Runtime-, Memory- und Tool-Execution-Ownership sind eindeutig. Daten-/Modell-Provenance und Reproduzierbarkeit sind first-class. Status: ARCHITECTURE_BASELINE / REVIEW REQUIRED.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.