# ShivaCore – Architecture Decision Records (ADR Index)

> Status: DECISION_REGISTER_BASELINE  
> Zweck: zentrale Erfassung bestätigter Architekturentscheidungen und offener Entscheidungen

## 1. Entscheidungsregeln

Jede Entscheidung erhält ID, Status, Datum, Kontext, Entscheidung, Konsequenzen, betroffene SSOTs und Evidenz. Statuswerte: PROPOSED, ACCEPTED, SUPERSEDED, REJECTED. Eine PROPOSED-Entscheidung ist keine normative Freigabe. Bereits freigegebene Standards haben Vorrang vor diesem Index.

## 2. Aktuell dokumentierte Entscheidungen / Constraints

| ID | Status | Entscheidung / Constraint | Auswirkung |
|---|---|---|---|
| SC-ADR-001 | ACCEPTED* | ShivaCore ist der Microkernel und minimale TCB von GlobusOS. | Kernelumfang auf notwendige Mechanismen begrenzen. |
| SC-ADR-002 | ACCEPTED* | Konkrete Gerätetreiber gehören in GlobusOS-Service-Space. | Kernel darf Discovery, IRQ-Routing und DMA-Autorisierungsprimitive bereitstellen, aber keinen Treiberstack aufnehmen. |
| SC-ADR-003 | ACCEPTED* | `system/shivacore-api` ist ABI-SSOT. | Keine parallele ABI-Implementierung im Kernel. |
| SC-ADR-004 | ACCEPTED* | AddressSpace besitzt eine einzige Implementierungs-Ownership. | Keine zweite AddressSpace-Kopie in Process. |
| SC-ADR-005 | ACCEPTED* | `scheduler.rs` und `user_sched.rs` haben getrennte Verantwortlichkeiten. | DA-HEFT/Accelerator-Planung nicht mit Ring-3-Scheduling vermischen. |
| SC-ADR-006 | ACCEPTED* | Migration erfolgt additiv und erst nach vollständiger M0-Analyse. | Zunächst Fassaden/Re-Exports; keine ungesicherte Massenverschiebung. |
| SC-ADR-007 | PROPOSED | Zielverzeichnisstruktur und Modulgruppen in den Architektur-/Modulspezifikationen. | Erst nach symbolgenauer Ownership-Analyse und Standards-Abgleich verbindlich machen. |
| SC-ADR-008 | PROPOSED | M1-Ownership-Matrix als verpflichtender Freigabenachweis für jeden Quellumzug. | Jede Datei/Symbol erhält genau einen Owner und einen kanonischen Zielpfad. |

`ACCEPTED*` bedeutet: aus bereits dokumentierten Projektvorgaben übernommen; vor Veröffentlichung als normativer Standard müssen die exakten Standard-IDs/-Versionen aus der Standards-SSOT referenziert werden.

## 3. Offene Entscheidungen

- Soll die finale Kernel-Struktur fachlich nach Mechanismen oder nach architekturspezifischen Subsystemen gruppiert werden?
- Welche der bestehenden VFS-/ATCFS-/RAM-Disk-/Console-/Input-Funktionen sind TCB-Mechanismen und welche müssen in Service-Space?
- Wie werden Capability authority, object lifecycle, derivation und revocation über Module hinweg exakt aufgeteilt?
- Welche minimale SMP-API und welcher Per-CPU-Ownership-Vertrag werden normativ?
- Welche Artefakt-/Evidence-Manifeste sind release-blockierend und wie werden sie in CI als required checks erzwungen?

## 4. Änderungsprotokoll

Jede neue Entscheidung muss den auslösenden Befund, die betroffenen Dokumente/Standards, Alternativen, Sicherheitsfolgen, Migrationskosten und Akzeptanztests dokumentieren. Geänderte Entscheidungen werden nicht still überschrieben; sie erhalten einen neuen ADR-Eintrag und verweisen auf den ersetzten Beschluss.
