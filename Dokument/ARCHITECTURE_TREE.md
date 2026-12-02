# KAI / A-TownChain – Dokumentations-Architekturbaum

Die sieben Domänenordner verwenden einen einheitlichen Dokumentensatz. Die Dokumente sind domänenspezifische Architektur-Baselines, keine pauschalen Implementierungsnachweise.

## Struktur

```text
Dokument/
├── ARCHITECTURE_TREE.md
├── ShivaCore-Kernel/
├── GlobusOS/
├── A-TownChain-Blockchain/
├── ATCLang/
├── ATC-VM/
├── Aurora-AI/
└── Genesis-Engine/
```

## Einheitlicher Dokumentensatz je Domäne

| Thema | Dateiname |
|---|---|
| README / Einstieg | README.md |
| Gesamtarchitektur | GESAMTARCHITEKTUR.md |
| Modulspezifikation | MODULSPEZIFIKATION.md |
| Abhängigkeitsgraph | ABHAENGIGKEITSGRAPH.md |
| Security-Modell | SECURITY_MODELL.md |
| Runtime | RUNTIME.md |
| Architecture Decisions | ARCHITEKTUR_DECISIONS.md |
| Dokumentationsindex | DOKUMENTATIONSINDEX.md |
| Layer | LAYER.md |
| Grenzen | GRENZEN.md |
| Eckdaten | ECKDATEN.md |
| Benötigte Funktionen | BENOETIGTE_FUNKTIONEN.md |

## Domänenrollen

| Domäne | Rolle |
|---|---|
| ShivaCore-Kernel | Microkernel und minimale TCB |
| GlobusOS | Betriebssystem und Service-/User-Space |
| A-TownChain-Blockchain | Layer-1-Protokoll, Ledger und Konsens |
| ATCLang | Sprache und Compiler |
| ATC-VM | kanonische deterministische Bytecode-Ausführung |
| Aurora-AI | eigenständiges KI-System |
| Genesis-Engine | Games-/Software-Entwicklungsplattform |

## Dokumentationsregeln

1. Standards-SSOT bleibt die normative Quelle; Dokumente duplizieren keine Standards oder Implementierungs-SSOTs.
2. Konzept, Soll-Funktion, vorhandener Code und verifizierte Funktion strikt unterscheiden.
3. Zahlenwerte benötigen Standardversion/Klausel oder sind ausdrücklich als Projektvorgabe/offener Prüfpunkt zu kennzeichnen.
4. Architekturentscheidungen gelten nur mit belegter Autorität, Version, Klausel und Freigabe als ACCEPTED.
5. CI grün ist nicht gleich E2E_VERIFIED oder VERIFIED.
6. Jede Funktion benötigt Owner, Source-Pfad, Vertrag, Tests und SHA-gebundene Evidence.
7. Ungeklärte Ownership, widersprüchliche Spezifikationen oder fehlende Sicherheitsnachweise bleiben BLOCKED.

## Status

Alle sieben Domänenordner besitzen die vier zusätzlichen Dokumente LAYER, GRENZEN, ECKDATEN und BENOETIGTE_FUNKTIONEN. Zusammen mit dem bestehenden Satz sind die Themenbereiche strukturell dokumentiert. Vollständige Source-/Symbolinventare, normative Referenzen, Codegraphen, Threat Models und E2E-Evidenz bleiben Folgearbeiten.
