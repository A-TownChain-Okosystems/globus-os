# E-2 Klärungsvorlage: F-1 bis F-6 (und zwei fehlende Fragen)

**Status:** VORLAGE. E-2 **nicht entschieden**, nicht implementiert, nicht verifiziert.
**Bezugsstand:** `cb605552`, unverändert. Keine Datei im Repo geändert.
**Grundlage:** `E-2-SPAWNPROCESS-PRUEFBERICHT-2026-11-15.md` (F-1 bis F-6 im dortigen Wortlaut), `AD-CAPABILITY-RIGHTS-SSOT-001` (D-1 bis D-12, S-1 bis S-5).
**Regel:** Die Nummerierung F-1 bis F-6 bleibt unverändert. Zwei Themen aus der Owner-Liste haben im Prüfbericht **keine** F-Nummer (ELF-Abbildung, Admission); sie werden hier als F-7 und F-8 ergänzt, nicht in bestehende Nummern hineingedeutet.

---

## 0. Vier Befundgruppen, wie sie festgehalten werden

| Gruppe | Befund | Folge |
| --- | --- | --- |
| A | `0x0060` ist nur textuell vorgesehen: nicht im Enum, `parse(0x0060)` ergibt `InvalidSyscall`, keine Umkehrfunktion | Nummer und Decoder müssen gemeinsam entstehen, nicht als Enum-Ergänzung allein |
| B | Parserfähigkeit ist keine Abbildungsfähigkeit: Parser kennt alle `PT_LOAD` samt Nullauffüllung, Abbildung nutzt vier feste Regionen | ELF-Semantik muss in Abbildung übersetzt werden (F-7), nicht nur gelesen |
| C | Spawn-Pfad vergibt `READ \| WRITE \| EXEC \| DELEGATE` automatisch | Konflikt mit S-4, der an der Entstehungsgrenze entsteht, nicht erst bei Delegation (F-1, F-2) |
| D | Ein-Syscall-Variante empfohlen, aber nur mit acht Gates und Atomarität | Ratifizierung erst nach F-1 bis F-8, Gates bleiben eigenständig |

---

## 1. F-1: Welche Caps erbt ein Kind beim Spawn?

Wortlaut des Berichts: *keine, die des Eltern gefiltert, oder die im Startvertrag genannten?*

| Alt | Vorgehen | Auswirkung | Prüfpunkt |
| --- | --- | --- | --- |
| **A** | Das Kind erbt **nichts** automatisch. Es erhält ausschließlich Caps, die im Startvertrag ausdrücklich benannt sind und deren Rechte `⊆ Eltern ∩ R_delegable` sind | jede Weitergabe ist sichtbar und prüfbar; S-4 gilt an der Entstehungsgrenze | I-1, I-2, I-6, I-7 |
| B | Elternsatz automatisch gefiltert (ohne `MANAGE`, `AUDIT`, `DELEGATE`) | bequem, aber das Kind erhält Rechte, die niemand benannt hat; „gefiltert“ ist eine stille Vergabe | I-2 nur teilweise |
| C | Volle Kopie des Elternsatzes | klarer Verstoß gegen I-6/I-7 und gegen die Einstufigkeit | verworfen |

**Empfehlung A.** Wichtig zur Abgrenzung: die Caps auf die **eigenen** Segmente des Kindes sind keine Vererbung, sondern Konstruktion. Sie entstehen beim Abbilden aus `p_flags` und dürfen `READ`/`WRITE`/`EXEC` tragen, **niemals** `DELEGATE`, `MANAGE` oder `AUDIT`. `EXEC` erst nach bestandener Admission (F-8).

Dazu gehört die Korrektur des heutigen Verhaltens: der feste Satz in `process.rs` ist weder Vererbung noch Konstruktion, sondern eine Pauschale. Er ist mit A unvereinbar und wäre im Implementierungsschritt zu ersetzen, nicht zu ergänzen.

