# Aurora-AI – Benötigte Funktionen

- Modell-/Tokenizer-Registry und Digest-/Signaturprüfung.
- Datenpipeline, Training/Fine-Tuning und Evaluationsframework.
- Inference Engine mit Ressourcen-/Isolation-Limits.
- Agenten-Orchestrierung und Policy-/Approval-Gate.
- Tool Registry und autorisierte Execution Runtime.
- Memory Store mit Provenance, Zugriff, Retention und Löschung.
- ModelHub-Adapter und versionierte Backend-Contracts.
- Safety-Evaluation, Red Team, Audit und reproduzierbare Releases.

## Abnahme
Tool-Aufrufe benötigen Policy-Entscheidung, Scope, Approval, Idempotenz-/Cancellation-Vertrag und Audit Record. Memory braucht Owner, Herkunft, Zugriffszweck, Retention und überprüfbaren Löschpfad. Modell-Releases benötigen Signaturprüfung, Evaluation und reproduzierbare Artefakthashes.