# ATC-VM – Runtime

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Ausführungs-Lifecycle
1. Bytecode-Container und Version prüfen
2. Bytecode gemäß normiertem Verfahren verifizieren
3. Execution Context, State und Ressourcenbudget initialisieren
4. Instruktionen deterministisch ausführen und Host-Calls autorisieren
5. Trap-/Out-of-Gas-/Fehlerzustände ohne Teilcommit behandeln
6. Ergebnis und State-Diff an aufrufende Chain-Transaktion übergeben

## Determinismusvertrag
Zeit, Zufall, Host-I/O, Storage, Fehler und Ressourcenverbrauch müssen vollständig als normierte Inputs/Outputs behandelt werden. Kein nondeterministischer Side Effect darf in State Transition einfließen.

## Evidence
Golden Vectors, cross-implementation differential tests, fuzzing, resource-limit tests, state-root comparison und exact source SHA sind Release-Gates. Status: RUNTIME_BASELINE / CROSS-NODE EVIDENCE OPEN.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.