# Capability-Restpunkte – GitHub-Prüfung und Korrekturstand

**Repository:** `A-TownChain-Okosystems/globus-os`  
**Branch:** `feat/gos-proc-001-process-spawn`  
**Audit-Basis vor Korrekturen:** `6eb055b281a5f722e2bdd987a8100a9b530ed1ad`  
**Ausgangslage:** 36 Commits vor `main`; `main` blieb unverändert.  
**Status:** Teilweise korrigiert; CI und die Architektur-Restentscheidungen sind offen. Dieses Dokument ist ein Audit-Addendum, keine Änderung der historischen Owner-Entscheidungen.

## 1. Umgesetzte Korrekturen

| Bereich | Korrektur | Commit |
| --- | --- | --- |
| S-4 / direkte Einlösung | `resolve()` weist Kind-Tickets mit `parent_ticket_nonce` ohne vorgelegte Elternkette mit `ChainBroken` zurück. Die geprüfte Kettenauflösung nutzt einen privaten internen Einlösepfad. | `a9bd72ec8f44a609c659a543eb8612192f4b5cbb` |
| SIGN | `try_issue_ticket()` verweigert `SIGN` ohne explizite Policy bereits bei der Ausstellung. | `b4115b150848a4c0b75337fdff88c4aacbd23e3c` |
| Admin-Bypass | `authorize()` erlaubt keine Rechteausweitung mehr durch `Right::Admin`. Der Enum-Wert bleibt vorerst als wirkungslose Legacy-Kennung erhalten. | `dbc944efb875ba7bfd696e9bbf35a4f851c122c5` |
| Registry-Bypass | `CapabilityRegistry::authorize()` wendet dieselbe Deny-by-default-Regel an. | `875454d155afac14956da07824ea009e495f26a9` |
| Testfixture | Unbenutzte Fixture-Variable aus dem neuen S-4-Test entfernt; Assertion auf `matches!` korrigiert. | `3a217ba436b316dca61ffe4fffa975c794d53b02`, `f8051633320c2200cad22a2ef441e8442db15a2c` |

Die Korrekturen verändern weder Syscall-IDs noch das 56-Byte-Minimum des `SyscallBlock`. Es wurde kein Merge und keine PR-Erstellung vorgenommen.

## 2. CAP-ABI-01 – Rechtebreite und Kompatibilität

**Ist-Stand im Feature-Branch:**
- Kernel-`Rights` und öffentliches `CapabilityRights` verwenden `u16`.
- Die 13 kanonischen Rechtebits, `LEGACY_ALL`, `CURRENT_ALL` und Unknown-Bit-Ablehnung sind im ABI-Crate abgebildet.
- Ein Test prüft `size_of::<CapabilityRights>() == 2`, die verlustfreie Abbildung aller 13 Rechte sowie die Ablehnung unbekannter Bits.
- `SYSCALL_BLOCK_MIN_SIZE` bleibt 56 Byte; `ABI_MAJOR` bleibt 2. Das Rechte-Wrapper-Struct ist nicht Teil des dokumentierten Syscall-Argumentblocks.

**Bewertung:** Die Syscall-Wire-Struktur ist nach aktuellem Codevergleich unverändert. Die Änderung von `CapabilityRights(pub u8)` auf `CapabilityRights(pub u16)` ist dennoch eine Änderung der öffentlichen Rust-Typrepräsentation und kann separat kompilierte Verbraucher betreffen.

**Offen / Gate:** Das Repository enthält keine vollständige Liste externer Downstream-Verbraucher oder ihrer Build-/Link-Verträge. Eine externe Binärkompatibilität kann daher nicht behauptet werden. Vor einem Release sind alle externen Verbraucher neu zu bauen und gegen die 2-Byte-Repräsentation zu testen. Ein Wechsel von `ABI_MAJOR` ist nur dann erforderlich, wenn diese Rechte-Repräsentation tatsächlich Bestandteil eines externen Wire-/Syscall-Layouts ist; dafür liegt derzeit kein Beleg vor. Die Trennung zwischen Syscall-Wire-ABI und öffentlicher Rust-Crate-API muss als explizite Release-Regel bestätigt werden.

**Status:** PARTIAL – interne Breite und Konvertierung getestet; externe Verbraucher-/Release-Kompatibilität nicht nachgewiesen.

## 3. CAP-S4-01 – Dauerhafter Widerruf und Elternabhängigkeit

**Ist-Stand:**
- `RemoteCapabilityResolver` hält `revoked_nonces` als `BTreeSet<String>` im Arbeitsspeicher.
- Ein Neustart oder ein zweiter Resolver erhält diese Liste nicht automatisch.
- `resolve_chain()` prüft Widerrufe der vorgelegten Kettenglieder.
- `LocalCap` speichert keine Eltern-Nonce oder Widerrufs-Abstammung. Ein bereits eingelöstes Kind wird daher nicht nachträglich ungültig, wenn später ein Eltern-Ticket widerrufen wird.
- Der direkte Einlöse-Bypass für Kind-Tickets wurde mit dem oben dokumentierten Patch geschlossen: Ein Kind-Ticket muss über `resolve_chain()` eingelöst werden.

**Erforderlicher Architekturvertrag vor einer persistenten Implementierung:**
1. Dauerhafter Revocation-Store mit atomarem, bestätigtem Schreiben und fail-closed Verhalten bei Speicherfehlern.
2. Eindeutiger Revocation-Schlüssel, mindestens gebunden an Aussteller-DID und Ticket-Nonce.
3. Persistente Erfassung der Elternbeziehungen sowie Prüfung bei jeder autorisierten Nutzung einer abgeleiteten Capability – nicht nur beim erstmaligen Einlösen.
4. Atomare Behandlung von Ketten-Nonce-Verbrauch und Widerruf, einschließlich Crash-/Restart-Verhalten.
5. Tests mit neuem Resolver, Prozessneustart, Parent-Revocation nach Kind-Einlösung, Storage-Fehler und konkurrierender Replay-Einlösung.

