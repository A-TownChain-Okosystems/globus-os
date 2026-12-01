# A-TownChain Blockchain – Architecture Decisions

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `A-TownChain-Blockchain`  
> Keine Implementierungs- oder Protokollfreigabe.

## Entscheidungsregister
| ID | Leitplanke | Status |
|---|---|---|
| ATC-L1-001 | Chain-ID, Supply, Blockzeit, Halving und Signaturschema sind normative Protokollparameter; Änderungen benötigen Standards-Abgleich. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-L1-002 | PoS-Konsens und AI-Compute-Mining sind getrennte Systeme/Anreizpfade. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-L1-003 | ATC-VM bleibt separate kanonische Ausführungsdomäne. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-L1-004 | Kein Admin-Konsens-Override; Finalitäts- und Validatorregeln müssen protokollgebunden sein. | INHERITED_PENDING_SSOT_REVIEW |
| ATC-L1-005 | Jede Protokolländerung benötigt Golden Vectors und RPC-/E2E-Roundtrip-Evidenz. | INHERITED_PENDING_SSOT_REVIEW |

## ADR-Freigabe
ACCEPTED nur mit normativer Standards-ID, exakter Version/Klausel, Freigabeautorität, Datum, Alternativen und Folgenanalyse. Chain-Parameter dürfen nicht allein durch README-/Code-Konstanten normativ werden.

Offene P0-Protokollkonflikte und Golden-Vector-Abweichungen bleiben BLOCKED, bis die SSOT-Entscheidung und Roundtrip-Evidenz vorliegen.

---
Governance: Änderungen mit Owner, Datum, Standardsreferenz und exakter Evidence-Revision dokumentieren.