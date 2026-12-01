# ATCLang – Semantik- und Typsystem

> Status: SPECIFICATION BASELINED / RUST IMPLEMENTATION PARTIAL  
> Referenzen: specs/semantics/SPEC.md, specs/language/SPEC.md

## 1. Verantwortung
Die Semantic Engine prüft die Bedeutung eines AST vor IR-Erzeugung. Ergebnis ist ein validierter, typisierter Eingabebaum oder eine Menge stabiler Diagnosen.

## 2. Semantik-Gate
Die Semantik-Spezifikation G2 ist als accepted dokumentiert. Sie beschreibt Scopes, Symbolauflösung, Typregeln, Built-in-Signaturen und Diagnoseklassen. Die historische G2-Spezifikation ist konservativ: nur ein begrenzter Satz primitiver Typen wird konkret geprüft; viele weitere Typnamen gelten dort als any. Das beweist kein vollständiges statisches Typsystem.

## 3. Erforderliche Teilbereiche
- Scope- und Symbolauflösung;
- doppelte Definitionen und Shadowing;
- Funktionssignaturen und Rückgabetypen;
- Typinferenz und zulässige Coercions;
- Kontrollfluss-/Return-Validierung;
- Trait-/Generic-Auflösung nach normativer Definition;
- Ownership-/Borrowing-Regeln, falls Teil der eingefrorenen Semantik;
- Effekt- und Capability-Analyse;
- Contract-Regeln für State, Events, Calls und Storage.

## 4. Invarianten
Unbekannte Typen dürfen nicht als sicher typgeprüft ausgegeben werden. Implizite Konvertierungen, Integerbreiten, Signedness und Overflow müssen eindeutig normiert sein. Jede Diagnose braucht eine stabile Regel-ID. Ein semantisch valider AST ist noch kein gültiges VM-Artefakt.

## 5. Implementierungsabgleich
Der eigenständige atclang-Tree enthält aktuell keinen separaten Rust-Crate für eine vollständige Semantic Engine. Der Monorepo-Mirror a-townchain/ai/atclang enthält zusätzliche Dateien wie types.rs und semantics.rs, die im eigenständigen atclang-HEAD fehlen. Dieser Drift ist dokumentiert und verhindert ungeprüfte Statusübernahme aus dem Mirror.

## 6. Offene Entscheidungen
Ownership-/Borrowing-Modell, Generics, Traits, vollständige Typrepräsentation, Effektmodell und Contract-Typen benötigen normative Entscheidungen. Ähnlichkeit zu Rust ist keine automatische Sprachregel.
