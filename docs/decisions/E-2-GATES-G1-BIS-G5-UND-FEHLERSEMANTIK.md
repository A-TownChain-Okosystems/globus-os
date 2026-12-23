# E-2 Gate-Antworten G1 bis G5 und Fehlersemantik der reservierten Nummer

**Status:** ENTSCHEIDUNGSGRUNDLAGE. E-2 **nicht entschieden**, nicht implementiert, nicht verifiziert.
**Bezugsstand:** `cb605552`, unverändert. Keine Datei im Repo geändert.
**Grundlage:** `E-2-F1-BIS-F8-KLAERUNGSVORLAGE-2026-11-15.md`, `AD-CAPABILITY-RIGHTS-SSOT-001` (D-1 bis D-12, S-1 bis S-5, I-1 bis I-7).

---

## 0. Zwei Präzisierungen, übernommen

| Nr | Festlegung |
| --- | --- |
| P-1 | **Vorabreservierung ist allumfassend:** alle Frames und Tabellen werden vor der Veröffentlichung reserviert. Bei Ressourcenmangel scheitert der Spawn **vollständig**, und alle bereits reservierten Ressourcen werden freigegeben. Es existiert kein unvollständiger Prozesszustand. |
| P-2 | **Synchrones Abbilden ist eine Festlegung für den gegenwärtigen Stand**, kein Verbot für später. Nachladendes Abbilden wäre eine eigene Architekturentscheidung mit eigenem Fehler- und Sicherheitsmodell (F-6 bleibt damit beantwortet, nicht abgeschafft). |

---

## 1. Drei Kategorien von Rechten, die getrennt bleiben müssen

Die Verwirrung entsteht, wenn „Vererbung“, „Konstruktion“ und „Ausstellung“ als dasselbe behandelt werden.

| Kategorie | Was passiert | Wer entscheidet | Beispiele |
| --- | --- | --- | --- |
| **Konstruktion** | Caps auf die eigenen Segmente des Kindes entstehen beim Abbilden aus `p_flags` | niemand, es ist eine Folge der Abbildung | `READ` auf Datenseite, `EXEC` auf Codesegment nach Admission |
| **Ausstellung** | Caps auf fremde Objekte werden von einer zuständigen Stelle erteilt | **Capability Authority** | `FileSystem`, `IpcChannel`, künftig `Spawn` |
| **Vererbung** | Rechte gehen vom Elternprozess auf das Kind über | **findet nicht statt** (F-1 A) | keine |

Nur die dritte Kategorie ist verboten. Ohne die Unterscheidung wäre jeder Prozess rechtlos, weil „keine Vererbung“ sonst auch die eigenen Seitencaps verhindern würde.

**Zusatzregel zur Konstruktion:** Segmentcaps tragen ausschließlich `READ`, `WRITE`, `EXEC` nach `p_flags`. `DELEGATE`, `MANAGE`, `AUDIT`, `SIGN` und `SPAWN` entstehen dort **nie**, auch nicht bei `p_flags = 7`.

---

## 2. G1: Wer stellt die expliziten Kind-Capabilities aus?

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | **Eine** Authority im Kernel, ein Ausstellungspfad, benannte Policy je Komponente. Der Spawn-Vertrag nennt angeforderte Caps; die Authority prüft und stellt aus oder lehnt ab | ein Prüfpunkt, prüfbar, keine zweite Wahrheit. Solange kein IPC-Transport existiert, ist eine Nutzerraum-Authority nicht erreichbar |
| B | Service Space als Authority über einen Broker | architektonisch sauberer, aber setzt Transport voraus, den es nicht gibt; der Kernel müsste dann raten, ob die Anfrage echt ist |
| C | Elternprozess stellt die Caps selbst aus | genau die Vererbung, die F-1 A ausschließt | 

**Empfehlung A**, mit der ausdrücklichen Zielform B, sobald der Transport steht. Die Policy, nach der A prüft, ist ein benanntes Objekt (Komponente → Obergrenze), keine hartkodierte Liste im Spawn-Code.

**Klarstellung zu `SPAWN`:** Ein Kind erhält `SPAWN` niemals durch Vererbung. Es kann `SPAWN` später erhalten, wenn die Authority es ihm ausdrücklich ausstellt. Das ist eine eigenständige Autoritätsentscheidung, keine Delegationskette, und hält das Modell einstufig.

## 3. G2: Wird jede angeforderte Capability gegen die Delegierbarkeitsliste geprüft?

**Prüfzeitpunkt: bei der Ausstellung, nicht beim Spawn.** Der Spawn-Pfad ist Konsument der Entscheidung, nicht ihr Ort.

Drei Regeln, die zusammen gelten müssen:

