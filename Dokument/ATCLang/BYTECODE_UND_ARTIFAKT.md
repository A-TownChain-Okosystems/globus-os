# ATCLang – Bytecode- und Artefaktformat

> Status: ATCB v1 FROZEN / ARTIFACT CONTRACT OPEN  
> Normative Bytecode-SSOT: ATC-BC-001 v1.0.0-FROZEN

## 1. ATCB v1 – Containergeometrie
| Feld | Größe | Kodierung |
|---|---:|---|
| Magic | 4 Byte | ASCII ATCB |
| Formatversion | 2 Byte | u16 Big-Endian, aktuell 1 |
| Instruction Count | 4 Byte | u32 Big-Endian |
| Instructions | variabel | Opcode-spezifisch, Big-Endian |

Alle Mehrbytefelder und Operanden sind Big-Endian. Der Container enthält keine Checksum; Integrität liegt laut ATC-BC-001 in der separaten Artefaktschicht über SHA-256.

## 2. Eingefrorener Opcode-Katalog
ATC-BC-001 definiert 19 Opcodes: 0x01 ConstI64; 0x02 LoadLocal; 0x03 StoreLocal; 0x10 Add; 0x11 Sub; 0x12 Mul; 0x13 Div; 0x14 Neg; 0x15 Eq; 0x16 Ne; 0x17 Lt; 0x18 Gt; 0x19 Le; 0x1A Ge; 0x20 Call (function:u16, argc:u16); 0x21 Return; 0x30 Jump (i16); 0x31 JumpIfFalse (i16); 0x40 Pop.

Unbekannte Opcodes, falsche Version, Truncation, Count-Überlauf und trailing Bytes müssen fail-closed abgelehnt werden.

## 3. Legacy-Encoding
Die Implementierung enthält einen als LEGACY / NON-CANONICAL markierten Little-Endian-Encoder. Ausschließlich encode_canonical() ist der normative ATCB-v1-Pfad. Tests müssen sicherstellen, dass Legacy-Encoding nicht als kanonisches Releaseformat verwendet wird.

## 4. Artefaktgrenze
ATCB ist Bytecode, nicht das vollständige Deployment-Artefakt. ABI, Sprach-/Compiler-Version, Zielprofil, Capability-Set, Metadaten, Code-Hash, Artefakt-Hash und Signatur gehören in eine separat spezifizierte Artefaktschicht. Die ATCLang-Artefaktspezifikation ist Draft. ATCA-Geometrie und die im Ökosystem referenzierte ATCE/0x02-Hülle müssen normativ abgeglichen werden. Dieses Dokument entscheidet den Konflikt nicht.

## 5. Verifier-Vertrag
Die aktuelle G3-Baseline umfasst Containerprüfung und strukturelle Prüfungen wie Stack-Underflow, Local-/Function-Indizes, Sprungziele, Return-Konsistenz und konstante Division durch Null. Typ-, Ressourcen-, ABI-, Storage- und Capability-Verifikation sind damit nicht automatisch geschlossen.

## 6. Versionierung
ATCB v1 darf nicht stillschweigend neu interpretiert werden. Breaking Changes benötigen neue Formatversion, Kompatibilitätsregeln, Golden Vectors und koordinierte Freigabe von Compiler, VM und Toolchain.
