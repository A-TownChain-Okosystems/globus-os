# E-1 Capability-Rechte-SSOT — Entwurf, Fassung 2

**Status:** ENTWURF zur formalen Bestätigung. **Nicht ratifiziert.** `cb605552` bleibt unverändert; dieses Dokument liegt nicht im Repository.
**Fassung 2** ersetzt Fassung 1 vom selben Tag und enthält die bestätigten Korrekturen (K-04/K-06), die Berichtigung der Bitbelegung und die Antworten auf die drei offenen technischen Fragen.
**Keine Implementierung, keine ABI-Änderung, kein `CI_VERIFIED`.**
Alle Zahlen sind am Quellstand `cb605552` gemessen, nicht geschätzt.

---

## 1. Bestätigte Korrektur K-04 / K-06

| Fall | Wert | Erwartung |
| --- | --- | --- |
| K-03 | `0x0100` = 256 | gültig, `ACCESS` erhalten |
| K-04 | `0x01FF` = 511 | gültig, `LEGACY_ALL` |
| K-06 | `0xFFFF` = 65535 | `Err(UnknownBits)` |
| K-06b | jeder Wert außerhalb `0x01FF` | fail-closed |

Die Rechnung: `0xFFFF & ~0x01FF = 0xFE00`. Diese 65024 Bitwerte sind unbelegt und werden zurückgewiesen, nicht abgeschnitten. Ein verlustfreier Durchlass von `0xFFFF` und die Ablehnung unbekannter Bits sind nicht gleichzeitig erfüllbar; die Fassung 1 hat das benannt, die Bestätigung liegt vor.

---

## 2. Berichtigung der Bitbelegung (Punkt 6, Frage 1)

Die vorgeschlagene Tabelle setzt `MAP` auf Bit 3 und `SIGN` auf Bit 4. **Beide Bits sind im Kernel belegt.** Gemessen aus `modules/atc-shivacore/kernel/src/capability.rs`:

| Bit | Wert | Kernel-Ist (Quelle) | Vorschlag Fassung 2 | Kollision mit Owner-Tabelle |
| --- | --- | --- | --- | --- |
| 0 | 1 | `READ` | `READ` | nein |
| 1 | 2 | `WRITE` | `WRITE` | nein |
| 2 | 4 | `EXEC` | `EXECUTE` | nein |
| 3 | 8 | **`DELEGATE`** | `DELEGATE` | **ja, Owner nennt Bit 3 `MAP`** |
| 4 | 16 | **`INSPECT`** | `INSPECT` | **ja, Owner nennt Bit 4 `SIGN`** |
| 5 | 32 | `SUBSCRIBE` | `SUBSCRIBE` | nein, Owners „32" stimmt |
| 6 | 64 | `ACK` | `ACK` | nein, Owners „64" stimmt |
| 7 | 128 | `SET_DEADLINE` | `SET_DEADLINE` | nein, Owners „128" stimmt |
| 8 | 256 | `ACCESS` | `ACCESS` | nein |
| 9 | 512 | unbenutzt | `MANAGE` | nein |
| 10 | 1024 | unbenutzt | `SPAWN` | nein |
| 11 | 2048 | unbenutzt | `AUDIT` | nein (neu, siehe Abschnitt 5) |
| 12 | 4096 | unbenutzt | `SIGN` | nein (neu) |

**Befund:** `MAP` und `SIGN` existieren **nur** in `system/security::Right` und haben im Kernel kein Bit. Eine Belegung von Bit 3 mit `MAP` würde `DELEGATE` umdefinieren, eine Belegung von Bit 4 mit `SIGN` würde `INSPECT` umdefinieren. Beides wäre ein stiller Bedeutungswandel in bereits signierten Tickets: ein Ticket mit `DELEGATE` würde nach der Umstellung als „darf abbilden" gelesen, ein Ticket mit `INSPECT` als „darf signieren". Genau das schließt die Owner-Regel „keine versehentliche Umdefinition" aus.

**Vorschlag:** Bits 3 bis 8 bleiben unverändert. `MANAGE` = 9, `SPAWN` = 10, `AUDIT` = 11. `SIGN` bekommt Bit 12, weil `system/security` es tatsächlich prüft (die Tests dort fragen `Right::Sign` ab) und weil ein eigenständiges Recht nur dann eines ist, wenn es ein Bit hat. `MAP` bekommt **kein** Bit, sondern bleibt eine Policy-Abbildung auf `WRITE | INSPECT`: Abbilden ist ein Schreibvorgang an der Seitentabelle mit Metadatenbezug, kein eigenes Zugriffsrecht. Wenn der Owner `MAP` als eigenes Recht will, wäre das Bit 13 und eine eigene Begründung.

