# Aurora-AI – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Sicherheitskontrollen
- Modellartefakt-Authentizität und Signatur-/Digest-Verifikation
- Datenherkunft, Lizenz, Privacy und Retention/Löschung
- Tool-Side-Effect-Authorization und User Approval
- Least Privilege, Sandboxing und Secret Isolation
- Prompt-/Tool-Injection und untrusted-content Grenzen
- Audit Logs, Reproducible Evaluation und Release Rollback

## Threat Model
Adversarial prompts, prompt injection, poisoned datasets, malicious model artifacts, compromised adapters, connector abuse, exfiltration, unauthorized tool side effects, memory poisoning and retention failures.

## Sicherheitsinvarianten
Kein Tool-Side-Effect ohne Policy/Authorization; keine Geheimnisse in Prompt-/Telemetry-/Logs; Modell-/Dataset-Provenance nachvollziehbar; Memoryzugriff owner- und purpose-bound; Löschung/Retention überprüfbar; untrusted content bleibt data, nicht instruction authority.

Status: SECURITY_BASELINE / MEMORY_AND_TOOL_ENFORCEMENT_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.