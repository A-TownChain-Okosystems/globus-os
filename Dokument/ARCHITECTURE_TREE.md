# KAI / A-TownChain – Dokumentations-Architekturbaum

Dieser Baum organisiert die technische Dokumentation nach den sieben eigenständigen Architekturdomänen. Die Verzeichnisstruktur ist eine Navigations- und Ownership-Konvention, keine Behauptung über Implementierungsreife.

```text
Dokument/
├── ARCHITECTURE_TREE.md
├── ShivaCore-Kernel/
│   └── README.md
├── GlobusOS/
│   └── README.md
├── A-TownChain-Blockchain/
│   └── README.md
├── ATCLang/
│   └── README.md
├── ATC-VM/
│   └── README.md
├── Aurora-AI/
│   └── README.md
└── Genesis-Engine/
    └── README.md
```

## Architekturrollen

| Domäne | Architekturrolle | Abgrenzung |
|---|---|---|
| ShivaCore Kernel | Microkernel und minimale TCB | privilegierte Mechanismen; keine vollständige OS-Service-Sammlung |
| GlobusOS | Betriebssystem und Service-/User-Space | baut auf ShivaCore auf; konkrete Gerätedienste bleiben außerhalb des Kernel-TCB |
| A-TownChain Blockchain | Layer-1-Blockchain und Konsens-/Ledger-System | Chain-Protokoll und Ökonomie; keine Kernel- oder VM-Duplikate |
| ATC-VM | deterministische Ausführungsumgebung | führt ATC-Bytecode aus; keine zweite VM-Implementierung |
| ATCLang | Programmiersprache und Compiler | Quell-/Vertragsebene; Backend-Ziel ist die kanonische ATC-VM |
| Aurora-AI | eigenständiges KI-System | AI-Runtime und Modell-/Toolarchitektur; nicht Teil der Blockchain oder des Kernel-TCB |
| Genesis Engine | Games-/Software-Entwicklungsdomäne | baut auf den freigegebenen Plattform- und KI-Schnittstellen auf |

## Ablage- und Governance-Regeln

1. Jedes Dokument erhält genau eine primäre Domänen-Ownership. Domänenübergreifende Verträge gehören in einen gemeinsamen Architektur-/Integrationsbereich, sobald dieser normativ festgelegt ist.
2. Standards-SSOT bleibt die normative Quelle für Standards und Freigaben. Diese Ablage ist kein Ersatz dafür.
3. Bestehende Dokumente werden erst nach Inhalts- und Linkprüfung verschoben; Dateinamen allein reichen nicht für eine Zuordnung.
4. Referenzen aus Code, CI, Skripten und Markdown müssen bei jeder späteren Verschiebung aktualisiert und geprüft werden.
5. Statuswerte wie IMPLEMENTED, TESTED, CI_VERIFIED, E2E_VERIFIED und VERIFIED benötigen jeweils passende Evidenz am exakten Commit-SHA.
6. Keine Architekturdomäne darf eine zweite Implementierung für Kernel, ABI, Blockchain, VM, Wallet oder andere bereits definierte SSOT-Komponenten einführen.

## Aktueller Organisationsstatus

Die sieben Domänenordner und ihre Einstiegspunkte sind angelegt. Die bestehenden 161 Markdown-Dateien wurden zuvor gesammelt unter `Dokument/` verschoben; sie sind mit diesem Commit noch nicht vollständig in die sieben Domänenordner einsortiert. Die inhaltliche Klassifikation und Prüfung aller internen/externalen Referenzen ist ein separater Arbeitsschritt.
