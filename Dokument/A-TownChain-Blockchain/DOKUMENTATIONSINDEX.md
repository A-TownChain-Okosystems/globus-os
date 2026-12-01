# A-TownChain Blockchain – Dokumentationsindex

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`

## Kernartefakte
- [README](README.md)
- [Gesamtarchitektur](GESAMTARCHITEKTUR.md)
- [Modulspezifikation](MODULSPEZIFIKATION.md)
- [Abhängigkeitsgraph](ABHAENGIGKEITSGRAPH.md)
- [Security-Modell](SECURITY_MODELL.md)
- [Runtime](RUNTIME.md)
- [Architecture Decisions](ARCHITEKTUR_DECISIONS.md)

## Architekturvertiefung
- [Layer](LAYER.md)
- [Grenzen](GRENZEN.md)
- [Eckdaten](ECKDATEN.md)
- [Benötigte Funktionen](BENOETIGTE_FUNKTIONEN.md)

## Kritische Prüfpunkte
ATC-STD-600 u64/Ed25519 gegenüber Code u128/secp256k1/SHA-256 bleibt bis zur normativen Klärung BLOCKED. State Root, atomarer Blockcommit, persistente Finalität, authentifizierte Votes und Validator-/Stake-Konsistenz benötigen separate Nachweise.

## Reifegrad
Protokollbaselines dokumentiert; normative Parameter- und Implementierungsübereinstimmung sowie Multi-Node-/Crash-Recovery-E2E offen.