---

## 3. `ALL`: statisch je ABI-Version, nie berechnet, nie persistiert (Punkt 6, Frage 2)

Gemessen und gerechnet:

| Konstante | Bits | Wert | Hex | Ticketbytes (2 Byte LE) |
| --- | --- | --- | --- | --- |
| `LEGACY_ALL` | 0 bis 8 | 511 | `0x01FF` | `[255, 1]` |
| `CURRENT_ALL` | 0 bis 10 | 2047 | `0x07FF` | `[255, 7]` |
| mit `AUDIT` | 0 bis 11 | 4095 | `0x0FFF` | `[255, 15]` |
| mit `SIGN` | 0 bis 12 | 8191 | `0x1FFF` | `[255, 31]` |
| `u16::MAX` | 0 bis 15 | 65535 | `0xFFFF` | ungültig |

**Verbindliche Regeln:**

1. `ALL` ist ein **statischer** Wert je ABI-Version, kein dynamischer Alias über „alle aktuell definierten Rechte". Zwei Konstanten parallel: `LEGACY_ALL = 0x01FF` (was alte Tickets bedeuten können) und `CURRENT_ALL` (was dieser Stand definiert). Ein berechnetes `ALL` würde rückwirkend die Bedeutung alter Signaturen ändern.
2. `ALL` wird **nie** in ein signiertes Ticket oder eine persistierte Capability geschrieben. Grund: ein gespeichertes `ALL` ist eine Vorwärtsvollmacht. Wird später ein Bit ergänzt, erbt jedes alte `ALL`-Ticket das neue Recht, ohne dass jemals jemand zugestimmt hat. Persistiert werden explizite Bits.
3. Eine Validierung gegen `CURRENT_ALL` ist eine Aussage über den prüfenden Stand, nicht über den ausstellenden. Beide Stände gehören ins Ticket-Umfeld dokumentiert, nicht ins Ticket selbst (Abschnitt 4).

---

## 4. Ticketmigration (Punkt 6, Frage 3)

**Ist-Stand:** `service_space/remote_caps.rs` schreibt `rights.bits()` als **2 Byte little endian** in die signierte Nutzlast. Ein Versionsfeld für Rechte existiert im Ticket nicht. Ein nachträgliches Feld würde die Nutzlast verlängern und jede bestehende Signatur ungültig machen; das ist ausgeschlossen.

**Mechanismus, der ohne Formatänderung trägt:**

| Schritt | Regel |
| --- | --- |
| Dekodierung | `Rights::try_from_bits(u16) -> Result<Rights, UnknownBits>`, niemals `truncate` |
| Reihenfolge | Länge → Signatur → Rechtebits. Ein unbekanntes Bit führt zur Ablehnung, bevor irgendein Recht wirkt |
| Unbekanntes Bit | `UnknownBits`, fail-closed. Kein Ignorieren, kein Ersetzen durch ein ähnliches Recht, kein Herabstufen auf `READ` |
| Ausstellen | nur explizite Bits, nie `ALL` |
| Alter Validator | weist `MANAGE`, `SPAWN`, `AUDIT`, `SIGN` ab, weil sie außerhalb seines `LEGACY_ALL` liegen. Die Ablehnung ist die gewünschte Wirkung, nicht ein Fehler |

**Testverfahren, das bestehende Tickets nicht invalidiert:**

1. **Goldene Tickets:** feste Felder (Issuer, Subject, Ressource, Nonce, Deadline) mit festem Schlüssel, einmal signiert und als Bytefolge eingefroren. Sie decken `ACCESS`, `LEGACY_ALL` ohne `ALL`-Persistenz, `DELEGATE` und eine Kombination ab. Erwartung: byteidentisch und weiterhin verifizierbar. Damit ist bewiesen, dass die Migration nichts Bestehendes kaputt macht.
2. **Eingefrorener Alt-Decoder:** die heutige Dekodierfunktion bleibt als Referenzimplementierung im Testbereich stehen. Ein Ticket mit `SPAWN` muss dort `UnknownBits` ergeben. Damit ist die Ablehnung durch einen alten Validator belegt und nicht behauptet.
3. **Grenzfall:** `0xFFFF` und `0x0800` müssen beide abgelehnt werden, `0x07FF` muss angenommen werden.
4. **Kein Re-Encoding:** ein empfangenes Ticket wird nicht neu signiert. Ein Re-Encoding wäre eine Rechteänderung unter alter Signatur.

