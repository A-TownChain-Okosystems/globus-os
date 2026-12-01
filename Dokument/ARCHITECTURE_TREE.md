# KAI / A-TownChain – Dokumentations-Architekturbaum

Die sieben Domänenordner verwenden ein einheitliches Set von sieben Architekturartefakten. Die Dokumente sind jeweils domänenspezifisch formuliert; sie sind Baselines und keine pauschalen Implementierungsnachweise.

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

| Artefakt | Dateiname |
|---|---|
| Gesamtarchitektur | `GESAMTARCHITEKTUR.md` |
| Modulspezifikation | `MODULSPEZIFIKATION.md` |
| Abhängigkeitsgraph | `ABHAENGIGKEITSGRAPH.md` |
| Security-Modell | `SECURITY_MODELL.md` |
| Runtime | `RUNTIME.md` |
| Architecture Decisions | `ARCHITEKTUR_DECISIONS.md` |
| Dokumentationsindex | `DOKUMENTATIONSINDEX.md` |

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

## Verbindliche Dokumentationsregeln

1. Standards-SSOT bleibt die normative Quelle; diese Ordnerstruktur ist kein Ersatz dafür.
2. Implementierungs-SSOT, ABI, Protokoll und Runtime-Semantik dürfen nicht dupliziert werden.
3. Konzeptionelle Module und Abhängigkeiten sind klar von verifizierten Source-/Symbolbefunden zu trennen.
4. Architekturentscheidungen gelten nur mit belegter Autorität, Standardversion, Klausel und Freigabe als ACCEPTED.
5. CI grün ist nicht gleich E2E_VERIFIED oder VERIFIED.
6. Jede Verschiebung bestehender Dokumente erfordert Link- und Consumer-Prüfung.
7. Jeder Domänenindex muss den Status der sieben Artefakte und offene Evidenz sichtbar halten.

## Status

Alle sieben Domänenordner enthalten jeweils die sieben geforderten Architekturartefakte sowie ihren README-Einstieg. Die Dokumente sind initiale Architektur-Baselines. Source-/Symbolinventare, normative Referenzen, vollständige Abhängigkeitsgraphen, Threat Models und SHA-gebundene Runtime-Evidenzen bleiben domänenspezifische Folgearbeiten.
