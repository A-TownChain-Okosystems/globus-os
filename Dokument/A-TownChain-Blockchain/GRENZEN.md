# A-TownChain Blockchain – Grenzen

- Keine UI-, Aurora- oder Genesis-Policy im Konsenspfad.
- ATC-VM ist separate Ausführungsumgebung; Chain kontrolliert Transaktions- und Blockcommit.
- Wallet/SDK sind Clients und duplizieren keine Ledger-/Konsens-SSOT.
- PoS-Sicherheit und AI-Compute-Mining sind getrennte Pfade.
- Keine Admin-Konsensübersteuerung; Protokolländerungen benötigen normative Freigabe.

## Normative Grenze
Bei Widerspruch zwischen Code, SDK, Wallet und Standard gilt die zuständige normative Standards-SSOT bis zur formalen Änderung. Keine Parameter-/Signaturschema-Änderung ohne ADR, Golden Vectors und RPC-Roundtrip.