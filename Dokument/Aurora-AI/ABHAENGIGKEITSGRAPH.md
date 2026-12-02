# Aurora-AI – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `Aurora-AI`  
> Keine Modell-/Runtime-/Releasefreigabe.

## Vorgesehene Kanten
1. Model-/Tokenizer-/Dataset-Versionen und Provenance-Verträge
2. OS-Ressourcen über GlobusOS APIs; keine Kernel-TCB-Erweiterung
3. Tools über explizite Connector-/Capability-Schnittstellen
4. Genesis und Clients über versionierte AI APIs
5. Keine Autorität über Blockchain-Konsens oder VM-State

## Layering
Model artifacts → tokenizer/runtime → orchestration → policy gate → tool adapter. Memory reads/writes laufen über provenance- und retention-gesicherte Schnittstellen. Clients integrieren Aurora über versionierte APIs; Aurora darf nicht ungeprüft Chain-/Kernelauthority erhalten.

## Graphanforderungen
ModelHub adapters, model loading, tool registry, connectors, memory backends, policy engine, inference backends und clients getrennt abbilden. Data-flow und control-flow edges sowie side-effect boundaries separat markieren.

Status: DOMAIN_GRAPH_BASELINED / RUNTIME_AND_DATAFLOW_GRAPH_OPEN.

---
Governance: Änderungen mit Owner, Modell-/API-Version, Provenance, Standardsreferenz und Evidence dokumentieren.