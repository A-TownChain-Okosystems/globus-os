# ATC-VM – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATC-VM`  
> Keine VM-/Protocol-Releasefreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| ATC-VM-001 | Es gibt eine kanonische ATC-VM-Implementierung und ein normatives Bytecodeformat. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-VM-002 | ATCLang kompiliert auf das VM-Format; die VM definiert Ausführungssemantik. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-VM-003 | Die Blockchain kontrolliert Commit/State-Transition; die VM liefert deterministische Ausführungsergebnisse. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-VM-004 | Aurora ist keine VM-Ausführungsebene. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-VM-005 | Bytecode-/Gas-Änderungen benötigen Versionierung, Golden Vectors und deterministische Cross-Node-Tests. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Regeln
Opcode-/Container-/Gas-/Host-API-Änderungen benötigen Spezifikationsversion, Kompatibilitäts- und Migrationsregel, deterministische Golden Vectors, Compiler- und Chain-Impact sowie Security Review. Unbestätigte Entscheidungen bleiben pending.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und SHA-gebundener Evidence dokumentieren.