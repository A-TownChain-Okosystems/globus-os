# A-TownChain Blockchain – Modulspezifikation

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Modul- und Ownership-Katalog
| Modulbereich | Verantwortung | Ownership |
|---|---|---|
| Chain-Konfiguration/Genesis | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Transaktionsformat/Signatur/Mempool | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Blockmodell/State Transition | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Konsens/Finalität | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Validator Registry/Staking | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Reward-/Fee-/Supply-Ledger | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| P2P-Netzwerk/Sync | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| RPC/API/Wallet-Anbindung | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| ATC-VM Execution Adapter | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Governance/Upgrade | Protokoll-/Node-Funktion | TO_BE_MAPPED |
| Golden Vectors/Conformance | Protokoll-/Node-Funktion | TO_BE_MAPPED |

## Abgrenzungen
- Normative ATC-Standards-SSOT und versionierte Chain-Parameter
- ATC-VM als einzige Smart-Contract-Ausführungsumgebung
- Wallet-/SDK-Integrationen über kanonisches Transaktionsformat
- Knotenbetrieb auf GlobusOS/unterstützten Plattformen ohne OS-Policy in Konsenslogik

## Pflichtfelder
Normative Spec-ID/Version, crate/path, public API, State owner, determinism constraints, persistent schema, network messages, error/retry semantics, upgrade compatibility, tests/Golden Vectors, consumers, exact SHA.

Validator Registry, Bridge Validator Registry, Reward Ledger, State Root und Block Commit müssen auf eine konsistente SSOT abgebildet werden. F64-basierte Quorum-Berechnung oder ungesicherte Votes sind als Review-Risiken zu behandeln, nicht als akzeptierte Protokollverträge.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.