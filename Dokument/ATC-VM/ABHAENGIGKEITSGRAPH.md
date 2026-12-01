# ATC-VM – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Vorgesehene Kanten
1. Normativer Bytecode-/Instruktionssatz
2. ATCLang-Compiler-Backend als Producer
3. A-TownChain-Execution Adapter als Consumer
4. Host-Funktionen über versionierte und deterministische Verträge
5. Keine Abhängigkeit von Aurora-Agenten oder nichtdeterministischen OS-Diensten im Konsenspfad

## Schichten
Bytecode format/spec → decoder/verifier → execution engine → deterministic host API → chain state adapter. ATCLang produziert Artefakte; Chain ruft VM auf und verwaltet Transaktions-/Blockcommit.

## Regeln
VM-Konsenspfad darf keine Netzwerk-, wall-clock-, nondeterministic AI- oder beliebigen OS-Abhängigkeiten besitzen. Alle Host Calls sind explizit, versioniert und deterministic. Status: DOMAIN_GRAPH_BASELINED / CODE GRAPH OPEN.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.