## 2. F-2: Wird `SPAWN` beim Kind automatisch vergeben?

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | `SPAWN` wird beim Spawn **nie** übertragen, auch nicht bei elterlichem Besitz | Einstufigkeit gilt auch für Prozessentstehung. Ein Prozess, der starten darf, bekommt `SPAWN` von der Autorität, nicht vom Elternprozess |
| B | Übertragung nur, wenn Eltern `SPAWN` hält **und** der Startvertrag es nennt | erzeugt Startketten, also genau die Kette, die S-4 ausschließt |
| C | immer | verworfen |

**Empfehlung A.** Folge, die benannt sein muss: eine Kette „Init startet Shell startet Programm“ ist damit **nicht** über Vererbung möglich. Sie braucht entweder je Prozess eine ausgestellte `SPAWN`-Cap von der Autorität oder einen Dienst, der Spawns vermittelt. Das ist eine Architekturentscheidung, kein Detail, und gehört in dieselbe Freigabe.

## 3. F-3: Format des Startvertrags

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | **Ein** fester, versionierter Block im Userspace; der Kernel kopiert ihn **einmal** vollständig in den Kernelspeicher und arbeitet nur auf der Kopie. Keine Zeiger im Block, Name und Argumente als ein zusammenhängender Byte-Bereich mit Länge | keine TOCTOU zwischen Prüfung und Nutzung; ein Zeiger im Block wäre eine zweite, ungeprüfte Nutzeradresse | 
| B | Zeiger auf eine Struktur, die mehrfach gelesen wird | zwischen zwei Lesevorgängen kann der Aufrufer den Inhalt ändern | 
| C | Argumente in Registern | widerspricht ABI 2.0 (Blockzeiger), kein Platz für Version und Längen | 

**Empfehlung A.** Verbindliche Feldregeln: `size` zuerst und geprüft vor jedem Feldzugriff; unbekannte Felder ab der bekannten Größe werden **abgelehnt**, nicht ignoriert (anders als bei Block-Erweiterungen, weil hier eine Sicherheitsentscheidung davon abhängt); Längen mit Obergrenze; Gesamtgröße ≤ `MAX_SYSCALL_PAYLOAD`.

## 4. F-4: Stack-Größe und Guard-Seite

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| A | feste Konstante im Kernel | kein Spielraum für Programme, die mehr brauchen; Änderung wäre Kernel-Änderung |
| B | Feld im Startvertrag mit harter Obergrenze | Aufrufer wählt innerhalb der Grenze; Overcommit muss ausgeschlossen sein |
| **C** | Feld im Startvertrag mit Obergrenze **und** immer vorhandener Guard-Seite darunter, Stack nie ausführbar | wie B, plus definierter Überlauf | 

**Empfehlung C.** Guard-Seite ist keine Höflichkeit: ohne sie läuft ein überlaufender Stack in die Nachbarabbildung, und der Fehler wird als Datenkorruption sichtbar statt als Seitenfehler. Stack-Rechte: `READ | WRITE`, niemals `EXEC`, unabhängig von `p_flags`.

## 5. F-5: Fehlende Frames

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| A | `ResourceExhausted`, sobald ein Frame fehlt | ehrlich, aber der Prozess kann mitten im Aufbau scheitern, wenn nicht vorab gerechnet wird |
| B | im Kernel warten | neue Semantik (Blockieren im Syscall), braucht Scheduler-Integration und eine Abbruchbedingung |
| **C** | **Vorab-Reservierung**: Bedarf aus Segmentgrößen berechnen, alle Frames und Tabellen vor der ersten Abbildung reservieren, erst dann abbilden | Entweder der ganze Spawn ist möglich oder er scheitert vor der ersten Änderung. Kein Warten im Kernel |

**Empfehlung C, mit A als Fehlerantwort.** Der vorhandene `FRAME_ALLOCATOR` wird wiederverwendet; ein zweiter Allokator wäre die Doppelimplementierung, die die Architektur ausschließt. Dazu gehört ein Zähler je Adressraum, damit die Freigabe im Rollback nachweisbar vollständig ist.

