//! Stable, versioned userspace ABI exposed by ShivaCore.
//!
//! This crate contains only wire-safe identifiers and request/response types.
//! Kernel implementations remain private to ShivaCore.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

/// ACPI-Geraetebeschreibungen, die der Kernel an Treiber weitergibt.
pub mod acpi_devices;
/// MADT-Auswertung fuer Interrupt-Controller.
pub mod madt;

pub use globus_ipc::{Endpoint, Message, MessageHeader};

/// ABI 2.0.0: Der Syscall-Aufruf uebergibt keine losen Registerargumente mehr,
/// sondern einen versionierten Argumentblock im Userspace-Speicher.
///
/// Warum eine Major-Version: In 1.x lagen Opcode, Cap-Slot, vier Argumentwoerter
/// UND die Nutzlaenge in sechs Registern — `R8` war gleichzeitig Argumentwort
/// und Laengenfeld, ein Pufferzeiger hatte keinen Platz. Ein solcher Aufruf
/// kann nicht wachsen. Der Block traegt seine eigene Groesse, der Kernel liest
/// nur die Felder, die er kennt.
pub const ABI_MAJOR: u16 = 2;
/// Minor-Stand: vorwaertskompatibel, neue Felder werden angehaengt.
pub const ABI_MINOR: u16 = 0;
/// Gepackte ABI-Version, Major in den oberen 16 Bit.
pub const ABI_VERSION: u32 = ((ABI_MAJOR as u32) << 16) | ABI_MINOR as u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
/// Syscalls der stabilen ABI; der numerische Wert ist Teil des Vertrags.
pub enum Syscall {
    /// Gibt die CPU freiwillig ab.
    Yield = 0x0001,
    /// Beendet den aufrufenden Prozess. Das Exit-Code-Argument steht in
    /// `arg0`; der Kernel widerruft die Capabilities, setzt den Prozess auf
    /// Zombie und gibt seinen Adressraum verzoegert frei.
    Exit = 0x0002,
    /// Sendet eine Nachricht an einen Endpunkt.
    IpcSend = 0x0010,
    /// Empfaengt eine Nachricht von einem Endpunkt.
    IpcReceive = 0x0011,
    /// Fragt eine Capability ab, ohne sie zu veraendern.
    CapabilityQuery = 0x0020,
    /// Gibt ein Handle frei.
    HandleClose = 0x0030,
    /// Liest die monotone Zeit.
    MonotonicTime = 0x0040,
    /// Schreibt auf die Systemkonsole.
    ///
    /// `arg0` waehlt die Operation (`CONSOLE_OP_CLEAR` oder
    /// `CONSOLE_OP_WRITE`). Bei `CONSOLE_OP_WRITE` steht der Text im Puffer
    /// (`buffer_ptr`, `buffer_len`, hoechstens `CONSOLE_MAX_BYTES`). Der Aufruf
    /// verlangt eine Capability des Typs `Console` mit Schreibrecht.
    ///
    /// Die Konsole hat genau einen Schreiber. Sobald ein Prozess sie
    /// uebernimmt, zeichnet der Kernel selbst nichts mehr auf den Bildschirm;
    /// seine Ausgabe geht weiter auf die serielle Schnittstelle. Zwei
    /// Schreiber auf dieselbe Flaeche wuerden sich gegenseitig ueberschreiben.
    Console = 0x0050,
    /// Prueft ein Passwort gegen den Anmeldedatensatz (IDENT-003).
    ///
    /// Das Passwort steht im Puffer (`buffer_ptr`, `buffer_len`, hoechstens
    /// `IDENTITY_MAX_PASSWORD_BYTES`). Berechtigt ist nur der Besitzer der
    /// Konsole — das Anmeldefenster. Rueckgabe: `0` bestanden, `1` falsch,
    /// `2` kein Datensatz, `3` nicht berechtigt.
    ///
    /// Die Nummer `0x0060` bleibt fuer `SpawnProcess` reserviert (Vorgabe des
    /// Owners); die Pruefung liegt deshalb auf dem naechsten Schritt der
    /// Konvention (Vielfache von `0x10`).
    IdentityCheck = 0x0070,
}

