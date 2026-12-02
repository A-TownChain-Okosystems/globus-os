# ATC-VM – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Sicherheitskontrollen
- Container-/Version-/Längenvalidierung vor Ausführung
- Verifier- und Stack-/Memory-Safety
- Integer-/Overflow-/Bounds-Regeln
- Gas-/Fuel-Enforcement und DoS-Grenzen
- Determinismus bei Zeit, Zufall, Host-Calls und Fehlern
- Isolation von Contract State und Host-Ressourcen

## Threat Model
Malformed bytecode, verifier bypass, stack exhaustion, memory corruption, integer overflow, gas evasion, nondeterministic host behavior, state aliasing and malicious host adapters.

## Invarianten
Verifier läuft vor Ausführung; jeder Opcode hat präzise Stack-/Memory-/Gas-Semantik; Out-of-Gas/Trap ist deterministisch; Host-Calls sind allowlisted; Contract State wird isoliert und nur nach erfolgreicher Transaktion committed.

Status: SECURITY_BASELINE / VERIFIER_AND_FUZZ_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.