**Nicht umgesetzt:** Es wurde kein Speicherbackend oder Transaktionsmodell erfunden. Der Service-Space-Code stellt im geprüften Pfad keinen verbindlich gewählten dauerhaften Store bereit. Eine reine In-Memory-Abstraktion würde die geforderte Dauerhaftigkeit nur vortäuschen.

**Status:** BLOCKED – direkter Kind-Ticket-Bypass geschlossen; persistente und nachträgliche Revocation-Propagation offen.

## 4. CAP-S4-02 – Explizite SIGN-Policy

**Ist-Stand:** `SIGN` wird bei Ticket-Ausstellung, direkter Einlösung und Ketteneinlösung ohne Policy abgelehnt. Damit gibt es keinen impliziten Signaturgrant. Ein positiver Policy-gesteuerter SIGN-Pfad existiert nicht.

**Erforderlicher Vertrag:** Eine eigenständige versionierte Policy muss mindestens Subject, Issuer, Ressourcentyp/-ID, Signaturoperation, Gültigkeitszeitraum und Policy-Version binden. Die Policy-Identität bzw. ihr Digest muss Teil der signierten Ticketsemantik sein. `SIGN` darf weder `MANAGE` noch `ADMIN` implizieren.

**Abnahmetests:** Ohne Policy ablehnen; Policy für falschen Subject ablehnen; falsche Ressource/Operation ablehnen; abgelaufene oder widerrufene Policy ablehnen; gültige, eng begrenzte Policy erlauben; Policy-Version-/Digest-Manipulation ablehnen.

**Nicht umgesetzt:** Kein positiver Policy-Pfad, solange dessen Autorität, Lebenszyklus und Widerrufsmodell nicht entschieden sind.

**Status:** PARTIAL – sicherer Deny-by-default-Pfad; positive Policy-Semantik offen.

## 5. CAP-SEC-01 – Legacy-Admin-Bypass

Die beiden identifizierten Autorisierungspfade in `system/security` wurden korrigiert:
- `authorize()` gewährt durch `Right::Admin` keine fremden Rechte mehr.
- `CapabilityRegistry::authorize()` gewährt durch `Right::Admin` keine fremden Rechte mehr.
- Regressionstests decken Read, Write und Sign ab.

Der Enum-Wert `Right::Admin` bleibt vorläufig erhalten, damit die Migration nicht durch einen unkontrollierten Source-Break erfolgt. Er hat keine Wildcard-Wirkung und autorisiert auch keine andere Operation. Die vollständige Entfernung des Legacy-Werts ist ein separater API-Migrationsschritt.

**Status:** CODE-FIX APPLIED – CI-Abnahme ausstehend; Legacy-Enum-Entfernung separat.

## 6. CAP-DOC-01 – Synchronisierung der Entscheidungsdokumentation

Die historische Datei `docs/decisions/AD-CAPABILITY-RIGHTS-SSOT-001.md` enthält in Abschnitt 5.3/5.4 einen älteren Implementierungsstand: Sie beschreibt I-1 als einzige belegte Invariante und die übrigen S-4-Fälle als nicht implementiert. Der Feature-Branch-Code enthält inzwischen Prüfungen für Rechteattenuation, Ressourcenbindung, Deadline, Operationsbudget, Energiebudget, erforderliches Parent-`DELEGATE` sowie das Verbot von `DELEGATE`/`MANAGE`/`AUDIT`/`SIGN` im Kind-Ticket.

Die historische Entscheidungsdatei wurde nicht rückwirkend umgeschrieben. Dieses Addendum hält den späteren Implementierungsstand und die verbleibenden Grenzen getrennt fest. Insbesondere ist Ressourcenbindung derzeit Gleichheit von Typ und ID; ein allgemeines Modell für enger gefasste Teilressourcen ist nicht implementiert. I-5 ist weiterhin nicht vollständig erfüllt, solange dauerhafte und nachträgliche Revocation-Propagation fehlt.

**Status:** ADDENDUM ANGELEGT – historische Entscheidung bleibt unverändert; Registereintrag ergänzt.

## 7. Verifikationsstatus und nächste Gates

- Die drei Korrekturpfade wurden auf dem bestehenden Feature-Branch committed.
- GitHub Actions wurden nach dem vorherigen Korrekturstand gestartet; der finale Commit `f8051633320c2200cad22a2ef441e8442db15a2c` benötigt eine eigene vollständige CI-Abnahme.
- CI-Grün wäre nur `CI_VERIFIED`, nicht automatisch `VERIFIED`.
- CAP-ABI-01 bleibt bis zum externen Consumer-/Release-Nachweis offen.
- CAP-S4-01 bleibt bis zur Entscheidung und Implementierung des dauerhaften Revocation-Vertrags offen.
- CAP-S4-02 bleibt bis zur Entscheidung einer versionierten SIGN-Policy deny-by-default.
- CAP-SEC-01 benötigt erfolgreiche CI-Abnahme.
- CAP-DOC-01 ist durch dieses Addendum dokumentiert; die historische ADR bleibt als Entscheidungsnachweis unverändert.

**Sicherheitsgrenze:** Keine Änderung an `main`, kein Merge, keine PR-Erstellung und keine Freigabe des Process-Spawn-Schritts durch dieses Audit.
