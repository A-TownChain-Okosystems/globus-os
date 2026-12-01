# ATCLang – Intermediate Representation (ATC-IR)

> Status: SPEC-DRAFT / IMPLEMENTATION AND CONFORMANCE OPEN  
> Draft-ID: ATC-IR-001 v0.1.0

## 1. Zweck
ATC-IR ist die versionierte Schnittstelle zwischen semantischer Analyse und Backend. Sie entkoppelt Quellsprachdetails von ATCB-Codegenerierung und definiert überprüfbare Invarianten für Typen, Kontrollfluss, Datenfluss und Host-Grenzen.

## 2. Aktueller Status
specs/ir/SPEC.md beschreibt ausdrücklich ein Spezifikationsgrundgerüst. Spec-Freeze, vollständige Node-Modelle, Implementierung und Conformance-Evidence stehen aus. Das Vorhandensein von crates/atc-core/src/ir.rs beweist keine normative oder vollständige IR.

## 3. Vorgesehene Inhalte
Deklarationen/Funktionen/Entry Points; typisierte Werte und explizite Konvertierungen; Basic Blocks und Kontrollflusskanten; lokale Werte und Datenfluss; Calls und Calling Convention; Storage-Operationen; Events/Fehlerpfade; deklarierte Host-Imports und Capability-Anforderungen; Ressourcen-/Gas-Operationen; deterministische Metadaten.

## 4. Invarianten
Identischer AST plus identische Semantikversion erzeugt identische kanonische IR. Jede Node ist versioniert. Untypisierte oder inkonsistente IR wird abgelehnt. Kontrollflusskanten und Entry Points sind valide. Host-Operationen sind explizit. Kanonische Serialisierung übernimmt keine Hash-Map-Reihenfolge oder Plattformdaten.

## 5. Validator
Ein unabhängiger IR-Validator prüft Typkonsistenz, Referenzen, Kontrollfluss, Datenfluss, Ressourcenannotation, Capability-Anforderungen und Serialisierung.

## 6. Conformance
IR round-trip, deterministische Serialisierung, ungültige Node-ID, fehlende Typinformation, ungültiger Blockverweis, unerreichbarer Entry Point und Capability-Inkonsistenz.

## 7. Freigabe
Normativ/implementiert erst nach Spec-Freeze, Rust-Implementierung, negativen Tests, Golden Vectors, CI-Evidence und Security Review für denselben SHA.