---

## 5. Autorisierung ist nicht Bitrepräsentation (A-01 bis A-06)

Die Entscheidung ist **mindestens** ein Tupel:

```
Authorization = Subject + Object + Operation + Right + Context
```

| Nr | Eigenschaft | Prüfaussage |
| --- | --- | --- |
| A-01 | Objektbindung | eine Cap autorisiert genau ihr Objekt, nicht ihre Klasse |
| A-02 | Operationsbindung | `ACK` erlaubt kein `SET_DEADLINE`, `INSPECT` erlaubt kein `READ` |
| A-03 | Subsystemgrenzen | ein Recht in einem Subsystem gilt nicht im nächsten (`Console` öffnet kein `Device`) |
| A-04 | Delegationsbegrenzung | Kind ⊆ Eltern, transitiv; `ChainRightsExpanded` sonst |
| A-05 | Widerruf | wirkt vor der nächsten Operation, nicht erst beim nächsten Start |
| A-06 | Eskalation | `MANAGE` erlaubt Verwaltung des eigenen Objekts, nicht Zugriff auf Inhalte und nicht Rechtevergabe an Dritte |

`Right::Admin` entfällt als Bypass. `system/security::authorize` prüft künftig `(subject, object, operation, right)` und nicht `right == Admin`. Die sechs Eigenschaften sind eine eigene Testklasse, weil ein gültiges Bitmuster keine gültige Autorisierung ist.

---

## 6. `AUDIT` vor `MANAGE` (Empfehlung des Owners, übernommen)

Diagnosezugriff und administrative Kontrolle sind getrennte Sicherheitsdomänen. Ein Audit-Dienst braucht kein Verwaltungsrecht.

| Bit | Wert | Recht | Verwendung |
| --- | --- | --- | --- |
| 9 | 512 | `MANAGE` | Verwaltung genau des Objekts, das die Cap trägt (Registrierung, Widerruf, Umbenennung) |
| 11 | 2048 | `AUDIT` | Lesen von Audit- und Diagnosedaten, ohne Änderungsrecht |

Folge für E-4: `TraceRead` verlangt `AUDIT`, nicht `MANAGE`. Damit ist der Audit-Abruf nicht mehr implizit eine administrative Vollmacht.

---

## 7. Auswirkung auf E-2 bis E-6

| Entscheidung | Ergänzung | Stand nach Fassung 2 |
| --- | --- | --- |
| E-2 `SpawnProcess` | `SPAWN` Bit 10 = 1024, innerhalb `u16` | festgelegt, Implementierung gesperrt |
| E-3 Prozessinspektion | `INSPECT` Bit 4 (existiert bereits), auf einer Process-Cap | keine neue Nummer nötig |
| E-4 `TraceRead` | `AUDIT` Bit 11, **nicht** `MANAGE` | übernommen |
| E-5 `IrqAck` | erst nach E-1, weil `ACK` in der ABI-Fassung fehlt und nach der Migration benannt ist | Reihenfolge bestätigt |
| E-6 `AbiError` | `8` = `UnknownRights`, `9` = `RightsNotMappable`, additiv | festgelegt |

---

## 8. Status und nächster Schritt

| Punkt | Stand |
| --- | --- |
| Repo | `cb605552`, unverändert, kein Commit in diesem Schritt |
| E-1 | Entwurf Fassung 2, **nicht ratifiziert** |
| Bitbelegung | berichtigt, Kollision auf Bit 3/4 aufgelöst |
| `ALL` | statisch je Version, nie persistiert |
| Ticketformat | 2 Byte LE unverändert, Ablehnung statt Abschneiden |
| Offen bis zur Bestätigung | `SIGN` = Bit 12 bestätigen oder als Lücke führen; `MAP` ohne Bit bestätigen; `AUDIT` = Bit 11 bestätigen; `LEGACY_ALL`/`CURRENT_ALL` als zwei Konstanten bestätigen |

Kein `CI_VERIFIED`. Keine Implementierungsfreigabe.