/// Laengste Passworteingabe, die die Pruefung annimmt.
pub const IDENTITY_MAX_PASSWORD_BYTES: usize = 64;

impl Syscall {
    /// Numerische Syscall-Kennung, wie sie im Argumentblock steht.
    pub const fn id(self) -> u16 {
        self as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
/// Opakes Handle auf eine Capability des aufrufenden Prozesses.
pub struct CapabilityHandle(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
/// Opakes Handle auf ein Kernelobjekt.
pub struct ObjectHandle(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
/// Kanonische Capability-Rechte. Die Werte sind identisch mit der Kernel-SSOT.
pub enum CapabilityRight {
    /// Lesen eines Objekts.
    Read = 0x0001,
    /// Schreiben in ein Objekt.
    Write = 0x0002,
    /// Ausfuehren eines Objekts.
    Execute = 0x0004,
    /// Explizite einmalige Delegationsberechtigung.
    Delegate = 0x0008,
    /// Metadaten ohne Zugriff auf Inhalte lesen.
    Inspect = 0x0010,
    /// Ereignisse abonnieren.
    Subscribe = 0x0020,
    /// Ereignisse bestaetigen.
    Ack = 0x0040,
    /// Eine Deadline setzen.
    SetDeadline = 0x0080,
    /// Auf eine Ressource zugreifen.
    Access = 0x0100,
    /// Eine Ressource verwalten.
    Manage = 0x0200,
    /// Prozesse erzeugen.
    Spawn = 0x0400,
    /// Sicherheitsereignisse auditieren.
    Audit = 0x0800,
    /// Kryptografisch signieren.
    Sign = 0x1000,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
/// Fehler, die die ABI zurueckmeldet; die numerischen Werte sind stabil.
pub enum AbiError {
    /// Die Syscall-Nummer ist unbekannt.
    InvalidSyscall = 1,
    /// Das Handle ist unbekannt oder bereits freigegeben.
    InvalidHandle = 2,
    /// Die Capability deckt die Operation nicht.
    PermissionDenied = 3,
    /// Argumente oder Puffergroessen sind ungueltig.
    InvalidPayload = 4,
    /// Der Endpunkt existiert nicht oder ist geschlossen.
    EndpointUnavailable = 5,
    /// Eine Ressourcengrenze ist erreicht.
    ResourceExhausted = 6,
    /// Der Aufrufer erwartet eine andere ABI-Version.
    AbiVersionMismatch = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Versions-Handshake, den ein neuer Prozess mit dem Kernel fuehrt.
pub struct AbiHandshake {
    /// Major-Version, die der Aufrufer spricht.
    pub major: u16,
    /// Minor-Version, die der Aufrufer spricht.
    pub minor: u16,
}

impl AbiHandshake {
    /// Handshake auf die Version, die dieses Crate definiert.
    pub const CURRENT: Self = Self {
        major: ABI_MAJOR,
        minor: ABI_MINOR,
    };

    /// Kompatibel, wenn die Major-Version passt; Minor-Staende sind austauschbar.
    pub const fn compatible(self) -> bool {
        self.major == ABI_MAJOR
    }
}

/// Kleinste Blockgroesse, die ABI 2.0.0 versteht: sieben 64-Bit-Felder.
pub const SYSCALL_BLOCK_MIN_SIZE: usize = 56;

/// Groesster Block, den der Kernel liest. Begrenzt die Kopie aus dem
/// Userspace-Speicher, bevor irgendetwas interpretiert wird.
pub const SYSCALL_BLOCK_MAX_SIZE: usize = 256;

/// Flags im Opcode-Feld. Unbekannte Bits werden abgelehnt: ein Aufruf darf
/// nicht stillschweigend anders gemeint sein, als der Aufrufer denkt.
pub const SYSCALL_FLAG_NONE: u16 = 0;

/// Aufbau des Argumentblocks (alles little endian, 64 Bit):
///
/// ```text
/// Offset  0: size        Gesamtgroesse des Blocks, mindestens 56
/// Offset  8: opcode u16 | flags u16 | reserviert u32
/// Offset 16: capability  Cap-Handle, 0 = keine
/// Offset 24: arg0
/// Offset 32: arg1
/// Offset 40: buffer_ptr  Zeiger auf Nutzdaten im Userspace, 0 = keine
/// Offset 48: buffer_len  Laenge der Nutzdaten
/// ```
///
/// Erweiterbarkeit: Ein spaeterer Minor-Stand haengt Felder ab Offset 56 an und
/// erhoeht `size`. Der Kernel liest `min(size, was er kennt)` und ignoriert den
/// Rest; ein alter Kernel akzeptiert einen neuen Block also weiterhin. Ein
/// neuer Kernel akzeptiert alte Bloecke, weil `size` klein bleiben darf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyscallBlock {
    /// Groesse des Blocks in Bytes; der Kernel liest nur `min(size, bekannt)`.
    pub size: usize,
    /// Aufgerufener Syscall.
    pub opcode: Syscall,
    /// Reserviert fuer spaetere Minor-Staende, heute 0.
    pub flags: u16,
    /// Capability, unter der der Aufruf laeuft; `None` bei Aufrufen ohne.
    pub capability: Option<CapabilityHandle>,
    /// Erstes Argument, die Bedeutung haengt am Opcode.
    pub arg0: u64,
    /// Zweites Argument.
    pub arg1: u64,
    /// Zeiger auf Nutzdaten im Userspace, 0 bedeutet keine.
    pub buffer_ptr: u64,
    /// Laenge der Nutzdaten in Bytes.
    pub buffer_len: usize,
}

impl SyscallBlock {
    /// Baut einen Block ohne Nutzdaten.
    pub const fn new(opcode: Syscall, capability: Option<CapabilityHandle>) -> Self {
        Self {
            size: SYSCALL_BLOCK_MIN_SIZE,
            opcode,
            flags: SYSCALL_FLAG_NONE,
            capability,
            arg0: 0,
            arg1: 0,
            buffer_ptr: 0,
            buffer_len: 0,
        }
    }

    /// Liest einen Block aus rohen Bytes. Geprueft wird die Struktur, nicht die
    /// Absicht: Groesse, Opcode, Flags und Laengen. Die Rechtepruefung bleibt
    /// beim Dispatcher.
    pub fn parse(bytes: &[u8]) -> Result<Self, AbiError> {
        if bytes.len() < 8 || bytes.len() > SYSCALL_BLOCK_MAX_SIZE {
            return Err(AbiError::InvalidPayload);
        }
        let size = u64::from_le_bytes(read8(bytes, 0)?);
        if size < SYSCALL_BLOCK_MIN_SIZE as u64
            || size > bytes.len() as u64
            || size > SYSCALL_BLOCK_MAX_SIZE as u64
        {
            return Err(AbiError::InvalidPayload);
        }
        let word = u64::from_le_bytes(read8(bytes, 8)?);
        let opcode_id = (word & 0xFFFF) as u16;
        let flags = ((word >> 16) & 0xFFFF) as u16;
        let opcode = match opcode_id {
            x if x == Syscall::Yield.id() => Syscall::Yield,
            x if x == Syscall::IpcSend.id() => Syscall::IpcSend,
            x if x == Syscall::IpcReceive.id() => Syscall::IpcReceive,
            x if x == Syscall::CapabilityQuery.id() => Syscall::CapabilityQuery,
            x if x == Syscall::HandleClose.id() => Syscall::HandleClose,
            x if x == Syscall::MonotonicTime.id() => Syscall::MonotonicTime,
            x if x == Syscall::Exit.id() => Syscall::Exit,
            x if x == Syscall::Console.id() => Syscall::Console,
            x if x == Syscall::IdentityCheck.id() => Syscall::IdentityCheck,
            _ => return Err(AbiError::InvalidSyscall),
        };
        if flags != SYSCALL_FLAG_NONE {
            return Err(AbiError::InvalidPayload);
        }
        let capability = match u64::from_le_bytes(read8(bytes, 16)?) {
            0 => None,
            handle => Some(CapabilityHandle(handle)),
        };
        let arg0 = u64::from_le_bytes(read8(bytes, 24)?);
        let arg1 = u64::from_le_bytes(read8(bytes, 32)?);
        let buffer_ptr = u64::from_le_bytes(read8(bytes, 40)?);
        let buffer_len = u64::from_le_bytes(read8(bytes, 48)?);
        if buffer_len > MAX_SYSCALL_PAYLOAD as u64 {
            return Err(AbiError::InvalidPayload);
        }
        if buffer_len > 0 && buffer_ptr == 0 {
            return Err(AbiError::InvalidPayload);
        }
        Ok(Self {
            size: size as usize,
            opcode,
            flags,
            capability,
            arg0,
            arg1,
            buffer_ptr,
            buffer_len: buffer_len as usize,
        })
    }

    /// Schreibt den Block so, wie ihn der Kernel erwartet. Wird vom
    /// Userspace-Compiler und von Tests genutzt.
    pub fn write_to(&self, out: &mut [u8]) -> Result<usize, AbiError> {
        let size = self.size.max(SYSCALL_BLOCK_MIN_SIZE);
        if size > out.len() || size > SYSCALL_BLOCK_MAX_SIZE {
            return Err(AbiError::InvalidPayload);
        }
        out[..size].fill(0);
        out[0..8].copy_from_slice(&(size as u64).to_le_bytes());
        let word = u64::from(self.opcode.id()) | (u64::from(self.flags) << 16);
        out[8..16].copy_from_slice(&word.to_le_bytes());
        let cap = self.capability.map(|c| c.0).unwrap_or(0);
        out[16..24].copy_from_slice(&cap.to_le_bytes());
        out[24..32].copy_from_slice(&self.arg0.to_le_bytes());
        out[32..40].copy_from_slice(&self.arg1.to_le_bytes());
        out[40..48].copy_from_slice(&self.buffer_ptr.to_le_bytes());
        out[48..56].copy_from_slice(&(self.buffer_len as u64).to_le_bytes());
        Ok(size)
    }
}

const fn read8(bytes: &[u8], offset: usize) -> Result<[u8; 8], AbiError> {
    if offset + 8 > bytes.len() {
        return Err(AbiError::InvalidPayload);
    }
    let mut out = [0u8; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = bytes[offset + i];
        i += 1;
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Request to send one message over an endpoint.
pub struct IpcSendRequest {
    /// Endpoint the message goes to.
    pub endpoint: Endpoint,
    /// Capability authorising the send.
    pub capability: CapabilityHandle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Request to receive one message from an endpoint.
pub struct IpcReceiveRequest {
    /// Endpoint the message is taken from.
    pub endpoint: Endpoint,
    /// Capability authorising the receive.
    pub capability: CapabilityHandle,
    /// Upper bound on the payload the caller accepts.
    pub max_payload: u32,
}

/// Stable 32-byte digest exchanged across the kernel/service boundary.
pub type Hash32 = [u8; 32];

/// Deterministic compatibility hash used by existing Service-Space records.
///
/// This is deliberately kept as a contract primitive so callers do not import
/// the kernel security implementation. It is not a cryptographic hash.
pub fn simple_hash(data: &[u8]) -> Hash32 {
    let mut hash: u32 = 0x811c9dc5;
    for &byte in data {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    let mut result = [0u8; 32];
    result[..4].copy_from_slice(&hash.to_be_bytes());
    for i in (4..32).step_by(4) {
        hash ^= result[i - 4] as u32;
        hash = hash.wrapping_mul(0x01000193);
        result[i..i + 4].copy_from_slice(&hash.to_be_bytes());
    }
    result
}

/// Public capability rights representation. Kernel storage remains private.
/// Die u16-Breite ist Teil des Capability-SSOT-Vertrags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct CapabilityRights(pub u16);

/// Fehler bei der Dekodierung eines oeffentlichen Rechtebitfelds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityRightsError {
    /// Mindestens ein nicht definiertes Rechtebit ist gesetzt.
    UnknownBits,
}

impl CapabilityRights {
    /// Keine Rechte.
    pub const NONE: Self = Self(0);
    /// Lesen.
    pub const READ: Self = Self(0x0001);
    /// Schreiben.
    pub const WRITE: Self = Self(0x0002);
    /// Ausfuehren.
    pub const EXECUTE: Self = Self(0x0004);
    /// Delegieren.
    pub const DELEGATE: Self = Self(0x0008);
    /// Metadaten inspizieren.
    pub const INSPECT: Self = Self(0x0010);
    /// Ereignisse abonnieren.
    pub const SUBSCRIBE: Self = Self(0x0020);
    /// Ereignisse bestaetigen.
    pub const ACK: Self = Self(0x0040);
    /// Deadline setzen.
    pub const SET_DEADLINE: Self = Self(0x0080);
    /// Auf Ressource zugreifen.
    pub const ACCESS: Self = Self(0x0100);
    /// Ressource verwalten.
    pub const MANAGE: Self = Self(0x0200);
    /// Prozesse erzeugen.
    pub const SPAWN: Self = Self(0x0400);
    /// Sicherheitsereignisse auditieren.
    pub const AUDIT: Self = Self(0x0800);
    /// Kryptografisch signieren.
    pub const SIGN: Self = Self(0x1000);
    /// Historische Versionsmaske, kein Berechtigungsgrant.
    pub const LEGACY_ALL: Self = Self(0x01FF);
    /// Aktuelle SSOT-Maske, kein Berechtigungsgrant.
    pub const CURRENT_ALL: Self = Self(0x1FFF);

    /// Wahr, wenn alle Bits von `required` gesetzt sind.
    pub const fn contains(self, required: Self) -> bool {
        self.0 & required.0 == required.0
    }

    /// Validiert die vollstaendige Rechtebitmaske fail-closed.
    pub const fn try_from_bits(bits: u16) -> Result<Self, CapabilityRightsError> {
        if bits & !Self::CURRENT_ALL.0 != 0 {
            Err(CapabilityRightsError::UnknownBits)
        } else {
            Ok(Self(bits))
        }
    }

    /// Rohe Bitdarstellung.
    pub const fn bits(self) -> u16 {
        self.0
    }
}

impl core::ops::BitOr for CapabilityRights {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitAnd for CapabilityRights {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

/// Stable boot phases visible to services without exposing KernelState.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum KernelBootPhase {
    /// Der Heap steht bereit.
    Heap = 0,
    /// Capabilities koennen vergeben werden.
    Capabilities = 1,
    /// Prozesse koennen angelegt werden.
    Processes = 2,
    /// Der Planer laeuft.
    Scheduler = 3,
    /// IPC ist nutzbar.
    Ipc = 4,
    /// Das Dateisystem ist eingebunden.
    FileSystem = 5,
    /// Die Sicherheitsschicht ist aktiv.
    Security = 6,
    /// Der Boot ist abgeschlossen.
    Ready = 7,
}

/// Groesste Nutzlast, die der Kernel in einem Syscall kopiert.
pub const MAX_SYSCALL_PAYLOAD: usize = 1024 * 1024;

/// Konsole: Bildschirm leeren, Cursor nach oben links.
pub const CONSOLE_OP_CLEAR: u64 = 0;
/// Konsole: Text an der Cursorposition schreiben; `\n` beginnt eine neue Zeile.
pub const CONSOLE_OP_WRITE: u64 = 1;
/// Groesster Text, den ein Aufruf auf die Konsole bringt.
///
/// Der Wert ist absichtlich kleiner als `MAX_SYSCALL_PAYLOAD`: eine
/// Bildschirmzeile braucht keine Megabyte, und die Kopie im Kernel bleibt ein
/// fester Stapelpuffer.
pub const CONSOLE_MAX_BYTES: usize = 1024;

// Der Text eines Aufrufs bleibt unter der Nutzlastgrenze der ABI. Geprueft
// beim Uebersetzen, nicht beim Testen: eine spaetere Aenderung faellt sofort
// auf, nicht erst im Testlauf.
const _: () = assert!(CONSOLE_MAX_BYTES <= MAX_SYSCALL_PAYLOAD);

/// Tastenereignis, wie der Kernel es in einem 64-Bit-Wort zustellt.
///
/// Das Layout steht hier und nicht in jeder Programmquelle neu: Scancode in den
/// unteren acht Bits, das gedruckte Zeichen (falls es eines gibt) in Bits 16..24.
/// Ein Wort 0 heisst "nichts anliegend", weil Scancode 0 in Scan-Set 1 nicht
/// vorkommt.
pub mod input {
    /// Bits, in denen der Scancode liegt.
    pub const SCANCODE_MASK: u64 = 0xFF;
    /// Verschiebung, unter der das Zeichen liegt.
    pub const CHARACTER_SHIFT: u32 = 16;

    /// Scancode aus einem gepackten Ereignis.
    pub const fn scancode(word: u64) -> u8 {
        (word & SCANCODE_MASK) as u8
    }

    /// Gedrucktes Zeichen aus einem gepackten Ereignis, falls eines dabei ist.
    pub const fn character(word: u64) -> Option<char> {
        let byte = ((word >> CHARACTER_SHIFT) & 0xFF) as u8;
        if byte == 0 { None } else { Some(byte as char) }
    }

    /// Packt Scancode und Zeichen zu einem Wort.
    pub const fn pack(scancode: u8, character: Option<char>) -> u64 {
        let ch = match character {
            Some(c) => (c as u32 as u64) & 0xFF,
            None => 0,
        };
        (scancode as u64) | (ch << CHARACTER_SHIFT)
    }
}

/// Kanal, an dem der Kernel Tastenereignisse zustellt.
///
/// Der Wert steht hier und nicht zweimal: Kernel und Userspace muessen
/// denselben Kanal meinen, sonst liest das Programm an einer leeren Stelle.
pub const KERNEL_INPUT_CHANNEL: u64 = 1;

/// Wahr, wenn die gepackte Version die Major-Version dieser ABI traegt.
pub const fn validate_abi_version(version: u32) -> bool {
    (version >> 16) as u16 == ABI_MAJOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_is_stable() {
        assert_eq!(ABI_VERSION, 0x0002_0000);
        // Minor bleibt kompatibel, Major nicht.
        assert!(validate_abi_version(0x0002_ffff));
        assert!(!validate_abi_version(0x0001_0000));
        assert!(!validate_abi_version(0x0003_0000));
    }

    #[test]
    fn block_round_trips_through_bytes() {
        let mut block = SyscallBlock::new(Syscall::IpcReceive, Some(CapabilityHandle(7)));
        block.arg0 = 1;
        block.arg1 = 64;
        block.buffer_ptr = 0x400000;
        block.buffer_len = 64;
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        let written = block.write_to(&mut bytes).expect("Block schreiben");
        assert_eq!(written, SYSCALL_BLOCK_MIN_SIZE);
        assert_eq!(SyscallBlock::parse(&bytes[..written]), Ok(block));
    }

    #[test]
    fn block_must_declare_at_least_the_minimum_size() {
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        bytes[0..8].copy_from_slice(&8u64.to_le_bytes());
        assert_eq!(SyscallBlock::parse(&bytes), Err(AbiError::InvalidPayload));
    }

    #[test]
    fn block_may_not_claim_more_bytes_than_it_occupies() {
        // size = 200, geliefert werden 56 Byte: der Aufrufer luegt ueber seinen
        // eigenen Puffer, bevor der Kernel irgendetwas liest.
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        bytes[0..8].copy_from_slice(&200u64.to_le_bytes());
        assert_eq!(
            SyscallBlock::parse(&bytes[..SYSCALL_BLOCK_MIN_SIZE]),
            Err(AbiError::InvalidPayload)
        );
    }

    #[test]
    fn unknown_opcode_is_rejected() {
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        bytes[0..8].copy_from_slice(&(SYSCALL_BLOCK_MIN_SIZE as u64).to_le_bytes());
        bytes[8..16].copy_from_slice(&0x7777u64.to_le_bytes());
        assert_eq!(SyscallBlock::parse(&bytes), Err(AbiError::InvalidSyscall));
    }

    #[test]
    fn unknown_flags_are_rejected_instead_of_ignored() {
        let mut block = SyscallBlock::new(Syscall::Yield, None);
        block.flags = 0b10;
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        block.write_to(&mut bytes).expect("schreiben");
        assert_eq!(SyscallBlock::parse(&bytes), Err(AbiError::InvalidPayload));
    }

    #[test]
    fn newer_block_with_extra_fields_stays_readable() {
        // Erweiterbarkeit: ein spaeterer Minor-Stand haengt Felder an und
        // erhoeht size. Ein 2.0-Kernel muss den Block weiterhin verstehen.
        let mut block = SyscallBlock::new(Syscall::MonotonicTime, None);
        block.size = SYSCALL_BLOCK_MIN_SIZE + 40;
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        let written = block.write_to(&mut bytes).expect("schreiben");
        assert_eq!(written, SYSCALL_BLOCK_MIN_SIZE + 40);
        let parsed = SyscallBlock::parse(&bytes[..written]).expect("lesbar");
        assert_eq!(parsed.opcode, Syscall::MonotonicTime);
        assert_eq!(parsed.size, SYSCALL_BLOCK_MIN_SIZE + 40);
    }

    #[test]
    fn buffer_length_without_pointer_is_rejected() {
        let mut block = SyscallBlock::new(Syscall::IpcSend, Some(CapabilityHandle(1)));
        block.buffer_len = 16;
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        block.write_to(&mut bytes).expect("schreiben");
        assert_eq!(
            SyscallBlock::parse(&bytes[..SYSCALL_BLOCK_MIN_SIZE]),
            Err(AbiError::InvalidPayload)
        );
    }

    #[test]
    fn oversized_buffer_is_rejected() {
        let mut block = SyscallBlock::new(Syscall::IpcSend, None);
        block.buffer_ptr = 0x400000;
        block.buffer_len = MAX_SYSCALL_PAYLOAD + 1;
        let mut bytes = [0u8; SYSCALL_BLOCK_MAX_SIZE];
        block.write_to(&mut bytes).expect("schreiben");
        assert_eq!(
            SyscallBlock::parse(&bytes[..SYSCALL_BLOCK_MIN_SIZE]),
            Err(AbiError::InvalidPayload)
        );
    }

    #[test]
    fn block_does_not_write_past_the_caller_buffer() {
        let block = SyscallBlock::new(Syscall::Yield, None);
        let mut small = [0u8; 32];
        assert_eq!(block.write_to(&mut small), Err(AbiError::InvalidPayload));
    }

    #[test]
    fn syscall_ids_are_stable() {
        assert_eq!(Syscall::IpcSend.id(), 0x0010);
        assert_eq!(Syscall::MonotonicTime.id(), 0x0040);
    }

    #[test]
    fn simple_hash_is_stable() {
        assert_eq!(simple_hash(b"abc"), simple_hash(b"abc"));
        assert_ne!(simple_hash(b"abc"), simple_hash(b"abd"));
    }

    #[test]
    fn capability_rights_are_monotonic_and_lossless() {
        let expected = [
            (CapabilityRight::Read, CapabilityRights::READ),
            (CapabilityRight::Write, CapabilityRights::WRITE),
            (CapabilityRight::Execute, CapabilityRights::EXECUTE),
            (CapabilityRight::Delegate, CapabilityRights::DELEGATE),
            (CapabilityRight::Inspect, CapabilityRights::INSPECT),
            (CapabilityRight::Subscribe, CapabilityRights::SUBSCRIBE),
            (CapabilityRight::Ack, CapabilityRights::ACK),
            (CapabilityRight::SetDeadline, CapabilityRights::SET_DEADLINE),
            (CapabilityRight::Access, CapabilityRights::ACCESS),
            (CapabilityRight::Manage, CapabilityRights::MANAGE),
            (CapabilityRight::Spawn, CapabilityRights::SPAWN),
            (CapabilityRight::Audit, CapabilityRights::AUDIT),
            (CapabilityRight::Sign, CapabilityRights::SIGN),
        ];
        for (right, bits) in expected {
            assert_eq!(right as u16, bits.bits());
            assert_eq!(CapabilityRights::try_from_bits(bits.bits()), Ok(bits));
        }
        let rights = CapabilityRights::READ | CapabilityRights::ACCESS | CapabilityRights::SPAWN;
        assert!(rights.contains(CapabilityRights::READ));
        assert!(rights.contains(CapabilityRights::ACCESS));
        assert!(rights.contains(CapabilityRights::SPAWN));
        assert!(!rights.contains(CapabilityRights::WRITE));
        assert_eq!(CapabilityRights::LEGACY_ALL.bits(), 0x01FF);
        assert_eq!(CapabilityRights::CURRENT_ALL.bits(), 0x1FFF);
        assert_eq!(
            CapabilityRights::try_from_bits(0x2000),
            Err(CapabilityRightsError::UnknownBits)
        );
        assert_eq!(
            CapabilityRights::try_from_bits(0xFFFF),
            Err(CapabilityRightsError::UnknownBits)
        );
        assert_eq!(core::mem::size_of::<CapabilityRights>(), 2);
        assert_eq!(SYSCALL_BLOCK_MIN_SIZE, 56);
    }

    #[test]
    fn handshake_accepts_minor_changes() {
        assert!(
            AbiHandshake {
                major: ABI_MAJOR,
                minor: 99
            }
            .compatible()
        );
        assert!(!AbiHandshake { major: 1, minor: 0 }.compatible());
        assert!(
            AbiHandshake {
                major: 2,
                minor: 42
            }
            .compatible()
        );
    }

    #[test]
    fn key_event_layout_round_trips() {
        let word = input::pack(0x1E, Some('a'));
        assert_eq!(input::scancode(word), 0x1E);
        assert_eq!(input::character(word), Some('a'));
        // Steuertasten tragen kein Zeichen: der Scancode bleibt lesbar.
        let enter = input::pack(0x1C, None);
        assert_eq!(input::scancode(enter), 0x1C);
        assert_eq!(input::character(enter), None);
        // 0 heisst "nichts anliegend", weil Scancode 0 nicht vorkommt.
        assert_eq!(input::scancode(0), 0);
    }

    #[test]
    fn console_opcodes_are_distinct_and_bounded() {
        assert_ne!(CONSOLE_OP_CLEAR, CONSOLE_OP_WRITE);
        assert_eq!(CONSOLE_OP_CLEAR, 0);
        assert_eq!(CONSOLE_OP_WRITE, 1);
    }

    #[test]
    fn console_syscall_keeps_its_number() {
        // 0x0050 ist im Vertrag vergeben; eine stille Umnummerierung wuerde
        // jedes Programm brechen, das die Konsole benutzt.
        assert_eq!(Syscall::Console.id(), 0x0050);
    }
}
