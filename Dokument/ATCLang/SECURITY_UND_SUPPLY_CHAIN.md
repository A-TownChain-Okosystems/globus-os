# ATCLang – Security- und Supply-Chain-Modell

> Status: SECURITY BASELINE / INDEPENDENT ASSURANCE OPEN

## 1. Bedrohungsmodell
Zu berücksichtigen sind bösartige Quelltexte, Parser-DoS, fehlerhafte AST-/IR-Daten, Compiler-Miscompilation, manipulierte Bytecodes, Dependency Confusion, kompromittierte Packages, unsichere Host-Imports und Angriffe auf Build-/Release-Artefakte.

## 2. Vertrauensgrenzen
1. Source und externe Packages sind untrusted.
2. Lexer/Parser begrenzen Eingabegrößen und Rekursion.
3. Semantik und IR prüfen Typen, Kontrollfluss und Referenzen.
4. Optimizer entfernt keine Sicherheitsinvariante.
5. Bytecode-Verifier ist unabhängig vom Compiler.
6. ATC-VM erzwingt Ressourcen, Capabilities und State-Transition-Regeln.
7. Release-Pipeline bindet Source, Toolchain und Artefakte kryptografisch.

## 3. Fail-Closed
Unbekannte Opcode-/Formatversion, fehlerhafte Operanden, nicht unterstützte Contract-Konstrukte, unautorisierte Host-Aufrufe und inkonsistente Artefakte werden abgelehnt. Kein stiller Fallback und kein Ersatzprogramm.

## 4. Security-Testprogramm
Lexer-/Parser-Fuzzing; IR-/Bytecode-Mutation; Verifier-Negativtests; Compiler-Differentialtests; Capability-Bypass-Tests; Out-of-Gas-/Resource-Exhaustion-Tests; Dependency-/License-Review; reproduzierbare Builds; signierte Release-Artefakte; unabhängiger Security Review.

## 5. Statusgrenze
Das aktuelle Release-Gate weist offene Gates aus, darunter ATVM-Integration, Capability-/Host-Grenzen, Fuzzing, reproduzierbare Builds und unabhängiges Audit. Ein erfolgreicher Cargo-Audit- oder CodeQL-Lauf allein schließt diese Gates nicht.
