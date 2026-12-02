# 03 – System Subsystems

Dieser Bereich beschreibt OS-Subsysteme und ihre Trennung von Kernelmechanismen. Bestehende Packages unter `system/` bleiben maßgebliche Ownership-Kandidaten.

## Dokumente
- [Memory](MEMORY_ARCHITECTURE.md) · [Process](PROCESS_ARCHITECTURE.md) · [Scheduler](SCHEDULER_ARCHITECTURE.md)
- [Drivers](DRIVER_ARCHITECTURE.md) · [Storage](STORAGE_ARCHITECTURE.md) · [Filesystem](FILESYSTEM_ARCHITECTURE.md) · [Network](NETWORK_ARCHITECTURE.md)

Kein neues Package allein aufgrund des Architekturdiagramms erzeugen. Package-/Symbol-Owner und Consumer müssen zuerst nachgewiesen werden.