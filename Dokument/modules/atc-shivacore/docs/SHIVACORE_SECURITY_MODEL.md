# ShivaCore – Security- und Capability-Modell

> Status: SECURITY_BOUNDARIES_BASELINED / IMPLEMENTATION_EVIDENCE_OPEN  
> Normative Referenzen: AD-012/AD-013, SC-ARCH-001 bis SC-ARCH-010 (aktuelle SSOT-Version vor Freigabe prüfen)

## 1. Sicherheitsziel

ShivaCore soll eine möglichst kleine privilegierte TCB bereitstellen. Sicherheitsentscheidungen müssen auf expliziter Autorisierung, isolierten Schutzdomänen und fail-closed Verhalten beruhen. Diese Spezifikation trennt Zielanforderungen von nachgewiesenen Implementierungsdetails.

## 2. Trust Boundaries

| Domäne | Vertrauensannahme | Sicherheitsanforderung |
|---|---|---|
| Kernel / ShivaCore | privilegiert und TCB | klein halten; Eingaben validieren; Autorisierung vor Ressourcenoperationen |
| User-Space-Prozess | nicht privilegiert | keine implizite Kernel-/Fremdprozess-Autorität |
| GlobusOS-Service | separater Dienst | nur explizit delegierte Rechte; Fehler eines Dienstes sollen Kernelisolation nicht umgehen |
| Hardware / DMA-Gerät | potenziell fehlerhaft oder kompromittierbar | DMA nur über kontrollierte Autorisierung und Plattformschutz |
| Build-/Release-Pipeline | Teil der Software-Supply-Chain | reproduzierbare, SHA-gebundene Artefakte und überprüfte Abhängigkeiten |

## 3. Capability-Grundsätze

- Jede privilegierte Objekt-/Ressourcenoperation benötigt eine definierte Autorisierungsentscheidung.
- Capability-Identität, Rechte, Objektbezug und Lebenszyklus müssen eindeutig sein.
- Rechte dürfen nur über spezifizierte und überprüfte Derivations-/Transferregeln delegiert werden.
- Revocation muss die Wirksamkeit widerrufener Handles/Capabilities zuverlässig beenden.
- Fehlerhafte, fehlende oder inkonsistente Autorisierungsinformationen führen zu Ablehnung (fail closed).
- Kernelinterne Root Authority und User-Space-Capability-Bereiche müssen getrennt dokumentiert werden.

**Offener Nachweis:** vollständige CSpace-/CNode-Struktur, Derivation, Transfer, Revocation und End-to-End-Tests dürfen nicht aus einzelnen Capability-Typen oder Handle-Checks als vollständig abgeleitet werden.

## 4. Prozess- und Speicherisolation

- AddressSpace besitzt genau eine Implementierungs-SSOT.
- Prozess-Lifecycle und Speicher-Mapping sind getrennte Verantwortlichkeiten mit expliziter Schnittstelle.
- User-Zeiger und syscallübergebene Puffer müssen vor Dereferenzierung validiert werden.
- W^X, Segmentüberlappung, Alignment und ELF-Vertrag müssen auf dem aktiven Boot-Pfad durchgesetzt und getestet werden.
- Kernel-/User-Speichergrenzen und Übergänge sind auf jedem relevanten Architekturpfad zu prüfen.

## 5. Syscall- und ABI-Sicherheit

- ABI-Datentypen und Verträge stammen ausschließlich aus `system/shivacore-api`.
- Architekturspezifischer Entry-Code und generischer Dispatcher bleiben getrennt.
- Jeder Syscall muss Caller, Capability, Objekt, Rechte, Pointer, Größen und Zustandsübergänge validieren.
- Fehlercodes und ABI-Versionierung müssen stabil und dokumentiert sein.
- Es darf keine zweite ABI-Implementierung im Kernel entstehen.

## 6. IPC-Sicherheit

IPC-Spezifikation muss Sender-/Empfängeridentität, Endpoint-Rechte, Message-Größen, Transferregeln, Blocking/Wakeup, Timeout/Abbruch und Fehlerpfade definieren. Endpoint-, Notification-, Call-/Reply- und Capability-Transfer-Funktionen gelten erst nach Implementierungs- und Testnachweis als vorhanden.

## 7. Interrupt- und DMA-Sicherheit

- IRQ-Ownership und Routing müssen explizit sein; User-Space-Services erhalten nur autorisierte Interrupt-Zugriffe.
- Kernel kann PCI/PCIe-Discovery, IRQ-Routing und DMA-Autorisierungsprimitive bereitstellen.
- Konkrete Geräteprotokolle und Treiberlogik bleiben im Service-Space.
- DMA-Buffer, Device-Domain und IOMMU-Konfiguration müssen zusammen betrachtet werden. Das Vorhandensein einer DMA-API beweist keine IOMMU-Durchsetzung.

## 8. Build-, Release- und Evidence-Sicherheit

Jeder Sicherheitsclaim ist an exakten Source-HEAD, Toolchain, Build-Features, Target, Actions-Run/Job/Step, Log und Artefakt-Hash zu binden. CI grün ist nicht gleich VERIFIED. Security-Audit-Fehler und zugelassene Residuals sind getrennt zu dokumentieren; Advisories dürfen nicht ohne fachliche Freigabe unterdrückt werden.

## 9. Security Residuals – derzeit explizit offen

- vollständige CSpace-/Derivation-/Transfer-Semantik;
- vollständige IPC-Endpoint-/Notification-/Call-/Reply-Semantik;
- vollständige IOMMU-/DMA-Enforcement-Evidenz;
- Secure-Boot-Signaturkette und Hardware-Key-Custody;
- End-to-End-Isolations- und Syscall-Tests auf exaktem Release-SHA.

Diese Liste ist ein Audit-Backlog, keine abschließende Aussage über alle Sicherheitslücken.
