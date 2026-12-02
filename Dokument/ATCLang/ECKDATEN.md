# ATCLang – Eckdaten

- Rolle: Sprache, Compiler und Developer Tools.
- Zielplattform: kanonische ATC-VM; Bytecodeversion aus normativer VM-Spec beziehen.
- Grammar, Typ-/Effektregeln, Memory-/Ownership-Semantik und Standardbibliothek benötigen versionierte Spezifikation.
- Compilerkonformität ist getrennt von VM-Verifier-Konformität zu messen.

## Pflichtparameter
Sprachversion, Grammar hash, Compiler build SHA, target VM version, compiler flags, dependency lock, standard library version und Bytecode digest zusammen erfassen. Jede normative Aussage braucht Standards-ID, Version und Klausel.