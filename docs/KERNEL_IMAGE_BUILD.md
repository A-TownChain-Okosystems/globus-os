# Kernel-Image bauen

Der Weg vom Quelltext zum bootfähigen Image, und was dabei festgelegt ist.

## Zwei Stufen, zwei Crates

| Stufe | Befehl | Ergebnis |
|---|---|---|
| Kernel-ELF | `cargo +nightly build -p shivacore --profile kernel --target x86_64-unknown-none --features x86-boot` | `target/x86_64-unknown-none/kernel/shivacore` |
| Image | `boot <kernel-elf> <ausgabe>` (aus `modules/atc-shivacore/boot`) | BIOS- und UEFI-Disk-Images |

Der Builder kompiliert den Kernel **nicht**. Er liest den fertigen ELF und legt
ihn per `bootloader` 0.11 in ein Image. Die Panik-Strategie des Kernels hängt
deshalb am Profil, mit dem der ELF gebaut wird, und das ist im Root-Manifest
festgelegt, nicht beim Aufrufer:

```toml
[profile.kernel]
inherits = "release"
panic = "abort"
```

Damit gilt: im Image gibt es keine Entfaltung, eine Panik endet an der
Panikstelle. Test- und Host-Builds bleiben beim Standardprofil mit Entfaltung,
damit `should_panic`-Tests weiter funktionieren. `scripts/qemu_boot.sh` baut
den Kernel entsprechend mit `--profile kernel`.

Voraussetzungen auf dem Build-Rechner: Toolchain `nightly` und das Target
`x86_64-unknown-none` (`rustup target add x86_64-unknown-none --toolchain nightly`).

## Befund: das Image ließ sich nicht mehr bauen

Mit dem Nightly-Stand vom 14.11.2026 brach der Kernel-Build mit fünf Fehlern ab,
alle in `modules/atc-shivacore/kernel/src/interrupts.rs`:

- zwei `extern "C"`-Blöcke ohne `unsafe` (Edition 2024 verlangt
  `unsafe extern "C"`)
- drei `#[no_mangle]`-Attribute ohne `unsafe(...)` (Edition 2024 verlangt
  `#[unsafe(no_mangle)]`)

Dieselbe Ursache traf das Init-Programm in sechs Dateien. Alle elf Stellen sind
auf die Edition-2024-Schreibweise umgestellt; die Symbole und ihre Namen sind
unverändert, es ist eine Schreibweise und keine Verhaltensänderung.

## Nachweis

Auf dem Nightly-Stand vom 14.11.2026:

- `cargo +nightly build -p shivacore --profile kernel --target
  x86_64-unknown-none --features x86-boot` → 0 Fehler, ELF 519.072 Bytes
- Der rustc-Aufruf des Kernel-Crates trägt `-C opt-level=3 -C panic=abort`
- `nm` auf den ELF findet `rust_begin_unwind` (der eigene Panik-Handler) und
  **kein** `_Unwind_Resume`
- `cargo +nightly check --manifest-path modules/atc-shivacore/init_program/Cargo.toml
  --target x86_64-unknown-none` → sauber
- `cargo test -p shivacore` auf Stable 1.100.0: 781 Tests grün

## Belegter Lauf: das Image bootet

`scripts/qemu_boot.sh <Sekunden> <Log> bios|uefi` baut alle drei Artefakte und
startet das Image headless mit serieller Ausgabe. Ergebnis vom 14.11.2026,
jeweils 45 Sekunden Laufzeit, ohne KVM (Software-Emulation):

| Modus | Image | Kontextwechsel | Logzeilen |
|---|---|---|---|
| BIOS | `images/shivacore-bios.img` | 414 | 2627 |
| UEFI | `images/shivacore-uefi.img` (OVMF) | 389 | 2486 |
| BIOS, Gegenprobe im Frischklon (30 s) | `images/shivacore-bios.img` | 264 | 1725 |

