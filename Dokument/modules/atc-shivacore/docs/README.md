# ShivaCore Architecture Documentation

Diese Dokumentationssammlung beschreibt ShivaCore als Microkernel von GlobusOS, die Architekturgrenzen, Modul-Ownership, Abhängigkeiten, Security, Boot/Runtime und die kontrollierte Migration.

## Architektur und Spezifikationen

1. [Gesamtarchitektur](SHIVACORE_ARCHITECTURE.md) – Systemkontext, Layer, TCB-Grenzen und Architekturprinzipien.
2. [Modul- und Ownership-Spezifikation](SHIVACORE_MODULE_SPECIFICATION.md) – bestehende Module, fachliche Gruppen und M1-Auditfelder.
3. [Abhängigkeitsgraph](SHIVACORE_DEPENDENCY_GRAPH.md) – erlaubte Layer-Richtungen und Anforderungen an den vollständigen Symbolgraphen.
4. [Security- und Capability-Modell](SHIVACORE_SECURITY_MODEL.md) – Trust Boundaries, Capability, Isolation, IPC, Syscall und DMA.
5. [Boot-Kette und Runtime](SHIVACORE_BOOT_AND_RUNTIME.md) – Build-Vertrag, Boot-Stufen, Runtime-Checkpoint und Evidenz.
6. [Architecture Decision Records](SHIVACORE_ARCHITECTURE_DECISIONS.md) – Entscheidungsregister und offene Architekturentscheidungen.

## Migrations- und Auditnachweise

- [Kernel-Layout-Migrationsplan](SHIVACORE_KERNEL_LAYOUT_MIGRATION.md)
- [M0 Source-/Dependency-Inventar](SHIVACORE_KERNEL_LAYOUT_M0_INVENTORY.md)
- [M0 Tree- und CI-Audit](SHIVACORE_KERNEL_LAYOUT_M0_CI_TREE_AUDIT.md)
- [PR #149 CI-Follow-up](SHIVACORE_KERNEL_LAYOUT_PR149_CI_FOLLOWUP_2026-12-01.md)
- [Dokumentations-Vollständigkeits-Audit](SHIVACORE_DOCUMENTATION_COMPLETENESS_AUDIT_2026-12-01.md) – Befunde, Prioritäten und Freigabe-Gates

## Status

Die neuen Architekturtexte konsolidieren bekannte Projektvorgaben und die M0-Befunde. Sie sind keine Behauptung vollständiger Implementierung. Der symbolgenaue Abhängigkeitsgraph, die vollständige Modul-Ownership-Klassifikation und SHA-gematchte Boot-Baselines bleiben offen. Quellcodeverschiebungen bleiben bis zum Abschluss der M0-Gates gesperrt.

## Dokumentationsregeln

- Jede technische Aussage ist als bestätigter Ist-Stand, Zielanforderung oder offener Nachweis kenntlich zu machen.
- Keine Implementierungs- oder Verifikationsclaims allein aufgrund von Dateinamen, Platzhaltern oder Workflow-Definitionen.
- Architekturänderungen müssen mit Standardreferenz, ADR, Abhängigkeitsauswirkung, Tests und exaktem SHA dokumentiert werden.
