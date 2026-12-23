# E-2 Prüfbericht: `SpawnProcess` (isoliert)

**Status:** PRÜFBERICHT, E-2 **nicht entschieden**. `IN REVIEW`.
**Bezugsstand:** `cb605552`, frischer Klon. Keine Datei im Repo verändert.
**Abgrenzung Audit-Basis:** `cb605552` ist der **untersuchte** Quellstand dieses Dokuments, nicht der aktuelle `main`. Der aufnehmende Commit und jeder spätere Verifikations-HEAD ersetzen die Audit-Basis nicht; die Aussagen hier gelten ausschließlich für `cb605552`.
**Abgrenzung:** ausschließlich E-2. E-3 bis E-7 werden nicht vorweggenommen. E-1 und S-4 bleiben unverändert (`ARCHITECTURE_DECIDED`).
**Kein `IMPLEMENTED`, kein `VERIFIED`, kein `CI_VERIFIED`.**

---

## 1. Gegenstand

`SpawnProcess` soll einen neuen Prozess aus einem Programmimage erzeugen. Die Nummer `0x0060` ist reserviert. Zu prüfen ist, was heute vorhanden ist, was fehlt, welche ABI-Festlegungen daraus folgen und welche Alternativen bestehen.

## 2. Ist-Stand, gemessen

| Befund | Quelle | Bedeutung |
| --- | --- | --- |
| `0x0060` steht **nicht** im Enum `Syscall` | `system/shivacore-api/src/lib.rs`, nur Kommentar bei der `IdentityCheck`-Variante | Die Reservierung ist Prosa. Nichts im Code hält die Nummer frei, und `SyscallBlock::parse` mit `0x0060` ergibt `InvalidSyscall` |
| Kein Dispatcher-Arm | `kernel/src/syscall.rs`, `match` über neun Nummern | Ein Aufruf ist heute nicht nur unimplementiert, er ist unbekannt |
| Kein `from_id` im ABI | ABI-Crate | Nummer und Variante sind nicht rückwärts auflösbar; jede neue Nummer braucht zwingend beide Richtungen |
| ELF-Parser kennt **alle** `PT_LOAD` | `elf_loader.rs`: `p_filesz`, `p_memsz`, `zero_fill_len()`, `loadable_segments()` | Die Datei wird vollständig verstanden, inklusive Nullauffüllung |
| Abbildung nutzt feste Regionen | `userspace.rs`: `mapped_regions() -> [(u64, u64); 4]`, `map_user_binary` | Gemappt werden Code, Daten, Stack und die unteren Seitentabellen. Weitere `PT_LOAD` und `.bss` fallen heraus |
| `AddressSpace::create` verlangt einen Allokator als Parameter | `addr_space.rs` | Frames kommen vom Aufrufer, nicht aus einem globalen Zugriff. Der Doc-Kommentar warnt bereits vor der Vererbung aus der aktiven Tabelle |
| `FRAME_ALLOCATOR` existiert global | `memory.rs`: `spin::Mutex<Option<BootInfoFrameAllocator>>` | Ein Syscall-Pfad könnte ihn erreichen, tut es aber heute nicht; der Startpfad reicht einen eigenen Allokator durch |
| `Process::spawn` vergibt feste Rechte | `process.rs`: `Rights::READ \| WRITE \| EXEC \| DELEGATE` auf die Memory-Cap | **Kollision mit S-4**: `DELEGATE` wird automatisch vergeben, obwohl Delegation nach der Entscheidung nicht implizit entstehen darf |
| Betriebsfolge | Bootprotokoll: Seitenfehler `0x0` (Lesen), `0x31` (Schreiben) | Passt zum Befund: Stringliterale und null-initialisierte Felder liegen außerhalb der gemappten Regionen |

Damit sind beide von der Owner-Vorgabe genannten Voraussetzungen **bestätigt fehlend**: vollständige `PT_LOAD`-Abbildung und ein im Kernelkontext erreichbarer Frame-Allokator. Die zweite ist keine Bauarbeit am Allokator, sondern eine Frage des Zugriffspfads: der Allokator existiert, wird aber nicht bis in den Spawn-Pfad gereicht.

## 3. Anforderungen an die Entscheidung (Bezug D-1 bis D-12)