In beiden Läufen sind alle acht Meilensteine des Skripts erreicht:

- Kernel-Einstiegspunkt erreicht
- CPU HAL compatibility check OK
- ACPI RSDP/root/table checksums validated
- GDT/IDT/PIC OK
- Paging-Mapper + Heap initialisiert
- KernelState::boot() -> Done
- MADT local_apic=
- USER-001 entering

Der Lauf endet auf dem Timeout von `timeout` (Exit 124), nicht auf einem
Fehler: der Kernel läuft weiter und der Scheduler wechselt zwischen PID 1001
und 1002. Im BIOS-Log steht keine einzige Zeile mit `panic`, `error` oder
`fault`.

Damit ist die Kette Quelltext → Kernel-ELF → Image → laufendes System belegt,
auf Emulation. Echte Hardware und ein Lauf mit KVM sind nicht Teil dieses
Nachweises.

Was nach dem Boot sichtbar wird und wie weit der Betrieb reicht, steht getrennt
in `docs/BOOT_TO_LOGIN_TEST-2026-11-14.md` (Bildschirminhalt, echte
Tastatureingabe, Ende des implementierten Stadiums).

## Offen

- Der Boot-Builder selbst braucht Nightly (Zwang des `bootloader`-Crates) und
  ist ein eigenes Crate außerhalb des Root-Workspace; er erbt deshalb keine
  Workspace-Lints.
- Belegt ist der Lauf unter QEMU ohne KVM (Software-Emulation) und ohne echte
  Hardware.


## Befund 08.12.2026: LLVM-Codegen-Absturz im Bare-Metal-Build

**Ausgangslage:** Auf `main` @ `95bce804be58e6e7a471284a850a4f128b347d0c` scheitert
`cargo build` fuer `x86_64-unknown-none` nach erfolgreichem `cargo check` mit:

```text
rustc-LLVM ERROR: Do not know how to split the result of this operator!
```

Der Build-Fehler ist ein LLVM-Codegen-Fehler, kein Rust-Typ- oder Linkerfehler.
Der Kernel bindet `globus-entropy-core` ein; dieses verwendet `chacha20 = 0.9.1`.
Diese Version bietet fuer x86/x86_64 den Konfigurationsschalter
`chacha20_force_soft`, der die SIMD-/CPU-Dispatch-Implementierungen umgeht
und den portablen Software-Backend-Pfad erzwingt. Das ist fuer das
`x86_64-unknown-none`-Ziel die konservative, reproduzierbare Auswahl und
vermeidet den bekannten LLVM-SelectionDAG-Fehler bei nicht passenden
SIMD-/Target-Feature-Kombinationen.

**Build-Konfiguration:** Der Schalter ist target-spezifisch in
`.cargo/config.toml` hinterlegt und wird zusaetzlich in den expliziten
`RUSTFLAGS` der Kernel-QEMU-CI sowie `scripts/qemu_boot.sh` gesetzt,
da Umgebungsvariable `RUSTFLAGS` die Cargo-Konfigurationsflags ersetzt.

**Sicherheits-/Funktionsgrenze:** Es wird keine Kryptografie ersetzt oder
selbst implementiert. ChaCha20 bleibt die bestehende RustCrypto-Abhaengigkeit;
lediglich die Implementierungsvariante wird auf den portablen Softwarepfad
festgelegt. Host-Builds und andere Targets erhalten diese Target-spezifische
Vorgabe nicht.

**Abnahme:** Der Fix gilt erst als bestaetigt, wenn der CI-Job `ShivaCore Kernel Boot`
auf diesem Commit den Kernel-ELF baut und alle BIOS-/QEMU-CPU-Matrixlaeufe
bestehen. `cargo check` allein ist kein Codegen-Nachweis. Bis zum Abschluss
dieser CI bleibt der Status `IMPLEMENTED`, nicht `CI_VERIFIED` oder
`E2E_VERIFIED`.
