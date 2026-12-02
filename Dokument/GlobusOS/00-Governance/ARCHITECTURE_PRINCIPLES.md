# Architekturprinzipien

- Native Implementation First: bestehende native Implementierungen erweitern.
- Single Source of Truth: genau ein Owner pro Kernelmechanismus, ABI, Protokoll und Datenmodell.
- Modular by Design: klare Verantwortlichkeit, Schnittstelle, Lifecycle und Fehlervertrag.
- Microkernel Boundary: ShivaCore stellt Mechanismen und minimale Enforcement-Funktionen; GlobusOS implementiert OS-Policy und Dienste außerhalb des Kernels, soweit Verträge dies erlauben.
- Evidence First: Aussagen an Source-SHA, Tests, CI-Run und Artefakt binden.
- Keine Platzhalter als Implementierungsnachweis.

A-TownChain bleibt eigenständige Blockchain. KAI-OS ist die übergeordnete kryptografische KI-Betriebssystemarchitektur, keine zweite Kernelimplementierung.