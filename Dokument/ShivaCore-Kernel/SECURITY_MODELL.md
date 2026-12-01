# ShivaCore Kernel – Security-Modell

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ShivaCore-Kernel`  
> Keine Implementierungs- oder Releasefreigabe.

## Sicherheitsziele
Kleine TCB, Isolation, explizite Autorisierung, sichere Zustandsübergänge und fail-closed Verhalten.

## Kontrollen und Trust Boundaries
- Ring-/Privilege-Trennung und Schutzdomänen
- Capability-Authority, Derivation, Transfer und Revocation
- Pointer-/Puffervalidierung am Syscall-Gateway
- W^X, Mapping-Ownership und Page-Fault-Verhalten
- IPC-Endpunktrechte und Nachrichtenvalidierung
- IRQ-/DMA-Authority; IOMMU-Wirkung gesondert nachweisen

## Threat-Model-Pflichtumfang
Assets, Invarianten, Angreiferfähigkeiten, Entry Points, Trust Boundaries, Capability-Lifecycle, Delegation/Widerruf, Fehlerpfade, Supply Chain und Abuse Cases.

## Offene Nachweise
Vollständige CSpace-/Derivation-/Transfer-Semantik; IPC Endpoint/Notification/Call/Reply; DMA/IOMMU-Enforcement; Secure-Boot-Signaturkette; E2E-Isolations- und Syscall-Tests. Vorhandene APIs oder Typen allein beweisen keine Enforcement-Vollständigkeit.

Status: SECURITY_BASELINE / IMPLEMENTATION_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Datum, Grund, betroffenen Standards und Evidence nachführen.