# A-TownChain Blockchain – Dokumentationsbereich

**Architekturrolle:** Layer-1-Blockchain mit eigenem Ledger-, Konsens-, Transaktions-, Netzwerk- und Wirtschaftsprotokoll.

Hierher gehören Protokollarchitektur, Chain-Parameter, Konsens, Validatoren, Staking, Block-/State-Modell, Transaktionen, RPC, Netzwerk, Ökonomie, Tokenomics, Governance, Sicherheit, Audits und Golden Vectors.

## Verbindliche Grenzen
- Chain ID und Protokollparameter müssen gegen die normative Standards-SSOT geprüft werden.
- Konsens- und Ledgerzustand haben eine eindeutige Implementierungs-SSOT.
- ATC-VM ist die Ausführungsumgebung; Blockchain-Code darf keine zweite VM einführen.
- KI-Compute-Mining, PoS-Sicherheit und Tokenökonomie sind getrennt zu spezifizieren.
- CI-Erfolg allein ist kein End-to-End- oder Produktionsnachweis.

## Geplante Dokumentgruppen
`protocol/`, `consensus/`, `transactions/`, `economics/`, `rpc-network/`, `security/`, `audits/`, `evidence/`.
