# ATCLang – Deterministisches Optimierungsmodell

> Status: TARGET DESIGN / IMPLEMENTATION EVIDENCE OPEN

## 1. Ziel
Optimierungen reduzieren Codegröße oder Ausführungskosten, ohne normativ beobachtbare Semantik zu verändern. Für Contract-Code müssen auch Gas- und Ressourcenwirkungen innerhalb spezifizierter Grenzen bleiben.

## 2. Zielkatalog
Constant Folding, Dead Code Elimination, lokale Vereinfachungen, Common Subexpression Elimination, Bounds-/Range-Analyse und kontrolliertes Inlining. Dies ist ein Zielkatalog; im aktuellen eigenständigen atclang-Tree ist kein separates Optimizer-Modul nachgewiesen.

## 3. Determinismus
Keine zufällige Reihenfolge von Passes oder Symbolen. Keine hostabhängigen Optimierungsentscheidungen. Identische Source-, Spec-, Compiler- und Build-Konfiguration erzeugt identische Bytecode-Bytes. Jeder Pass ist einzeln testbar; Optimizer-Ausgabe wird erneut validiert.

## 4. Semantikerhaltung
Optimierungen dürfen Overflow-/Underflow-Verhalten, Division-by-zero-Prüfungen, normierte Fehlerreihenfolge, Capability-Checks, Seiteneffektordnung oder normierte Gas-Kosten nicht verändern.

## 5. Abnahme
Je Pass sind Äquivalenzvektoren, Negativtests, deterministische Rebuilds und Bytecode-Hashvergleiche erforderlich. Ohne Nachweis bleibt der Pass PROPOSED.
