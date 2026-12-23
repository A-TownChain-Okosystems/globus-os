# AD-CAPABILITY-RIGHTS-SSOT-001 — Kanonisches Capability-Rechtevokabular

**Status:** E-1 **ARCHITECTURE_DECIDED** durch den Owner am 15.11.2026. **Nicht** IMPLEMENTED, **nicht** VERIFIED.
**Grundlage:** Fassung 2 (`E-1-RECHTS-SSOT-ENTWURF-V2`) mit den vier bestätigten Festlegungen und der S-4-Entscheidung.
**Verworfene Fassung:** E-1 Fassung 1 ist **ausdrücklich verworfen** und keine normative Quelle. Ihre Bit-Tabelle belegte Bit 3 und 4 mit `MAP` und `SIGN` und hätte damit `DELEGATE` und `INSPECT` in bereits signierten Tickets umgedeutet. Das ist ein Sicherheitsfehler, kein Formatierungsfehler. Maßgeblich ist allein Fassung 2 in der hier entschiedenen Form.

**Geltungsbereich: ausschließlich E-1.** E-2 bis E-7 sind **nicht** mitentschieden und werden einzeln gegen D-1 bis D-11 geprüft.
**Repository:** `cb605552` unverändert. Keine Codeänderung, keine Änderung der bestehenden Sicherheitsmodule. Dieses Dokument liegt nicht im Repo; eine Aufnahme ist ein eigener Schritt mit Register und Prüfern.
**Kein `CI_VERIFIED`.** Ein grüner lokaler Build wäre kein Beleg.

---

## 1. Entscheidungen

| Nr | Entscheidung | Quelle |
| --- | --- | --- |
| D-1 | `u16` ist die kanonische Rechtebreite. | Owner |
| D-2 | `capability.rs` ist die Ausgangsquelle der Bitbelegung, nicht `system/security::Right`. | Owner |
| D-3 | Bits 0 bis 8 behalten ihre bestehende Bedeutung. Keine Bitposition wird umgedeutet. | Owner |
| D-4 | Neue Rechte: `MANAGE` = 9, `SPAWN` = 10, `AUDIT` = 11, `SIGN` = 12. | Owner |
| D-5 | `MAP` erhält kein Bit und wird als Policy über `WRITE \| INSPECT` abgebildet. | Owner |
| D-6 | `LEGACY_ALL` und `CURRENT_ALL` sind zwei statische, versionsgebundene Konstanten. Zwischenstände bleiben Rechenweg, keine Konstanten. | Owner |
| D-7 | `ALL` wird niemals in ein Ticket oder eine persistierte Capability geschrieben. Persistiert werden explizite Bits. | Owner |
| D-8 | Das Remote-Ticketformat bleibt bytegleich **für den eingefrorenen Formatstand ab SC-006**: 2 Byte little endian, keine Versionsspalte, keine Änderung der signierten Nutzlast, kein Re-Encoding. Eine historische Bytekompatibilität mit Ticketformaten vor SC-006 wird nicht behauptet; für diese Altformate liegt keine abgeschlossene Gegenprüfung vor. | Owner, 15.11.2026 |
| D-9 | Unbekannte Bits werden an jeder Vertrauensgrenze zurückgewiesen (`UnknownBits`), nie abgeschnitten, nie ersetzt. | Owner |
| D-10 | Typisiertes Struct bleibt die langfristige interne Zielrepräsentation, nicht der erste Schritt. | Owner |
| D-11 | Delegation folgt der Delegierbarkeitsliste und den sieben Invarianten aus Abschnitt 5. `DELEGATE` wird nicht automatisch weitergegeben. | Owner, 15.11.2026 |
| D-12 | `system/security::Right` bleibt bis zur P1-Klassifizierung bestehen und wirkt bis dahin **nicht** als zweite Wahrheit für neue Prüfungen. | Owner |

## 2. Endgültige Bitbelegung

| Bit | Wert | Recht | Herkunft |
| --- | --- | --- | --- |
| 0 | 1 | `READ` | bestehend |
| 1 | 2 | `WRITE` | bestehend |
| 2 | 4 | `EXEC` | bestehend |
| 3 | 8 | `DELEGATE` | bestehend, unverändert |
| 4 | 16 | `INSPECT` | bestehend, unverändert |
| 5 | 32 | `SUBSCRIBE` | bestehend, unverändert |
| 6 | 64 | `ACK` | bestehend, unverändert |
| 7 | 128 | `SET_DEADLINE` | bestehend, unverändert |
| 8 | 256 | `ACCESS` | bestehend, unverändert |
| 9 | 512 | `MANAGE` | neu |
| 10 | 1024 | `SPAWN` | neu |
| 11 | 2048 | `AUDIT` | neu |
| 12 | 4096 | `SIGN` | neu |

`Map`, `Sign` und `Admin` aus `system/security::Right` sind **kein** Bit dieses Vokabulars. `Map` wird als `WRITE | INSPECT` abgebildet, `Sign` auf `SIGN`, `Admin` entfällt ersatzlos.

## 3. `ALL`-Konstanten