## 6. F-6: Synchrones oder nachladendes Abbilden

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | **synchron**: alle Segmente und der Stack werden vor der Freigabe abgebildet | deterministisch, keine Abhängigkeit vom Fehlerpfad; Admission liegt zwingend vor der ersten Ausführung |
| B | lazy: Seitenfehler lädt aus dem Image nach | macht die Korrektheit vom Seitenfehler-Pfad abhängig. Der heutige Fehlerpfad **beendet** Prozesse (`fault.rs`: `TerminateProcess` oder `PanicKernel`), er lädt keine Seiten. Lazy verlagert außerdem die Entscheidung über ausführbare Abbildungen in den Fehlerpfad und schwächt damit die Reihenfolge „erst Admission, dann Abbilden“ |
| C | hybrid: Text und Daten synchron, Stack lazy | zwei Semantiken in einem Pfad, zwei Fehlerbilder |

**Empfehlung A für die erste Freigabe.** Lazy ist später möglich, aber es ist eine eigene Entscheidung mit eigenem Nachweis (Seitenfehler-Pfad mit Nachladen, Abbildungsnachweis, Admission im Fehlerpfad). Es darf nicht als Implementierungsdetail mitlaufen.

---

## 7. Zwei Fragen ohne F-Nummer im Bericht

### F-7: Verbindliche `PT_LOAD`-Semantik (Owner-Thema „ELF-Abbildung“)

| Regel | Festlegung |
| --- | --- |
| Umfang | **alle** `PT_LOAD`, nicht „erster ausführbarer, erster beschreibbarer“ |
| Rechte | aus `p_flags`: `PF_R` → `READ`, `PF_W` → `WRITE`, `PF_X` → `EXEC`; nichts wird ergänzt |
| Nullauffüllung | `p_memsz > p_filesz`: Rest anonym und null-initialisiert abbilden. `p_filesz == 0` ist reines `.bss` und zulässig |
| Alignment | Segmentanfang seitenweise abrunden, Dateioffset entsprechend; Überlappung nach dem Runden erkennen, nicht vorher |
| Überlappung | zwei Segmente mit **unterschiedlichen** Rechten über derselben Seite: Ablehnung. Nicht zusammenführen, nicht „das stärkere gewinnt“ |
| W^X | gilt je Seite und über Segmentgrenzen hinweg; `WRITE`+`EXEC` ist abzulehnen, solange kein befristeter Installationszustand spezifiziert ist |
| Fenster | Abbildung nur im Nutzerfenster; Einstieg muss in einem ausführbaren Segment liegen, sonst Ablehnung |
| Grenzen | Segmentgröße und Gesamtbedarf gegen Obergrenzen prüfen, bevor Frames reserviert werden |

### F-8: Wann wird ein neuer Prozess sichtbar beziehungsweise ausführbar (Owner-Thema „Admission“)

| Alt | Vorgehen | Auswirkung |
| --- | --- | --- |
| **A** | PID wird **zuletzt** vergeben; bis zum Commit existiert kein adressierbarer Prozess | kein halber Prozess, kein Prozess, der auf `kill` oder eine Abfrage reagiert, bevor er fertig ist |
| B | PID sofort, Zustand `preparing`, aus Planung und Abfragen ausgeschlossen | braucht einen Zustand, den jeder Zugriffspfad kennt; ein vergessener Pfad macht den halben Prozess erreichbar |
| C | PID sofort und lauffähig | verworfen |

**Empfehlung A**, mit dem Commit als einem Schritt: Capabilities einsetzen, Prozess in die Planung aufnehmen, PID veröffentlichen. Vorher ist nichts davon sichtbar.

**Zum Nummernraum (Gruppe A):** Eine Enum-Ergänzung allein genügt nicht, wie die Owner-Vorgabe richtig festhält. Drei Varianten:

