# F-9 Prüfbericht: Hash- und Maskierungsdatenfluss

**Status:** UNTERSUCHT. Ergebnis: **kein Rechteverlust.** Mein früherer Befund war ein Fehlalarm.
**Bezugsstand:** `cb605552`, read-only geprüft. Keine Codeänderung, kein Commit.
**Abgrenzung Audit-Basis:** `cb605552` ist der **untersuchte** Quellstand dieses Dokuments, nicht der aktuelle `main`. Der aufnehmende Commit und jeder spätere Verifikations-HEAD ersetzen die Audit-Basis nicht; die Aussagen hier gelten ausschließlich für `cb605552`.
**Auftrag:** Typ und Herkunft des maskierten Wertes, vollständiger Datenfluss, Signaturrelevanz, Kollisionen, negative Tests, keine stille Änderung bestehender Kodierung.

---

## 1. Was an der Stelle wirklich steht

Die maskierte Stelle liegt nicht in einer Hashberechnung, sondern im Eingabe-Layout der ABI:

```rust
pub mod input {
    pub const SCANCODE_MASK: u64 = 0xFF;
    pub const CHARACTER_SHIFT: u32 = 16;

    pub const fn scancode(word: u64) -> u8 { (word & SCANCODE_MASK) as u8 }

    pub const fn character(word: u64) -> Option<char> {
        let byte = ((word >> CHARACTER_SHIFT) & 0xFF) as u8;
        if byte == 0 { None } else { Some(byte as char) }
    }

    pub const fn pack(scancode: u8, character: Option<char>) -> u64 {
        let ch = match character {
            Some(c) => (c as u32 as u64) & 0xFF,
            None => 0,
        };
        (scancode as u64) | (ch << CHARACTER_SHIFT)
    }
}
```

**Typ und Herkunft:** `c` ist ein `char`. Gepackt wird **ein Byte** eines gedruckten Zeichens in die Bits 16 bis 24 eines 64-Bit-Wortes. Die Maske `0xFF` ist hier die Feldbreite, nicht eine Breitenbegrenzung, und `character()` liest mit derselben Maske zurück.

**Belegt durch:** bestehender Test `input::pack(0x1E, Some('a'))` mit den Prüfungen `scancode(word) == 0x1E` und `character(word) == Some('a')`. Nutzer der Funktion sind `kernel/src/input_queue.rs` und `greeter/src/main.rs`.

**Kein Rechtebezug:** In diesem Modul kommt kein Rechtewert vor. `ACCESS`, `MANAGE`, `SPAWN`, `AUDIT` und `SIGN` werden dort nicht verarbeitet, weder ganz noch maskiert.

## 2. Der vollständige Datenfluss der tatsächlichen Hashfunktion

Die Hashfunktion der ABI ist `simple_hash(data: &[u8]) -> Hash32` (FNV-1a über `u32`, auf 32 Byte gestreckt). Der Doc-Kommentar sagt es selbst: *it is not a cryptographic hash*.

| Frage | Messung |
| --- | --- |
| Wer ruft sie auf? | ausschließlich `kernel/src/security.rs`, zwei Stellen (Audit-Eintrag und Nachrechnung) |
| Was ist die Eingabe? | `hasher_input`, eine Bytefolge |
| Enthält die Eingabe Rechte? | nein, kein Aufrufer übergibt einen Rechtewert |
| Ist sie Teil einer signierten Nutzlast? | **nein**. Der Ticketpfad (`remote_caps::signing_payload`) verwendet sie nicht |
| Wird irgendwo ein Rechtewert gehasht? | nein, im gesamten Baum nicht |

**Signaturbasen der Tickets:** `signing_payload` schreibt die Rechte als 2 Byte LE (`rights.bits().to_le_bytes()`), ohne Hashschritt und ohne Maske. Eine Maskierung existiert in diesem Pfad nicht.

## 3. Kollisionen durch die Maske

Nicht möglich, weil kein Rechtewert durch die Maske läuft. Die vorgeschlagene Prüfung „verschiedene Rechtesätze erhalten denselben Hash-Eingang" ist damit gegenstandslos: es gibt keinen Hash-Eingang, der aus Rechten gebildet wird.

**Wichtig zur Prüfmethode:** Ein Test, der `ACCESS`, `MANAGE`, `SPAWN`, `AUDIT`, `SIGN` und `CURRENT_ALL` durch `input::pack` schickt, würde nichts prüfen, weil diese Werte dort nicht hingehören. Ein solcher Test wäre eine Scheinprüfung. Ich schlage ihn deshalb nicht vor.

