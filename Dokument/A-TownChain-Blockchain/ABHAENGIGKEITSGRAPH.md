# A-TownChain Blockchain – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Vorgesehene Kanten
1. Normative ATC-Standards-SSOT und versionierte Chain-Parameter
2. ATC-VM als einzige Smart-Contract-Ausführungsumgebung
3. Wallet-/SDK-Integrationen über kanonisches Transaktionsformat
4. Knotenbetrieb auf GlobusOS/unterstützten Plattformen ohne OS-Policy in Konsenslogik

## Layering
P2P/RPC → Transaction/Block validation → Consensus and state transition → ATC-VM execution adapter → persistent ledger. Wallet/SDK are clients; they do not own consensus or chain state.

## Graphregeln
Konsens darf keine UI-/AI- oder nichtdeterministischen Host-Abhängigkeiten besitzen. VM-Abhängigkeiten sind explizit und versioniert. Persistenz- und Commit-Kanten müssen Transaktionsatomizität erhalten. Build-, runtime-, test-only- und optional edges getrennt erfassen.

Status: DOMAIN_GRAPH_BASELINED / CODE_GRAPH_OPEN. Vollständiger crate/symbol graph, cycle report, call graph, message schemas, generated inputs und SHA-256 Artefakt fehlen noch.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.