1. Angeforderte Rechte `⊆` Policy-Obergrenze der Komponente (Ausstellung).
2. Kein Ausstellungsrecht ohne Objektbindung: jede Cap nennt ihr Objekt, nie eine Klasse.
3. **„Nicht delegierbar“ heißt nicht „nicht vergebbar“.** `MANAGE` und `AUDIT` stehen auf der Delegierbarkeitsliste auf „nein“ (I-2, I-6). Die Authority darf sie dennoch ausstellen, sonst könnten sie überhaupt nicht existieren. Verboten ist die Weitergabe durch einen Prozess, nicht die Vergabe durch die Autorität.

Ohne Punkt 3 wäre S-4 unerfüllbar: die Liste würde nicht Delegation begrenzen, sondern das gesamte Rechtssystem auf fünf Bits reduzieren.

## 4. G3: Werden Frames vollständig reserviert und in jedem Fehlerpfad zurückgegeben?

| Element | Festlegung |
| --- | --- |
| Bedarfsrechnung | aus Segmentgrößen (`p_memsz`, seitenweise gerundet), Stackgröße plus Guard-Seite, Seitentabellen je Ebene |
| Reservierung | **vor** der ersten Abbildung, vollständig, aus dem vorhandenen `FRAME_ALLOCATOR` (kein zweiter Allokator) |
| Buchführung | ein Zähler je Versuch: reservierte Frames, angelegte Tabellen. Ohne Zähler ist Rückgabe nicht nachweisbar |
| Fehlerpfad | jeder Abbruch gibt **alle** Positionen des Versuchs zurück, in umgekehrter Reihenfolge |
| Nachweis | Fehlerinjektion an jedem Schritt (Reservierung, jede Segmentabbildung, Stack, Tabellenerstellung, Admission, Capability-Ausstellung, Veröffentlichung). Nach jedem Abbruch muss der Zähler bei null stehen |
| Nachbarschaft | ein abgebrochener Versuch darf den Bestand anderer Prozesse nicht verändern (Messung vor und nach dem Versuch) |

**Empfehlung:** Der Zähler ist Teil der Prüfung, nicht nur des Codes. Ein Rollback ohne messbaren Zähler ist eine Behauptung.

## 5. G4: Werden alle F-7-Regeln vor der Veröffentlichung geprüft?

Feste Reihenfolge, jeder Schritt kann abbrechen:

1. Block und Startvertrag prüfen (Version, Größe, Längen, keine Zeiger im Vertrag).
2. Rechte prüfen: `SPAWN` auf einer Process-Cap, objektgebunden.
3. ELF-Abbild prüfen: Typ, Einstieg im ausführbaren Segment, alle `PT_LOAD`, `p_filesz ≤ p_memsz`, Rechte aus `p_flags`, Alignment, Überlappungen mit unterschiedlichen Rechten ablehnen, W^X je Seite.
4. Bedarf rechnen und **vollständig** reservieren (G3).
5. Abbilden, alle Segmente plus Stack plus Guard.
6. Admission prüfen, bevor ausführbarer Speicher freigegeben wird.
7. Segmentcaps aus `p_flags` konstruieren, ausgestellte Caps einsetzen (G1, G2).
8. Prozess veröffentlichen (G5).

**Wichtig:** Schritt 6 steht **vor** Schritt 7 und **vor** 8, weil `EXEC` auf dem Codesegment ohne bestandene Admission ein Ausführungspfad an der Grenze vorbei wäre.

## 6. G5: Wird die Prozesskennung erst nach vollständiger Vorbereitung vergeben?

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | Kennung **zuletzt**; bis zum Commit existiert kein adressierbarer Prozess | kein halber Prozess in Planung, Abfragen, `kill`-Pfad |
| B | Kennung sofort, Zustand `preparing`, überall ausgeschlossen | verlangt, dass **jeder** Zugriffspfad den Zustand kennt; ein vergessener Pfad macht den Teilprozess erreichbar |
| C | Kennung sofort und lauffähig | verworfen |

**Empfehlung A.** Commit-Punkt ist ein Schritt: Capabilities einsetzen, Prozess in die Planung aufnehmen, Kennung veröffentlichen. Vorher ist nichts davon sichtbar.

---

## 7. Fehlersemantik der reservierten Nummer (E-6)

**Ist-Stand, gemessen am Quelltext:** `AbiError` ist `#[repr(u32)]` mit genau sieben Varianten (`1` bis `7`), die Dokumentation nennt die Werte stabil. Es gibt **keinen** erschöpfenden `match` über `AbiError` in `system/` oder `modules/`. Zwei Stellen lehnen eine unbekannte Nummer ab: `SyscallBlock::parse` (`lib.rs:244`) und der Kernel-Dispatcher (`syscall.rs:181`), beide mit `InvalidSyscall`.

Drei semantisch verschiedene Zustände brauchen drei Antworten:

