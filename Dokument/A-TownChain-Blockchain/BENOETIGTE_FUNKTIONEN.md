# A-TownChain Blockchain – Benötigte Funktionen

- Transaktionsdekodierung, Signatur-/Domain-/Replay-Prüfung und Mempool.
- Blockmodell, deterministische State Transition und State Root.
- Validator Registry, Stake-Lifecycle, Vote-/QC-Verifikation und Quorum.
- Blockproduktion, Finalität und persistente Commit-Proofs.
- Reward-, Fee-, Supply- und Halving-Ledger.
- P2P-Discovery, Synchronisation, Anti-DoS und Reorg-Regeln.
- RPC/API, Wallet-/SDK-Roundtrip und Eventstream.
- Golden Vectors, Multi-Node-E2E und Crash-Recovery-Tests.

## Abnahme
Jede Funktion benötigt deterministische Spezifikation, eindeutigen State-Owner, negative Tests, Golden Vectors, Multi-Node-/Crash-Recovery-E2E und SHA-gebundene Evidence. Insbesondere Quorum, QC-Signaturen, State Root und Ledgercommit sind getrennte Abnahmekriterien.