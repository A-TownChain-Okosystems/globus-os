# ShivaCore Kernel – Dokumentationsbereich

**Architekturrolle:** Microkernel und minimale Trusted Computing Base (TCB) von GlobusOS.

Hierher gehören ausschließlich ShivaCore-Kernelspezifikationen, Kernel-API-/ABI-Verträge (mit Verweis auf deren SSOT), Modul-Ownership, Speicher-/Prozess-/Capability-/IPC-/Syscall-Mechanismen, Scheduler, Interrupts, SMP, Boot-/Runtime-Nachweise und kernelbezogene Audits.

## Verbindliche Grenzen
- ShivaCore ist der Microkernel; GlobusOS ist das darauf aufbauende Betriebssystem.
- ABI-SSOT bleibt `system/shivacore-api`; keine parallele ABI-Kopie.
- AddressSpace, Syscall, Isolation und Synchronisationsprimitive erhalten jeweils eine eindeutige Implementierungs-Ownership.
- Konkrete Gerätetreiber gehören in den GlobusOS-Service-Space.
- DA-HEFT-/Accelerator-Planung und Ring-3-Scheduling bleiben getrennte Verantwortlichkeiten.
- Dokumentierte Zielanforderungen sind nicht automatisch implementiert oder verifiziert.

## Freigabekriterien
Jede Aussage zu Implementierung oder Verifikation muss auf exakte Source-SHAs, Symbole, Tests und CI-/Boot-Evidenz zurückgeführt werden. Die bestehende M0-/Migrationsfreigabe bleibt maßgeblich; diese Ordneranlage hebt keine Blocker auf.

## Geplante Dokumentgruppen
`architecture/`, `specifications/`, `decisions/`, `audits/`, `build-boot/`, `evidence/`.
