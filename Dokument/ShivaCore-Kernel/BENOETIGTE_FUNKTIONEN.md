# ShivaCore Kernel – Benötigte Funktionen

- CPU-/Architektur-Entry, HAL und frühe Initialisierung.
- Adressräume, Page Tables, Mapping- und Frame-Ownership.
- Thread-/Prozessgrundmechanismen und Ring-3-Übergang.
- Syscall-Entry, ABI-Validierung und Capability-Autorisierung.
- IPC-Endpunkte, Nachrichten-/Call-/Reply-Mechanismen.
- Interrupt-/Timer-Routing und Synchronisationsprimitive.
- Panic-/Fault-Behandlung, Diagnose und sichere Recovery.
- SMP/AP-Startup und Hardware-Enforcement erst nach spezifizierten Tests als abgeschlossen deklarieren.

## Abnahme
Jede Funktion benötigt Owner, kanonischen Implementierungspfad, API-/Fehlervertrag, Security-Anforderungen, Unit-/Integration-/E2E-Tests, Targets und exakte SHAs. Stubs, Traits oder erfolgreiche Builds allein gelten nicht als funktionsfähig. Status getrennt führen: SPEC_ONLY, IMPLEMENTED, TESTED, CI_VERIFIED, E2E_VERIFIED, VERIFIED, RESIDUAL, BLOCKED.