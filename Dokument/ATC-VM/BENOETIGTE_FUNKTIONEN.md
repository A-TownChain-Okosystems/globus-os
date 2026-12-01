# ATC-VM – Benötigte Funktionen

- Container- und Versionsvalidierung.
- Bytecode-Verifier mit Stack-/Typ-/Control-Flow-Prüfung.
- Decoder, Instruktionsdispatch und deterministische Semantik.
- Stack, Memory, Storage und Bounds-/Overflow-Schutz.
- Gas/Fuel-Messung und Ressourcenlimits.
- Versionierte Host-Function-Schnittstelle.
- Trap-/Out-of-Gas-/Rollback-Semantik.
- Fuzzing, Golden Vectors und Cross-Implementation-Differentialtests.

## Abnahme
Verifier-Negativtests, Fuzzing, Gas-/Bounds-Tests, deterministische Golden Vectors, Cross-Implementation-Tests, State-Diff-Vergleich und Crash-/Rollback-Tests sind erforderlich. Ein erfolgreicher Bytecode-Decode allein gilt nicht als sichere Ausführung.