| Alt | Vorgehen | Bewertung |
| --- | --- | --- |
| A1 | Enum-Variante, Dispatcher-Arm antwortet mit einem **eigenen** Fehlercode „vorgesehen, nicht verfügbar“ | Nummer ist technisch repräsentativ und trotzdem nicht aufrufbar. Braucht einen neuen `AbiError`-Wert (E-6: heute 1 bis 7, geplant 8 `UnknownRights`, 9 `RightsNotMappable`, hier zusätzlich 10 für „nicht verfügbar“) |
| A2 | Enum und Arm erst gemeinsam mit vollständiger Admission-Prüfung | sauberste Reihenfolge, aber die Nummer bleibt bis dahin textlich |
| A3 | Enum ohne Arm | ergibt eine Nummer, die `InvalidSyscall` liefert, also „gibt es nicht“ behauptet, obwohl sie dokumentiert ist. Irreführend |

**Empfehlung A1**, weil sie den Unterschied zwischen „Tippfehler“ und „noch nicht verfügbar“ erhält, ohne eine Sicherheitsgrenze zu öffnen. A2 bleibt zulässig, wenn E-6 vorher entschieden ist.

---

## 8. Konsistenzmatrix gegen D-1 bis D-12 und S-4

| Frage | Berührt | Konflikt, der ohne Entscheidung entsteht |
| --- | --- | --- |
| F-1 | D-4, D-11, S-1, S-2, I-1, I-2, I-6, I-7 | automatische Vergabe umgeht die Delegierbarkeitsliste |
| F-2 | D-11, I-7 | Spawn-Ketten entstehen implizit |
| F-3 | D-8, D-9 | zwei Nutzerzeiger auf denselben Vertrag, Prüfung und Nutzung fallen auseinander |
| F-4 | D-5, S-3 | Stack mit `EXEC` wäre ein zweiter Ausführungspfad an der Admission vorbei |
| F-5 | D-7 | teilweise belegte Frames nach Abbruch sind ein Leck ohne Zähler |
| F-6 | D-9, S-5, AD-EXEC-KERNEL-ENFORCEMENT | Admission müsste im Fehlerpfad greifen, der heute nur beendet |
| F-7 | D-3, D-5 | Rechte aus `p_flags` dürfen nichts ergänzen, auch nicht „weil Loader es braucht“ |
| F-8 | D-9, S-5 | ein sichtbarer, aber unfertiger Prozess ist eine erreichbare Grenze mit halber Prüfung |

Alle acht Fragen sind ohne Änderung von E-1, S-4 oder D-1 bis D-12 beantwortbar. Keine Antwort verlangt eine neue Bitposition.

## 9. Acht Gates bleiben eigenständig

| Gate | bleibt | Bindung an Fragen |
| --- | --- | --- |
| Mapping-Gate | ja | F-7 |
| Frame-Gate | ja | F-5, Wiederverwendung des vorhandenen Allokators |
| Admission-Gate | ja | F-8, F-6 |
| Isolation-Gate | ja | F-7, Boot-Tabelle als Quelle |
| Rollback-Gate | ja | F-5, F-8 |
| Rights-Gate | ja | F-1, F-2 |
| Thread-Gate | ja | F-4, F-6 |
| Number-Gate | ja | Gruppe A, A1 oder A2 |

Kein Gate wird durch „SpawnProcess implementiert“ ersetzt. Jedes Gate braucht positiven und negativen Test.

## 10. Status

| Bereich | Stand |
| --- | --- |
| E-2 | geprüft, **nicht entschieden** |
| F-1 bis F-6 | offen, Empfehlungen in diesem Dokument |
| F-7, F-8 | ergänzt, weil sie in der Owner-Liste stehen, aber im Bericht keine Nummer hatten |
| `0x0060` | textuell vorgesehen, technisch nicht repräsentiert |
| Repo | `cb605552`, unverändert |
| Implementierung | nicht freigegeben |
| E-1, S-4 | unverändert gültig |
