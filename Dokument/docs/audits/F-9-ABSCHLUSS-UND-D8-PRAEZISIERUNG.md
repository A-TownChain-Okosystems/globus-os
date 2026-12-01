# Abschluss F-9, Präzisierung D-8, Zuordnung F-10 zu E-4

**Datum:** 15.11.2026
**Status:** F-9 **CLOSED – FALSE POSITIVE**. D-8 **präzisiert** (Wortlaut unten verbindlich). F-10 **neu, E-4 zugeordnet**.
**Bezugsstand:** `cb605552`, unverändert. Keine Codeänderung, keine Implementierungsfreigabe, kein `VERIFIED`.
**Abgrenzung Audit-Basis:** `cb605552` ist der **untersuchte** Quellstand dieses Dokuments, nicht der aktuelle `main`. Der aufnehmende Commit und jeder spätere Verifikations-HEAD ersetzen die Audit-Basis nicht; die Aussagen hier gelten ausschließlich für `cb605552`.
**Betroffene Dokumente:** `F-9-PRUEFBERICHT-HASH-MASKIERUNG-2026-11-15.md` (Befund), `AD-CAPABILITY-RIGHTS-SSOT-001-ENTSCHEIDUNG-2026-11-15.md` (D-8 ersetzt, Gate-Tabelle ergänzt).

---

## 1. F-9: Fehlalarm, technisch widerlegt

| Punkt | Befund |
| --- | --- |
| Stelle | `mod input`, `pack(scancode: u8, character: Option<char>) -> u64` |
| Ausdruck | `(c as u32 as u64) & 0xFF` |
| Quelle | Zeichenwert eines Tastenereignisses |
| Ziel | Bits 16 bis 24 eines 64-Bit-Ereigniswortes |
| Leser | `character()` mit derselben Maske |
| Test | bestehender Test deckt Packen und Auslesen ab |
| Rechtewerte in diesem Pfad | keine |

**Verbindliche Feststellung: Die `0xFF`-Maske ist korrekt und bleibt unverändert.** Eine Änderung auf `0xFFFF` wäre selbst ein Fehler gewesen, weil sie das Feld über die vereinbarte Grenze hinaus beschrieben und das benachbarte Bit 24 verfälscht hätte.

**Zur Prüfmethode:** Ein zusätzlicher Test, der `ACCESS` durch das Tastenereignis-Packformat schickt, wäre kein Sicherheitsnachweis gewesen, sondern eine Scheinprüfung an falscher Stelle. Er wird nicht aufgenommen.

## 2. D-8: Bytekompatibilität, verbindlicher Wortlaut

Der bisherige Satz „bytegleich" konnte eine historische Kompatibilität suggerieren, die nicht nachgewiesen ist. **Neuer normativer Wortlaut, übernommen:**

> Die Byteidentität der Ticket-Nutzlast gilt für den eingefrorenen Formatstand ab SC-006. Eine historische Bytekompatibilität mit Ticketformaten vor SC-006 wird nicht behauptet. Für diese Altformate liegt keine abgeschlossene Gegenprüfung vor.

Abgrenzung in Kurzform:

| Zeitraum | Rechtefeld | Gegenprüfung |
| --- | --- | --- |
| vor SC-006 | 1 Byte | keine, nicht behauptet |
| ab SC-006 | 2 Byte | ja, heutiger Stand |

Damit wird weder ein Formatbruch behauptet noch eine unbelegte Rückwärtskompatibilität versprochen. Die Entscheidung selbst (kein weiterer Breitenwechsel) bleibt unverändert.

## 3. F-10: Auditkettenintegrität, gehört zu E-4

**Nicht in E-2 zurückziehen.** Der Befund betrifft die Nachweisbarkeit des Auditpfades, nicht Prozessaufnahme oder Capability-Vererbung.

| Anforderung | FNV-1a ausreichend? |
| --- | --- |
| schnelle interne Prüfsumme | ja, je nach Zweck |
| Erkennung zufälliger Beschädigung | eingeschränkt |
| Manipulationsnachweis gegen Angreifer | nein |
| kryptografische Verkettung | nein |
| Nachweis der Audit-Historie | allein nicht ausreichend |

**Wichtige Einschränkung, die im Befund bleiben muss:** Ein kryptografischer Hash allein macht eine Auditkette nicht manipulationsfest. Es braucht zusätzlich eine geschützte Verankerung des Kettenzustands.

**Anforderungen an E-4 (Mindestumfang):**

1. kryptografische Hashfunktion mit festgelegter Version und eindeutigem Eingabeformat,
2. Verkettung jedes Eintrags mit dem Hash des Vorgängers,
3. kanonische Serialisierung der Auditfelder,
4. geschützte Speicherung beziehungsweise externe Verankerung des aktuellen Kettenkopfes,
5. Erkennung von Löschung, Einfügung, Umordnung und nachträglicher Änderung,
6. Tests für Manipulation, abgeschnittene Ketten und ungültige Vorgängerreferenzen.

**Zur Hashwahl:** Die konkrete Funktion wird erst nach Abgleich mit den bestehenden kryptografischen Primitive-SSOTs festgelegt. Keine zweite Hashimplementierung nur für das Auditmodul. Zur Erinnerung an die bestehende Festlegung: SHA-256 ist die Konsenshashgrundlage; die Eigenentwicklung ist für Konsensflächen nicht freigegeben. Für den Auditpfad ist die Wahl damit eine Zuordnungsfrage, keine Neuentwicklung.

**Drei Begriffe, die E-4 trennen muss:**

| Begriff | Bedeutung |
| --- | --- |
| Auditierbarkeit | Einträge sind vorhanden, lesbar und vollständig |
| Manipulationserkennung | eine Änderung wird bemerkt, auch wenn sie nicht verhindert werden kann |
| Manipulationsresistenz | eine Änderung ist ohne Schlüssel nicht möglich |

Der heutige Stand leistet Auditierbarkeit im Ansatz, Manipulationserkennung nur gegen Zufall, Resistenz nicht.

## 4. Aktualisierte Befundmatrix

| Befund | Ergebnis | Konsequenz |
| --- | --- | --- |
| F-9 Rechteverlust durch `0xFF` | widerlegt | geschlossen, keine Codeänderung |
| `simple_hash` | FNV-1a, 32 Bit, Kernel-Auditpfad | für Manipulationsschutz ungeeignet |
| F-10 | neuer Auditintegritätsbefund | E-4 zugeordnet |
| D-8 | historische Kompatibilitätsgrenze präzisiert | Dokumentkorrektur, Entscheidung unverändert |
| E-2 | weiterhin eigenständig offen | keine automatische Änderung |
| Repo-HEAD | `cb605552` | unverändert |

## 5. Reihenfolge

1. F-9 als `CLOSED – FALSE POSITIVE` führen (erledigt in diesem Dokument).
2. D-8 mit der SC-006-Grenze präzisieren (im Entscheidungsdokument eingetragen).
3. F-10 in E-4 aufnehmen (Zuordnung steht, Entscheidung offen).
4. E-2 unabhängig von F-10 weiterbearbeiten.
5. Bei E-4 zwischen Auditierbarkeit, Manipulationserkennung und tatsächlicher Manipulationsresistenz unterscheiden.

Keine Implementierungs- oder Verifikationsfreigabe. `cb605552` bleibt der unveränderte Bezugspunkt.

<!-- audit-basis: cb605552f623efca084e60e8110e4a64e0aec91e -->
