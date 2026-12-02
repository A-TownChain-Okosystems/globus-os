# A-TownChain Blockchain – Gesamtarchitektur

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Verantwortung
Layer-1-Blockchain mit Ledger-, Konsens-, Transaktions-, Validator-, P2P-, RPC- und Wirtschaftsprotokoll.

## Modulbereiche
- Chain-Konfiguration/Genesis
- Transaktionsformat/Signatur/Mempool
- Blockmodell/State Transition
- Konsens/Finalität
- Validator Registry/Staking
- Reward-/Fee-/Supply-Ledger
- P2P-Netzwerk/Sync
- RPC/API/Wallet-Anbindung
- ATC-VM Execution Adapter
- Governance/Upgrade
- Golden Vectors/Conformance

## Integrationskanten
- Normative ATC-Standards-SSOT und versionierte Chain-Parameter
- ATC-VM als einzige Smart-Contract-Ausführungsumgebung
- Wallet-/SDK-Integrationen über kanonisches Transaktionsformat
- Knotenbetrieb auf GlobusOS/unterstützten Plattformen ohne OS-Policy in Konsenslogik

## Zustandsmodell
Transaktionen werden nach Protokollvalidierung in deterministische State Transitions überführt. Blockannahme, Konsensnachweis, Ledgercommit und Persistenz müssen als atomare bzw. crash-konsistente Übergänge spezifiziert werden.

## Prinzipien
Determinismus, eindeutige Ledger-/Konsens-SSOT, versionierte Protokollparameter, reproduzierbare Golden Vectors und Trennung von Konsens, Ausführungs-VM und Off-chain Services.

Status: ARCHITECTURE_BASELINE / REVIEW REQUIRED; keine Aussage über vollständige L1-Funktionalität.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.