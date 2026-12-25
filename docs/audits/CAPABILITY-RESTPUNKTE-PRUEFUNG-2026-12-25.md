# Capability-Restpunkte – GitHub-Prüfung und Korrekturstand

**Repository:** `A-TownChain-Okosystems/globus-os`  
**Branch:** `feat/gos-proc-001-process-spawn`  
**Audit-Basis vor Korrekturen:** `6eb055b281a5f722e2bdd987a8100a9b530ed1ad`  
**Ausgangslage an der Auditbasis:** 36 Commits vor `main`.  
**Aktueller CAP-S4-01-Code-HEAD:** `b665ce8481e54fe8f02657d27c16e509af04c789`.  
**Vergleich am CAP-S4-01-Code-HEAD:** 64 Commits ahead, 0 behind.  
**Aktueller Branch-HEAD nach Dokumentationsupdates:** `887fd061c6645a2c5f6e29e1ba104fc2fa2c399f` (68 ahead, 0 behind).  
`main` bleibt auf `249cf66ed273eae84991ebc7238068f2c0f04f87` unverändert.  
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

**Implementierungsstand auf dem Feature-Branch:**
- Neues Modul `service_space/src/revocation_store.rs` mit versioniertem Append-only-Journal und `RevocationStore`-Vertrag.
- Wiederverwendungsprüfung: Das bestehende `system/vfs::Journal` hält seine Records nur in einer `Vec` und ist nicht selbst persistent; `PersistentFs` schreibt Blockdaten, besitzt aber keinen Flush-/Durability-Pfad. Daher existiert derzeit kein wiederverwendbarer dauerhafter Revocation-Store. Das neue Journal ist ein eng begrenzter Capability-Store, keine zweite allgemeine VFS-Implementierung.
- Der Blockbereich muss explizit mit `BlockRevocationStore::format()` initialisiert werden. `open()` akzeptiert keinen unformatierten/blanken Bereich und `format()` verweigert eine erneute Initialisierung eines bereits markierten Bereichs.
- `BlockRevocationStore` bindet das Journal an einen exklusiv reservierten Blockbereich. Es prüft Sequenznummern, Record-Version, Feldlängen, Padding und Prüfsumme beim Recovery.
- Mutationen werden erst nach `BlockDevice::flush()` und Read-back-Verifikation bestätigt. Schreib-, Flush-, Read-back- oder Recovery-Fehler blockieren die Operation fail-closed.
- `BlockDevice` besitzt jetzt einen Flush-Vertrag. Backends ohne Flush-Unterstützung liefern standardmäßig `NotReady`; damit kann ein nicht bestätigter Schreibvorgang nicht als dauerhaft ausgegeben werden.
- Ticket-Identitäten werden über Aussteller-DID + Nonce gebunden. Die Legacy-Nonce-only-Revocation bleibt aus Kompatibilitätsgründen erhalten und wirkt global restriktiver.
- Parent-Child-Beziehungen werden persistent registriert. Die Prüfung läuft über die vollständige Vorfahrenkette; fehlende Parent-Metadaten und Zyklen führen zum Fehler.
- `LocalCap` trägt die vollständige Abstammung. Die neue Resolver-Operation `consume_operation()` prüft die Revocation-Kette vor jeder Operation. Der frühere direkte lokale Verbrauchspfad ist nicht mehr öffentlich.
- `RemoteCapabilityResolver::with_store()` injiziert den Store; `new()` bleibt ausdrücklich ein flüchtiger Test-/Ephemeral-Pfad.

**Regressionstests:**
- Parent-Revocation blockiert bereits abgeleitete Child-/Grandchild-Capabilities.
- Block-Journal wird nach Resolver-Neustart wieder geöffnet und rekonstruiert.
- Ein beschädigter bzw. unvollständiger Record führt beim Recovery zum fail-closed Fehler.
- Ein blanker Store kann nicht versehentlich als gültiger leerer Revocation-Bestand geöffnet oder erneut formatiert werden.
- Ein Backend ohne Flush-Unterstützung bestätigt keine Revocation; nach dem fehlgeschlagenen Commit wird der Store gesperrt.
- Integrationstest: Child-Capability wird eingelöst, Resolver wird neu gestartet, Parent wird widerrufen, Store wird erneut geöffnet und die bereits abgeleitete Child-Capability wird bei der nächsten Operation abgelehnt.