| Punkt | Vorgabe |
| --- | --- |
| Nummer | `0x0060`, reserviert, keine Umwidmung |
| Recht | `SPAWN` = Bit 10 = 1024 (aus E-1/D-4), auf einer Process-Cap, objektgebunden |
| Kein Ersatzrecht | `EXEC` darf Spawn **nicht** mitvertreten: `EXEC` ist das Recht am Objekt und wird von jedem Prozess für eigene Seiten gebraucht |
| ABI-Form | Blockzeiger, keine losen Register (ABI 2.0). `arg0` = Zeiger auf den Startvertrag, `arg1` = Länge |
| Fehler | `PermissionDenied` ohne `SPAWN`, `InvalidPayload` bei kaputtem Startvertrag, `ResourceExhausted` bei fehlenden Frames, `AbiError` 8 (`UnknownRights`) / 9 (`RightsNotMappable`) bleiben E-6 |
| Rückgabe | neue PID, sonst `value = 0` |
| Reihenfolge | Rechteprüfung vor jeder Frame-Allokation. Ein abgelehnter Spawn darf keinen Frame verbrauchen |

## 4. Alternativen

| Alt | Vorgehen | Vorteil | Nachteil / Risiko |
| --- | --- | --- | --- |
| **A** | Ein Syscall: Kernel liest den Startvertrag, bildet **alle** `PT_LOAD` ab (inkl. Nullauffüllung), setzt Stack, verlangt `SPAWN`, gibt PID zurück | löst (a) und (b) dort, wo die Frames vergeben werden; Admission bleibt an genau einer Stelle; ein Fehlerfall, ein Rollback | größter Einzelbrocken im Kernel, TCB wächst um den Lader |
| B | Zerlegung in `AddressSpaceCreate` + `MemoryMap` je Segment + `StartProcess`; Abbildung macht ein Nutzer-Loader | kleinere Kernel-Flächen, Loader im Nutzerraum | die Admission-Grenze aus AD-EXEC-KERNEL-ENFORCEMENT muss dann **vor** jeder ausführbaren Abbildung greifen, also doch im Kernel; Rückroll bei halbem Aufbau muss der Nutzer leisten; mehr Angriffsfläche, weil jeder Prozess beliebige Abbildungen beantragen kann |
| C | Kein Syscall, Prozesse nur beim Kernelstart | keine ABI-Änderung | jede Nutzerkante entfällt; `SpawnProcess` bleibt dauerhaft tote Nummer |

**Bewertung:** A ist die einzige Variante, die beide Voraussetzungen in einem Schritt schließt und die Admission-Grenze nicht verdoppelt. B ist keine schlechtere Architektur, sondern eine spätere: sie setzt `MemoryMap` (E-1-Nummer `0x0080`) und einen funktionierenden Admission-Pfad voraus, die es beide nicht gibt. C erfüllt den Zweck nicht und würde die Reservierung ad absurdum führen.

**Nicht Teil der Empfehlung:** die Behauptung, A sei bereits implementierbar. Ohne die fünf Nachweise aus Abschnitt 6 bleibt es bei der Sperre.

## 5. Vorwärtskompatibilität

1. `0x0060` bleibt, kein neuer Nummernraum, keine Kollision mit `0x0070`.
2. Das `SPAWN`-Bit ist additiv innerhalb `u16`. Ein Stand ohne das Bit weist ein Ticket damit fail-closed ab (`UnknownBits`), er gewährt nichts.
3. Das Ticketformat bleibt unberührt: 2 Byte LE, `CURRENT_ALL` = `0x1FFF`, keine neue Spalte.
4. `AbiError` bleibt additiv (E-6); kein Major-Wechsel nötig.
5. Ein späterer Wechsel auf Variante B wäre ein **neuer** Syscall, kein Umbau von `0x0060`. Die Nummer bliebe dann `RETIRED`, nicht umgewidmet.

## 6. Gates vor Freigabe (fünf Nachweise plus drei aus dem Ist-Stand)