| Zustand | Antwort | Wo entschieden |
| --- | --- | --- |
| Unbekannte Nummer | `InvalidSyscall` (1) | Parser und Dispatcher |
| Vorgesehene, nicht verfügbare Nummer | **neuer Wert 10** | Parser, aus einer Reservierungsliste im ABI-Crate |
| Verfügbare Nummer | normaler Ablauf | Dispatcher-Arm |

**Vergabe der neuen Werte, einmalig und endgültig:**

| Wert | Name | Bedeutung | Quelle |
| --- | --- | --- | --- |
| 8 | `UnknownRights` | Bit außerhalb `CURRENT_ALL` | E-1 |
| 9 | `RightsNotMappable` | Recht ohne Ziel (z. B. `Sign` vor der Zuordnung) | E-1 |
| 10 | `ReservedSyscall` | Nummer ist dokumentiert vorgesehen, aber nicht freigegeben | E-2 |

Die Werte 1 bis 7 bleiben unverändert. `ReservedSyscall` ist **kein** Ersatz für `InvalidSyscall`: die Unterscheidung ist der ganze Zweck. Sie sagt einem Aufrufer „richtig geraten, noch nicht verfügbar“ statt „falsch geraten“.

**Umsetzungsregel (eine Wahrheit):** Die Reservierungsliste lebt im ABI-Crate, zum Beispiel als `Syscall::is_reserved(id)`. Der Parser konsultiert sie. Der Kernel-Dispatcher behält seinen `_`-Zweig für Nummern, die weder implementiert noch reserviert sind. Damit gibt es genau eine Liste, nicht zwei.

**Abgleich mit den bestehenden Decoder-Tests:** Der vorhandene Test `unknown_opcode_is_rejected` prüft `0x7777` und bleibt damit gültig. Zu ergänzen sind:

| Nr | Fall | Erwartung |
| --- | --- | --- |
| N-21 | `0x0060` | `ReservedSyscall` (10), **nicht** `InvalidSyscall` |
| N-22 | `0x0061` | `InvalidSyscall` (1) |
| N-23 | alle neun implementierten Nummern | `Ok`, unverändert |
| N-24 | `0x7777` | `InvalidSyscall`, bestehender Test unverändert |
| N-25 | Statusrückgabe im Register | Wert 10 kommt unverändert beim Aufrufer an, keine Umnummerierung |
| N-26 | Dispatcher mit `0x0060` | `ReservedSyscall`, keine Zustandsänderung, keine Ressourcenbelegung |

**Nicht Teil dieser Festlegung:** ein Major-Wechsel. Die Erweiterung ist additiv, `repr(u32)` trägt sie, und kein bestehender Wert ändert seine Bedeutung.

---

## 8. Befund, der vor der Implementierung geklärt werden muss (F-9)

In `system/shivacore-api/src/lib.rs` steht in einer Hashberechnung `(c as u32 as u64) & 0xFF`. Wird dort ein Rechtewert verarbeitet, gehen alle Bits über 255 verloren, also genau `ACCESS`, `MANAGE`, `SPAWN`, `AUDIT` und `SIGN`. Zwei verschiedene Rechtesätze könnten dann denselben Hash ergeben.

**Status: Ort gefunden, Wirkung nicht abschließend geprüft.** Die Zeile gehört vor der Implementierung aufgeklärt: entweder ist dort ein echtes Bytefeld gemeint (dann ist die Maske richtig und die Stelle zu kommentieren), oder es ist eine Breitengrenze, die mit E-1 kollidiert. Diese Frage ist der Grund, warum der Befund hier steht und nicht in einer Fußnote.

---

## 9. Status

| Gate / Punkt | Stand |
| --- | --- |
| G1 Authority | beantwortet (A, Zielform B), nicht entschieden |
| G2 Rights | beantwortet, mit der Klarstellung „nicht delegierbar ≠ nicht vergebbar“ |
| G3 Memory | beantwortet, Zähler als Teil der Prüfung |
| G4 ELF | beantwortet, feste Prüfreihenfolge |
| G5 Admission | beantwortet, Kennung zuletzt |
| E-6 Fehlerwert | Wert 10 `ReservedSyscall` vorgeschlagen, 1 bis 7 unverändert |
| F-9 Hashmaske | offen, vor Implementierung zu klären |
| E-2 Gesamtentscheidung | **offen** |
| Repo `cb605552` | unverändert |
| Implementierung | nicht freigegeben |
| ABI-Contract-Update | erst nach ausdrücklicher Entscheidung |

Die Vorlage ist Entscheidungsgrundlage, keine Ratifizierung. Die fünf Gates, die Ausstellungsregel und die Fehlersemantik sind als **ein** Paket zu entscheiden, weil sie sich gegenseitig bedingen: ohne Authority kein Ausstellungspfad, ohne Ausstellungspfad kein Startvertrag, ohne Startvertrag keine Kennung.
