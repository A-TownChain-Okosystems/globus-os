# A-TownChain Blockchain – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Bedrohungsmodell
- Byzantine-Fehlermodell, Quorum und Finalität
- Transaktionssignatur, Domain Separation, Replay-Schutz und Nonce-Regeln
- State-root-/Blockcommit-Atomizität und persistente Finalitätsnachweise
- Validator-Registrierung, Stake-Lifecycle und Quorum-Berechnung
- RPC-/P2P-Eingabevalidierung, DoS- und Eclipse-Schutz
- Supply-/Reward-Invarianten und reproduzierbare Golden Vectors

## Sicherheitsinvarianten
- Nur gültige, domain-separierte Transaktionen dürfen in den State Transition Pfad gelangen.
- Konsensentscheidungen müssen authentifizierte, eindeutig zugeordnete Votes und deterministische Quorum-Regeln verwenden.
- Ledgercommit und Finalitätsnachweis müssen crash-konsistent persistiert werden.
- Validator- und Stake-Lifecycle darf keine widersprüchlichen Registries erzeugen.
- RPC/P2P sind untrusted input boundaries.

## Offene Evidenz
Signed-vote/QC-Validierung, Quorum-Arithmetik, persistent finality proof, State Root im aktiven Blockmodell, Reward-/Supply-Invarianten und adversariale Netzwerk-/E2E-Tests sind einzeln nachzuweisen. Status: SECURITY_BASELINE / PROTOCOL_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.