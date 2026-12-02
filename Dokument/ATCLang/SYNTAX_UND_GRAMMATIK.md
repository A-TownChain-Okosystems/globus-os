# ATCLang – Syntax- und Grammatikmodell

> Status: BASELINE / IMPLEMENTATION CONFORMANCE OPEN  
> Normative Referenz: atclang/specs/language/SPEC.md und registry.json

## 1. Verantwortung
Die Syntaxschicht definiert lexikalische Struktur, Tokenisierung, Grammatik, Operatorpräzedenz und AST-Abbildung. Sie legt keine Typ- oder VM-Ausführungsregeln fest.

## 2. Pipeline
Source Text → Lexer → Token Stream → Parser → AST → semantische Prüfung. Der AST ist weder Bytecode noch ausführbares Artefakt.

## 3. Dokumentierte Sprachmerkmale
Die Repository-Statusdokumentation nennt Deklarationen wie state, event, fn/function, const, struct, enum und use; Statements wie let, return, emit, require, Zuweisungen und Kontrollfluss; sowie Literale, Pfade, Feld-/Indexzugriffe, Aufrufe, Arrays, Maps und Tupel. Dies ist eine Bestandsaufnahme, keine Erweiterung der normativen Grammatik. Maßgeblich bleiben SPEC.md und registry.json.

## 4. Parser-Vertrag
Der Parser muss deterministisch tokenisieren, Quellpositionen erhalten, ungültige Konstrukte ablehnen, unbekannte Tokens nicht verwerfen und AST-Knoten ausschließlich gemäß normativem Node-Katalog erzeugen. Diagnosen benötigen stabile Fehlerklassen und Quellpositionen.

## 5. Contract-Syntax
Contract-Bodies werden im aktuellen Rust-Core noch nicht vollständig in eine ausführbare IR überführt. Das E1-Gate weist Contract-Quellen fail-closed zurück. Daraus darf keine Unterstützung für Contract-Lowering abgeleitet werden.

## 6. Golden Grammar Suite
Erforderlich sind Fixtures je Grammatikproduktion, Präzedenz-/Assoziativitätsvektoren, Whitespace-/Indentation-Vektoren, Unicode-/Escaping-Vektoren, ungültige Tokenfolgen, AST-Snapshots und Regressionen.

## 7. Offene Abnahme
Die Sprach-Registry muss automatisiert gegen Parser und Tests geprüft werden. Der Nachweis muss alle normativen Regeln abdecken, nicht nur den vorhandenen Beispielkorpus.
