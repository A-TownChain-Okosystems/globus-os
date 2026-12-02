# ATCLang – Benötigte Funktionen

- Lexer, Parser, AST/HIR/IR und Modul-/Namensauflösung.
- Typprüfung, Effektprüfung und Ownership-/Memory-Semantik.
- Diagnostics, Formatter, Language Server und Debug-Metadaten.
- Deterministische Optimierung und Bytecode-Backend.
- Package-/Dependency-Management und reproduzierbare Builds.
- Standardbibliothek und versionierte Host-Bindings.
- Conformance-Suite, Golden Vectors, Fuzzing und Differentialtests.

## Abnahme
Jede Phase benötigt Spezifikation, negative Tests, deterministic rebuilds, fuzzing, golden vectors, Diagnostics-Tests und Verifier-Kompatibilität. Compilererfolg allein beweist weder korrekte Semantik noch sichere Ausführung.