| Gate | Prüfaussage | Status |
| --- | --- | --- |
| Mapping-Gate | **alle** `PT_LOAD`-Segmente abgebildet, inklusive `p_memsz > p_filesz` mit Nullauffüllung; ein Programm mit Stringliteral und `.bss` startet | offen, heute strukturell unmöglich (vier feste Regionen) |
| Frame-Gate | der Spawn-Pfad erhält Frames aus dem Kernelkontext, nicht aus einer vom Aufrufer gereichten Quelle | offen |
| Admission-Gate | ausführbare Abbildung nur nach dem Admission-Pfad aus AD-EXEC-KERNEL-ENFORCEMENT, vor der Freigabe | offen |
| Isolation-Gate | neuer Adressraum erbt die Boot-Tabelle, nicht die aktive; kein Stack des Vorgängers | im Bau, Kommentar in `addr_space.rs` beschreibt genau diesen Fehler |
| Rollback-Gate | scheitert ein Schritt, werden alle bis dahin vergebenen Frames und Tabellen freigegeben, kein halber Prozess, kein Zombie ohne PID-Buchung | offen |
| Rights-Gate | Kind erhält nur die im Startvertrag erlaubten Caps, **kein automatisches `DELEGATE`** | offen, heute kollidierend (`process.rs`) |
| Thread-Gate | Thread-Kontext kontrolliert initialisiert (RIP, RSP, Flags, Segmente), nicht aus dem Vorgänger übernommen | offen |
| Number-Gate | `0x0060` im Enum, in `id()` und in einer Umkehrfunktion, sonst ist die Reservierung weiter nur Prosa | offen |

## 7. S-4-Gates, abgeleitet und für jede Delegation gültig

| Gate | Positiver Test | Negativer Test |
| --- | --- | --- |
| Delegation Gate | Kind mit delegierbarem Recht, Eltern hält es | Kind fordert `MANAGE`, `AUDIT` oder `DELEGATE`, auch wenn der Elternsatz es enthält: Ablehnung |
| Object-Binding Gate | Kind auf demselben Objekt | Kind auf größerem oder anderem Objekt: Ablehnung |
| Lifetime Gate | `child.deadline ≤ parent.deadline` | `child.deadline > parent.deadline`: Ablehnung |
| Revocation Gate | Widerruf des Eltern invalidiert das Kind | Kind-Ticket nach Widerruf des Eltern weiterverwendet: ungültig |
| One-Level Gate | Kind hält delegierbare Rechte, aber kein `DELEGATE` | Kind versucht eine weitere Delegation: Ablehnung, auch mit gültigen Rechten |

Heute belegt ist allein die Teilmengenprüfung (`S4-01`). Die übrigen sind Anforderungen, keine Nachweise. `resource_id` und `deadline_us` werden im Ticket transportiert; transportierte Metadaten sind keine Sicherheitskontrollen, solange niemand sie prüft.

## 8. Offene Fragen, die die Entscheidung braucht

| Nr | Frage |
| --- | --- |
| F-1 | Welche Caps erbt ein Kind beim Spawn: keine, die des Eltern gefiltert, oder die im Startvertrag genannten? |
| F-2 | Wird `SPAWN` beim Kind automatisch vergeben oder nie (One-Level-Logik auch hier)? |
| F-3 | Format des Startvertrags: fester Block, oder ein Zeiger auf eine Struktur, die der Kernel prüft und kopiert? |
| F-4 | Stack-Größe und Guard-Seite: feste Konstante oder Feld im Startvertrag? |
| F-5 | Wird bei fehlenden Frames `ResourceExhausted` gemeldet oder gewartet? (Ein Warten im Kernel wäre eine neue Semantik.) |
| F-6 | Ist Spawn synchron (alle Segmente sofort abgebildet) oder lazy (Seitenfehler lädt nach)? Lazy verlangt einen definierten Fehlerpfad im Kernel. |

## 9. Status

| Punkt | Stand |
| --- | --- |
| E-2 | IN REVIEW, nicht entschieden |
| Empfehlung | Variante A, mit den acht Gates aus Abschnitt 6 |
| `0x0060` | bleibt reserviert, unverändert |
| Repo | `cb605552`, keine Änderung |
| Implementierung | nicht freigegeben |
| E-3 bis E-7 | nicht berührt |

<!-- audit-basis: cb605552f623efca084e60e8110e4a64e0aec91e -->
