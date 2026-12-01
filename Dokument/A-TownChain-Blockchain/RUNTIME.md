# A-TownChain Blockchain – Runtime

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Node Lifecycle
1. Chain-ID und Protokollversion gegen Konfiguration prüfen
2. Persistenten Ledgerzustand und Validatorstatus rekonstruieren
3. P2P-Synchronisation und Node-Rolle initialisieren
4. Transaktionen validieren, ausführen und Blockkandidaten bilden
5. Konsensnachweise prüfen, State atomar committen und persistieren
6. RPC/Events publizieren; Recovery-/Reorg-/Finality-Regeln beachten

## Laufzeitverträge
Startup recovery, chain identity, database schema version, validator role, mempool admission, block proposal, vote/QC verification, VM execution, state commit, finality persistence, RPC publication und graceful shutdown spezifizieren.

## Determinismus und Recovery
Keine wall-clock-/random-/network-dependent Semantik ohne normierte Eingabe. Crash zwischen Execute/Commit/Finality muss reproduzierbar und ohne inkonsistenten State behandelbar sein. E2E-Tests müssen denselben Block-/State-Root über unabhängige Nodes nachweisen.

Status: RUNTIME_BASELINE / L1_E2E_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.