**Sinnvolle Tests an dieser Stelle:** (a) Roundtrip `pack` → `scancode`/`character` für alle 256 Bytewerte, (b) `pack` mit `None` ergibt in Bits 16..24 den Wert 0, (c) ein Wort mit gesetztem Bit 24 darf `character` nicht verändern (Feldgrenze), (d) `signing_payload` ist für gleiche Tickets byteidentisch und für unterschiedliche Rechtebytes verschieden (besteht bereits als Test).

## 4. Neue Feststellung, die aus der Prüfung folgt (F-10)

Der Befund ist nicht der Rechteverlust, sondern die Hashwahl:

| Punkt | Befund |
| --- | --- |
| Funktion | FNV-1a über 32 Bit, als 32 Byte gestreckt |
| Verwendung | Hashkette der Audit-Einträge in `security.rs` |
| Eigenschaft | keine Kollisionsresistenz, keine kryptografische Bindung |
| Selbstauskunft | der Kommentar nennt sie ausdrücklich „not a cryptographic hash" |
| Folge | Audit-Einträge sind **nicht manipulationsfest**. Wer zwei Einträge mit gleichem Hash erzeugen kann, kann die Kette umschreiben, ohne dass die Nachrechnung anschlägt |

**Einordnung:** Für Autorisierung ist das heute unkritisch, weil `simple_hash` nicht in einer Rechte- oder Signaturprüfung steht. Für **Auditierbarkeit** ist es relevant, und Auditierbarkeit ist im ABI-Contract eine Ratifizierungsbedingung (Abschnitt 11, Punkt 3) und hängt an E-4. Empfehlung: F-10 als eigenen Punkt führen, nicht in E-2 mitentscheiden. Kandidat für die Umsetzung ist ein kryptografischer Hash an genau einer Stelle (die Auditkette), nicht ein Austausch der Funktion überall, weil sie als Kompatibilitätsprimitiv dokumentiert ist.

## 5. Präzisierung zu D-8 (Bytekompatibilität)

Der Quelltext enthält einen Hinweis, der die Aussage „Ticketformat bleibt bytegleich" genauer fasst als bisher dokumentiert:

> Rechte sind seit SC-006 16 Bit breit. Bis dahin war es ein Byte; Tickets aus der Zeit davor haben eine andere Signatur-Basis und werden nicht mehr gegengeprüft.

Damit gilt: Die Bytekompatibilität besteht **gegenüber dem Stand seit SC-006**, nicht historisch über alle Fassungen. Es gab bereits einen Breitenwechsel bei den Rechten, und er hat alte Tickets unbrauchbar gemacht. Diese Präzedenz stützt D-8 (kein weiterer Wechsel) und begrenzt zugleich die Zusage: Die Formulierung „bytegleich" darf nicht als „alle je ausgestellten Tickets bleiben gültig" gelesen werden. Ich empfehle, den Satz in D-8 entsprechend zu präzisieren, ohne die Entscheidung zu ändern.

## 6. Antwort auf die sechs verlangten Prüfungen

| Prüfung | Ergebnis |
| --- | --- |
| Typ und Herkunft des maskierten Wertes | `char` beim Packen eines Tastenereignisses, Feldbreite 8 Bit, Absicht |
| Vollständiger Datenfluss bis zur Hashberechnung | kein Pfad von Rechten zur Hashfunktion; `simple_hash` erhält nur Bytes aus dem Auditpfad |
| Teil einer signierten oder autorisierungsrelevanten Nutzlast? | nein, weder die Maskierung noch `simple_hash` |
| Kollidierende Rechtesätze | nicht möglich, weil keine Rechte gehasht werden |
| Negative Tests für die neuen Rechte | gegenstandslos an dieser Stelle; sinnvolle Tests siehe Abschnitt 3 |
| Stille Änderung bestehender Kodierung | keine Änderung vorgenommen; die Präzedenz aus SC-006 ist in Abschnitt 5 dokumentiert |

## 7. Status

| Punkt | Stand |
| --- | --- |
| F-9 | **geschlossen: kein Rechteverlust, keine Änderung nötig** |
| F-10 | neu, offen: nicht kryptografischer Hash in der Auditkette |
| D-8 | Wortlaut zu präzisieren (Kompatibilität seit SC-006), Entscheidung unverändert |
| Repo `cb605552` | unverändert |
| E-2 | weiterhin nicht ratifiziert |
| Implementierung | nicht freigegeben |

Kein `VERIFIED`. Ein Befund, der sich als falsch erweist, wird als falsch geführt, nicht als „teilweise richtig".

<!-- audit-basis: cb605552f623efca084e60e8110e4a64e0aec91e -->
