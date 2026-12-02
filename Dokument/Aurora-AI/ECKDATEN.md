# Aurora-AI – Eckdaten

- Aurora-LLM-1B Prototyp: 1.036.077.056 Parameter; exakter Modellhash muss im Release-Manifest geführt werden.
- Tokenizer, Modellgewichte und Release-Schlüssel sind getrennte Provenance-Artefakte.
- K7 signierte Modell-Release-Schlüssel und AD-FT1 Digest Authority im Trust-/Release-Modell dokumentieren.
- Offene P0-Bereiche: Memory Ownership/Provenance/Retention/Deletion, Tool-Side-Effect-Autorisierung, Runtime-/Tool-Execution-SSOT und ModelHub-Adapter.

## Provenance-Pflichtfelder
Model digest, tokenizer digest, dataset lineage, training recipe, adapter version, release key ID, signature, runtime build SHA, evaluation suite/version und retention policy gemeinsam versionieren. Parameterzahl allein identifiziert kein Modellartefakt.