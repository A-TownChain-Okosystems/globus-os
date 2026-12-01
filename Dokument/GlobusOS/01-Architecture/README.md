# 01 – Architecture

Dieser Bereich beschreibt GlobusOS als Betriebssystem oberhalb des ShivaCore-Microkernels. Der Architekturbaum bildet Verantwortlichkeiten ab und ist nicht identisch mit der Verzeichnisstruktur.

## Dokumente
- [Systemarchitektur](SYSTEM_ARCHITECTURE.md)
- [Architekturbaum](ARCHITECTURE_TREE.md)
- [Layer-Modell](LAYER_MODEL.md)
- [Modulkatalog](MODULE_CATALOG.md)
- [Modulgrenzen](MODULE_BOUNDARIES.md)
- [Systemkomponenten](SYSTEM_COMPONENTS.md)

## Leitlinie
Kernelmechanismen bleiben in ShivaCore. OS-Policy, Treiber und Systemdienste gehören in GlobusOS-Service-/User-Space, soweit die vorhandenen Kernel- und IPC-Verträge dies ermöglichen.