# Aurora-AI – Runtime

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Runtime-Lifecycle
1. Modell-/Tokenizer-/Adapterversionen und Signaturen prüfen
2. Inference Runtime und Ressourcenlimits initialisieren
3. Request-/Identity-/Policy-Kontext validieren
4. Agentenplan erstellen; Tool-Aufrufe nur nach Autorisierung ausführen
5. Memory lesen/schreiben gemäß Provenance- und Retention-Policy
6. Outputs/Evaluation/Auditdaten erzeugen; Fehler und Cancellation behandeln

## Runtime-Verträge
Request identity, policy context, model/tokenizer version, memory access scope, tool capability, approval token, cancellation, timeout, retry/idempotency, output provenance and audit record müssen als explizite Zustände und Schnittstellen definiert sein.

## Evidence
Model digest/signature, tokenizer digest, runtime build SHA, evaluation dataset/version, tool invocation logs, policy decisions and artifact hashes zusammen erfassen. Status: RUNTIME_BASELINE / EXECUTION_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.