**Technische Grenzen / offene Produktions-Gates:**
1. Das aktuelle NVMe-`BlockDevice` liefert noch keine echte Hardware-I/O-Implementierung und implementiert keinen Flush. Der Default bleibt daher `NotReady`. Der Block-Store ist implementiert, aber auf der gegenwärtigen NVMe-Hardwarestrecke noch nicht produktiv anschließbar.
2. Der Test mit `MemoryBlockDevice` simuliert das Schließen/erneute Öffnen desselben Geräteobjekts. Er ist kein physischer Power-Cut-Test.
3. Der Journal-Checksum erkennt zufällige Beschädigung, ist aber keine kryptografische Authentisierung. Schutz gegen absichtliche Datenträgermanipulation und Rollback benötigt eine gesonderte Integritäts-/Monotonic-Counter-Vertrauensgrenze.
4. Der Blockbereich muss exklusiv reserviert und der Store-Schreiber serialisiert werden. Multi-Writer-/Multi-Node-Konsistenz ist nicht implementiert.
5. Das Journal hat eine feste Kapazität und noch keine sichere Rotation/Kompaktierung. Bei vollem Store schlägt eine neue Revocation fail-closed fehl.
6. Alle produktiven Ressourcennutzer müssen jede geschützte Operation über `RemoteCapabilityResolver::consume_operation()` führen. Eine Integration in externe Capability-Verbraucher ist im Repository bislang nicht nachgewiesen. Die übrigen `LocalCap`-Datenfelder sind weiterhin öffentlich; vor einer Übergabe über eine Trust Boundary muss die Handle-/Feldkapselung separat abgesichert werden.
7. Replay-Nonce-Verbrauch bleibt aktuell Resolver-RAM-Zustand. Die dauerhafte Replay-Atomarität über Resolver-Neustarts ist ein separates Restthema und darf nicht als gelöst gelten.
8. Ein fehlgeschlagener Flush bestätigt niemals eine Revocation. Der Store wird in diesem Zustand vergiftet/gesperrt; nach Neustart muss das Journal vollständig erfolgreich rekonstruiert werden.

**Änderungsnachweise:**
- `cb32e836f7cd2d0b811b6b3893bfe4011316f0b9` – Revocation-Journal und Block-Store.
- `bba54a847a917129bcb2507fae415af261bc0fb1` – Flush-Vertrag am BlockDevice.
- `cdff2c24b88de9aa5bc47d75e43bb25d354a3bc1` – Modulregistrierung.
- `e8730aa21b5d6f9b8d2a16ffc0af9598563ea79c` – Resolver-Integration und Parent-Chain-Prüfung.
- `805ec14d87a7afe9282b6bc6816701c723bc5ee3` – Record-Encoding-Korrekturen.
- `b8f4771e4b829b9d203d409f1ac2459a7d0e2a2e` – Crash-/Restart-Regressionstest.
- `4af7772db306bb8dc601243f0b3dd0b5fbe2c0cd` – explizite Journal-Initialisierung mit Superblock.
- `84e630ee655005758292a20d340cc8023010e8cf` – Integrationstest auf explizite Formatierung umgestellt.
- `bd5e879e2cfe4cde65451376e9c5f63fac7273b9` – Rustfmt-Korrektur.
- `aa7ff2c11e4b26694cad2a1b13d2881dc5ae0fc6` – Test für Blank-Store-/Reformat-Sperre.
- `b665ce8481e54fe8f02657d27c16e509af04c789` – Regressionstest für fehlenden Flush und fail-closed Store-Sperre.

**Status:** IMPLEMENTIERT – CI-Abnahme ausstehend; produktive NVMe-Flush-Integration, Anti-Rollback-Schutz und Multi-Writer-Garantie bleiben BLOCKED. Keine Aussage `CI_VERIFIED` oder `VERIFIED`, solange die vollständige CI und die Produktions-Gates nicht nachgewiesen sind.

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

- Die CAP-S4-01-Journal- und Resolver-Änderungen sind auf dem bestehenden Feature-Branch committed; letzter Implementierungs-HEAD: `b665ce8481e54fe8f02657d27c16e509af04c789`.
- Für den vorangegangenen Code-HEAD `bd5e879e2cfe4cde65451376e9c5f63fac7273b9` ist SDK Build and Test erfolgreich; Repository Governance ist erfolgreich. GlobusOS System CI läuft noch. Der aktuelle Code-HEAD `b665ce8481e54fe8f02657d27c16e509af04c789` hat eigene System-CI-, SDK- und Governance-Läufe; diese sind noch abzuwarten.
- CI-Grün wäre nur `CI_VERIFIED`, nicht automatisch `VERIFIED`.
- CAP-ABI-01 bleibt bis zum externen Consumer-/Release-Nachweis offen.
- CAP-S4-01 ist im Code umgesetzt, bleibt aber bis zu System-CI, echter Flush-Unterstützung, Anti-Rollback-Schutz und Multi-Writer-Entscheidung nicht produktionsabgenommen.
- CAP-S4-02 bleibt bis zur Entscheidung einer versionierten SIGN-Policy deny-by-default.
- CAP-SEC-01 benötigt erfolgreiche vollständige System-CI-Abnahme.
- CAP-DOC-01 ist durch dieses Addendum dokumentiert; die historische ADR bleibt als Entscheidungsnachweis unverändert.

**Sicherheitsgrenze:** Keine Änderung an `main`, kein Merge, keine PR-Erstellung und keine Freigabe des Process-Spawn-Schritts durch dieses Audit.