| Konstante | Bits | Wert | Hex | Ticketbytes (2 Byte LE) |
| --- | --- | --- | --- | --- |
| `LEGACY_ALL` | 0 bis 8 | 511 | `0x01FF` | `[255, 1]` |
| Zwischenstand | 0 bis 10 | 2047 | `0x07FF` | nicht verwenden |
| Zwischenstand | 0 bis 11 | 4095 | `0x0FFF` | nicht verwenden |
| `CURRENT_ALL` | 0 bis 12 | 8191 | `0x1FFF` | `[255, 31]` |
| unbekannte Maske | 13 bis 15 | 57344 | `0xE000` | Ablehnung prüft dagegen |
| `u16::MAX` | 0 bis 15 | 65535 | `0xFFFF` | ungültig, `Err(UnknownBits)` |

Nur die zwei benannten Konstanten dürfen im Code stehen. Wird später ein Bit 13 vergeben, entsteht eine neue Konstante; `CURRENT_ALL` dieser Version bleibt `0x1FFF`.

## 4. Sicherheitsbedingungen S-1 bis S-3, S-5

| Nr | Bedingung | Durchsetzungspunkt |
| --- | --- | --- |
| S-1 | `SIGN` verleiht keine implizite `MANAGE`- oder `ADMIN`-Berechtigung. | Prüfung führt `SIGN` als eigenständiges Recht, kein Oder-Zweig auf `MANAGE` |
| S-2 | `AUDIT` enthält kein Schreib- und kein Delegationsrecht. | `AUDIT` impliziert weder `WRITE` noch `DELEGATE`; Lesepfad getrennt vom Änderungspfad |
| S-3 | `MAP` durchläuft eine explizite Policy-Prüfung über Objektart, Operation und Kontext. | Zuordnung `Map` → `WRITE \| INSPECT` ist die Bitseite, nicht die Autorisierung |
| S-5 | Unbekannte Bits werden an jeder Vertrauensgrenze zurückgewiesen. | Ticketdekodierung, ABI-Konvertierung, Capability-Tabelle, Migration, Import |

## 5. S-4 Delegierbarkeit (entschieden)

### 5.1 Delegierbarkeitsliste

| Recht | Delegierbar |
| --- | --- |
| `READ` | ja, wenn vorhanden |
| `WRITE` | ja, wenn vorhanden |
| `EXEC` | ja, wenn vorhanden |
| `DELEGATE` | **nein, nicht automatisch** |
| `INSPECT` | ja, wenn vorhanden |
| `SUBSCRIBE` | ja, wenn vorhanden |
| `ACK` | ja, wenn vorhanden |
| `SET_DEADLINE` | ja, wenn vorhanden |
| `ACCESS` | ja, wenn vorhanden |
| `MANAGE` | **nein** |
| `SPAWN` | ja, wenn vorhanden |
| `AUDIT` | **nein** |
| `SIGN` | nur mit ausdrücklicher Policy |

„Ja, wenn vorhanden“ bedeutet: das Recht muss im Elternsatz liegen. Die Liste erlaubt nichts, was der Delegierende nicht selbst hält.

### 5.2 Sieben Invarianten

Grundbedingung: `R_child ⊆ R_parent ∩ R_delegable`

| Nr | Invariante | Prüfaussage |
| --- | --- | --- |
| I-1 | Keine Rechteausweitung | `child.rights & !parent.rights == 0`, sonst Ablehnung |
| I-2 | Delegierbarkeit | `child.rights ⊆ R_delegable`, also ohne `MANAGE`, `AUDIT` und ohne automatisches `DELEGATE` |
| I-3 | Objektbindung | gleiches oder engeres Objekt, nie ein anderes (`resource_id` des Kindes muss im Elternobjekt liegen) |
| I-4 | Zeitraum | `child.deadline ≤ parent.deadline`, nie länger |
| I-5 | Widerruf schlägt durch | Widerruf des Elternobjekts invalidiert alle abhängigen Tickets, nicht nur die eigene Capability |
| I-6 | `MANAGE` und `AUDIT` nicht delegierbar | auch dann nicht, wenn der Delegierende sie hält |
| I-7 | `SIGN` und `DELEGATE` nur ausdrücklich | `SIGN` mit Policy-Freigabe, `DELEGATE` niemals implizit; eine spätere Subdelegation ist eine eigene Spezifikation |

### 5.3 Was das für den Ist-Stand bedeutet

Die bestehende Prüfung in `remote_caps.rs` (`child.rights.0 & !parent.rights.0 != 0` → `ChainRightsExpanded`) deckt **nur I-1** ab. Sie ist notwendig, aber nicht hinreichend:

1. Ein Kind mit `DELEGATE` wäre heute zulässig, sobald der Elternsatz `DELEGATE` enthält. Nach I-2 ist das abzulehnen. **Verhaltensänderung**, nicht nur Präzisierung.
2. `MANAGE` und `AUDIT` sind ebenfalls heute durchreichbar, wenn der Elternsatz sie enthält.
3. I-3, I-4 und I-5 werden heute nicht geprüft. `deadline_us` und `resource_id` werden im Ticket transportiert, aber nicht gegen den Elternwert verglichen; der Widerruf arbeitet pro Prozess, nicht über Ketten.

