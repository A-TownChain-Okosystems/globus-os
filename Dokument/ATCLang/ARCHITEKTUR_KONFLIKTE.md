# ATCLang – Architekturkonflikte und offene Entscheidungen

> Status: OPEN FINDINGS / NO IMPLEMENTATION AUTHORIZATION

## P0 – Source-of-Truth und Mirror-Drift
Das eigenständige atclang-Repository und der Mirror a-townchain/ai/atclang sind nicht identisch. 14 gemeinsame Dateien weichen per Blob-SHA ab; 10 zusätzliche Dateien liegen nur im Mirror. Synchronisationsrichtung und Freigabeautorität müssen verbindlich festgelegt werden. Keine automatische Übernahme von Mirror-Code.

## P0 – Compiler-Interpreter gegenüber kanonischer ATC-VM
atclang enthält crates/atc-core/src/vm.rs mit einem lokalen deterministischen Stack-Interpreter. Gleichzeitig benennt die README die kanonische ATC-VM unter a-townchain/components/vm und das Release-Gate hält die vollständige Integration OPEN. Der lokale Interpreter darf nicht zur zweiten produktiven Ausführungsautorität werden. Seine Rolle muss auf Test-/Entwicklungs-/Differentialzwecke begrenzt oder formal anders entschieden werden.

## P1 – Bytecode- und VM-Ownership
ATC-BC-001 v1.0.0-FROZEN liegt im atclang-Repository und trägt dort die normative ATCB-v1-Definition. Die ATC-VM konsumiert und verifiziert dieses Format. Diese Trennung muss in Repo-Standards, VM-Schnittstellen und Release-Gates konsistent bleiben.

## P1 – ATCA-Artefakt gegenüber ATCE/0x02
atclang-Dokumente beschreiben eine ATCA-Artefaktschicht; im Ökosystem existiert zusätzlich die ATCE/0x02-Hüllenvorgabe. Zuordnung, Versionierung und Hash-Grenze müssen anhand der aktuellen normativen SSOT abgeglichen werden. Keine Form darf stillschweigend als austauschbar gelten.

## P1 – IR, ABI, Stdlib und Gas
ATC-IR-001, ATC-ABI-001, ATC-STDLIB-001, ATC-VM-001 und ATCB-ATVM-EXECUTION-001 sind in den geprüften Spezifikationen Drafts. Vorhandene Dateien und Teilimplementierungen schließen diese Verträge nicht.

## P1 – Sprachmandate
ATC-STD-100 v2.0.0 ordnet Rust den System-/Security-/Consensus-/Execution-TCBs und ATCLang der nativen Anwendungsschicht zu; der Compiler soll Rust-first sein. Ältere ATCLang-First-Formulierungen dürfen diese Layer-Trennung nicht aufheben. Abweichungen sind über Standards-Governance zu klären.

## P1 – Contract-Unterstützung
Der aktuelle atclang-Status dokumentiert Contract-Unterstützung mit null und das E1-Gate als fail-closed. Smart-Contract-Syntax, ABI, Storage, Events und Ausführung sind erst nach vollständigem Lowering und kanonischer VM-E2E als implementiert zu deklarieren.

## P2 – Reifegrad und Evidence
Lokale Testzahlen und einzelne erfolgreiche Security-/Quality-Runs dürfen nicht zu CONFORMANCE_VERIFIED oder PRODUCTION_READY hochgestuft werden. Erforderlich ist ein vollständiger SHA-gebundener Test-, Verifier-, VM-, Determinismus- und Release-Evidence-Satz.
