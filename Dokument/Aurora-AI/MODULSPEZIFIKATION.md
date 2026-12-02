# Aurora-AI – Modulspezifikation

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Modul-Katalog
| Modulbereich | Verantwortung | Ownership |
|---|---|---|
| Model Architecture/Registry | KI-Systemfunktion | TO_BE_MAPPED |
| Tokenizer/Data Pipeline | KI-Systemfunktion | TO_BE_MAPPED |
| Training/Fine-Tuning | KI-Systemfunktion | TO_BE_MAPPED |
| Inference Engine/Runtime | KI-Systemfunktion | TO_BE_MAPPED |
| ModelHub/Adapter | KI-Systemfunktion | TO_BE_MAPPED |
| Agenten/Orchestrierung | KI-Systemfunktion | TO_BE_MAPPED |
| Tool Registry/Execution Runtime | KI-Systemfunktion | TO_BE_MAPPED |
| Memory/Provenance/Retention | KI-Systemfunktion | TO_BE_MAPPED |
| Policy/Consent/Approval Engine | KI-Systemfunktion | TO_BE_MAPPED |
| Evaluation/Safety/Red Team | KI-Systemfunktion | TO_BE_MAPPED |
| Release Signing/Artifact Verification | KI-Systemfunktion | TO_BE_MAPPED |

## Schnittstellen
- Model-/Tokenizer-/Dataset-Versionen und Provenance-Verträge
- OS-Ressourcen über GlobusOS APIs; keine Kernel-TCB-Erweiterung
- Tools über explizite Connector-/Capability-Schnittstellen
- Genesis und Clients über versionierte AI APIs
- Keine Autorität über Blockchain-Konsens oder VM-State

## Pflichtfelder
Model/version/digest, tokenizer identity, dataset lineage, runtime backend, adapter contract, memory schema/owner, tool schema/permissions, policy decision, side-effect audit, evaluation suite, source path/symbol and release artifact SHA.

Die Liste ist keine Behauptung, dass alle Module produktiv vorhanden sind. Doppelte ModelHub-, Runtime-, Memory- oder Tool-Execution-SSOTs sind zu vermeiden.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.