# ATCLang – Layer

Sprach- und Compiler-Schicht oberhalb der VM-Spezifikation. ATCLang übersetzt Quellprogramme in das kanonische ATC-VM-Bytecodeformat.

## Compiler-Schichten
1. Source-/Package-Ingestion
2. Lexer, Parser und AST
3. Semantische Analyse: Names, Types, Effects, Ownership
4. HIR/IR und Optimierung
5. ATC-VM-Bytecode-Backend
6. Verifier-/Conformance-Integration und Developer Tools

Die Ausführungssemantik liegt in der VM, nicht im Compiler.