**Folge, die ausdrücklich benannt wird:** Delegation wird damit **einstufig**. Ein Ticket mit `DELEGATE` kann andere Rechte weitergeben, aber das Kind erhält kein `DELEGATE` und kann nicht weitergeben. Wer Ketten will, braucht eine eigene Entscheidung (Policy oder ausdrückliche Subdelegationsregel). Das ist die gewünschte Wirkung, keine Nebenwirkung: eine begrenzte Delegation darf keine unkontrollierte Kette erzeugen.

### 5.4 Tests zu S-4 (vor Implementierung zu spezifizieren)

| Nr | Fall | Erwartung |
| --- | --- | --- |
| S4-01 | Kind mit Recht, das Eltern nicht hat | `ChainRightsExpanded` (heute schon) |
| S4-02 | Eltern hat `DELEGATE`, Kind fordert `DELEGATE` | Ablehnung nach I-2 (heute **nicht** abgelehnt) |
| S4-03 | Eltern hat `MANAGE`, Kind fordert `MANAGE` | Ablehnung nach I-6 |
| S4-04 | Eltern hat `AUDIT`, Kind fordert `AUDIT` | Ablehnung nach I-6 |
| S4-05 | Kind zeigt auf anderes Objekt | Ablehnung nach I-3 |
| S4-06 | `child.deadline > parent.deadline` | Ablehnung nach I-4 |
| S4-07 | Eltern widerrufen, Kind-Ticket danach verwendet | ungültig nach I-5 |
| S4-08 | `SIGN` an Kind ohne Policy-Freigabe | Ablehnung nach I-7 |
| S4-09 | Eltern ohne `DELEGATE` erzeugt Kind | Ablehnung: Delegation setzt `DELEGATE` voraus |

Nur S4-01 ist heute belegt. Die übrigen sind Anforderungen.

## 6. Verhältnis zum vierten Vokabular

`system/security::Right` bleibt bis P1 bestehen (D-12) und darf bis dahin nicht als zweite Wahrheit für neue Prüfungen dienen. Der Adapter (`Read`→`READ`, `Write`→`WRITE`, `Execute`→`EXEC`, `Map`→`WRITE|INSPECT`, `Sign`→`SIGN`, `Admin`→ entfällt) ist ein Arbeitspunkt der P1-Doppelablagenliste. `Admin` darf in keinem Fall als Vollmacht wirken.

## 7. K-Prüftabelle (Konvertierung, endgültig)

| Nr | Eingabe | Erwartung | Heute prüfbar |
| --- | --- | --- | --- |
| K-01 | `0` | gültig, leer | ja |
| K-02 | `1` | genau `READ` | ja |
| K-03 | `256` | `ACCESS` erhalten | nein, heute Verlust (u8 liest 0) |
| K-04 | `511` | `LEGACY_ALL` | nein, heute Verlust (u8 liest 255) |
| K-05 | `512` | `MANAGE` | nein, Bit fehlt |
| K-06 | `2048` | `AUDIT` | nein, Bit fehlt |
| K-07 | `4096` | `SIGN` | nein, Bit fehlt |
| K-08 | `8191` | `CURRENT_ALL` | nein |
| K-09 | `8192` | `Err(UnknownBits)` | ja |
| K-10 | `65535` | `Err(UnknownBits)`, kein Abschneiden | ja |
| K-11 | `u64::MAX` | `Err(UnknownBits)`, kein Überlauf | ja |
| K-12 | Kind ⊄ Eltern | `ChainRightsExpanded` | ja, implementiert |
| K-13 | Ticket-Roundtrip `CURRENT_ALL` | `[255, 31]` byteidentisch | ja, Format unverändert |

**K-12 und K-13 sind keine Implementierungsvalidierung.** Sie belegen eine bestehende Bitprüfung und ein bestehendes Format, nicht die Autorisierungssemantik. Die Fälle A-01 bis A-06 bleiben eine getrennte Klasse: ein gültiges Bit ist keine gültige Autorisierung.

## 8. Gate

| Punkt | Stand |
| --- | --- |
| E-1 | ARCHITECTURE_DECIDED |
| S-4 | entschieden (Liste plus sieben Invarianten) |
| `system/security::Right` | bleibt bis P1, keine zweite Wahrheit |
| E-2 bis E-7 | nicht ratifiziert, Einzelprüfung gegen D-1 bis D-12 |
| `SpawnProcess` `0x0060` | bleibt gesperrt |
| Implementierung | nicht freigegeben |
| Verifikation | nicht erfolgt, kein `CI_VERIFIED` |
| F-9 (Hashmaske) | geschlossen, Fehlalarm, keine Codeänderung |
| F-10 (Auditkette) | offen, gehört zu E-4, nicht zu E-2 |

Nächster Schritt: E-2 bis E-7 einzeln gegen D-1 bis D-12 prüfen, S4-01 bis S4-09 als Anforderungen übernehmen, danach ABI-Contract-Update, dann Ratifizierung, dann Implementierung.
