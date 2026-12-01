# ATC-VM – Modulspezifikation

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Modul-Katalog
| Modulbereich | Verantwortung | Ownership |
|---|---|---|
| Bytecode-Container/Versionierung | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Decoder/Instruktionsdispatch | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Bytecode-Verifier | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Operand-/Call-Stack | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Linear Memory/Storage-Abstraktion | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Gas-/Fuel-/Ressourcenmessung | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Host-Function Interface | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Exception-/Trap-Modell | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Deterministische Runtime | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Debug-/Trace-/Profiling | VM-Ausführungsfunktion | TO_BE_MAPPED |
| Golden Vectors/Conformance | VM-Ausführungsfunktion | TO_BE_MAPPED |

## Integrationsgrenzen
- Normativer Bytecode-/Instruktionssatz
- ATCLang-Compiler-Backend als Producer
- A-TownChain-Execution Adapter als Consumer
- Host-Funktionen über versionierte und deterministische Verträge
- Keine Abhängigkeit von Aurora-Agenten oder nichtdeterministischen OS-Diensten im Konsenspfad

## Pflichtfelder
Bytecode version, opcode ID/encoding, verifier rule, stack effects, memory bounds, gas cost, trap semantics, host-call signature, state ownership, deterministic constraints, source path/symbol, tests and golden vectors.

Keine parallelen Decoder, Instruktionssets oder Runtime-Semantiken. Compiler-Backend und Chain-Adapter konsumieren denselben kanonischen Vertrag.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.