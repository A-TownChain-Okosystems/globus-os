# ATC-VM – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Verantwortung
Kanonische virtuelle Maschine für deterministische Ausführung des ATC-Bytecodeformats.

## Modulbereiche
- Bytecode-Container/Versionierung
- Decoder/Instruktionsdispatch
- Bytecode-Verifier
- Operand-/Call-Stack
- Linear Memory/Storage-Abstraktion
- Gas-/Fuel-/Ressourcenmessung
- Host-Function Interface
- Exception-/Trap-Modell
- Deterministische Runtime
- Debug-/Trace-/Profiling
- Golden Vectors/Conformance

## Integrationsverträge
- Normativer Bytecode-/Instruktionssatz
- ATCLang-Compiler-Backend als Producer
- A-TownChain-Execution Adapter als Consumer
- Host-Funktionen über versionierte und deterministische Verträge
- Keine Abhängigkeit von Aurora-Agenten oder nichtdeterministischen OS-Diensten im Konsenspfad

## Execution Pipeline
Bytecode Container → Version/Bounds Validation → Verifier → Execution Context → Deterministic Interpreter/Runtime → Host Interface → Result/State Diff.

## Prinzipien
Eine VM-SSOT, deterministische Semantik, explizite Ressourcenbudgets, versionierte Host Contracts und reproduzierbare Golden Vectors. Status: ARCHITECTURE_BASELINE / REVIEW REQUIRED.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.