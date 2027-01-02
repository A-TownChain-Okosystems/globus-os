//! Protective GPT parser for persistent-disk discovery.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Kopf der GPT, auf die pruefbaren Felder reduziert.
pub struct GptHeader {
    /// Erste nutzbare LBA.
    pub first_usable_lba: u64,
    /// Letzte nutzbare LBA.
    pub last_usable_lba: u64,
    /// LBA, an der die Partitionstabelle beginnt.
    pub partition_entry_lba: u64,
    /// Anzahl moeglicher Partitionseintraege.
    pub partition_count: u32,
    /// Groesse eines Eintrags in Byte.
    pub partition_size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Fehler beim Auswerten des GPT.
pub enum GptError {
    /// Der Sektor ist kuerzer als ein GPT-Kopf.
    TooSmall,
    /// Die Signatur ist nicht "EFI PART".
    BadSignature,
    /// Die Kopfgroesse passt nicht zur Version.
    BadHeaderSize,
    /// Die CRC-Pruefsumme passt nicht.
    BadCrc,
    /// Der nutzbare Bereich ist ungueltig.
    InvalidRange,
    /// Die Partitionstabelle ist ungueltig.
    InvalidEntries,
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ ((crc & 1).wrapping_mul(0xedb8_8320));
        }
    }
    !crc
}

fn read_u32(sector: &[u8], start: usize) -> u32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&sector[start..start + 4]);
    u32::from_le_bytes(bytes)
}

fn read_u64(sector: &[u8], start: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&sector[start..start + 8]);
    u64::from_le_bytes(bytes)
}

/// Liest und prueft den GPT-Kopf aus einem Sektor.
///
/// GPT-Header-Feldoffsets sind relativ zum Beginn des Headers:
/// FirstUsableLBA = 40, LastUsableLBA = 48. Die folgenden Felder beginnen
/// bei 72 (PartitionEntryLBA), 80 (NumberOfPartitionEntries) und 84
/// (SizeOfPartitionEntry). Die LBA-Felder duerfen nicht um acht Byte
/// verschoben gelesen werden.
pub fn parse_header(sector: &[u8]) -> Result<GptHeader, GptError> {
    if sector.len() < 92 {
        return Err(GptError::TooSmall);
    }
    if &sector[0..8] != b"EFI PART" {
        return Err(GptError::BadSignature);
    }
    let size = read_u32(sector, 12);
    if !(92..=512).contains(&size) || size as usize > sector.len() {
        return Err(GptError::BadHeaderSize);
    }
    let stored = read_u32(sector, 16);
    let mut h = sector[..size as usize].to_vec();
    h[16..20].fill(0);
    if crc32(&h) != stored {
        return Err(GptError::BadCrc);
    }

    // UEFI GPT 2.10, Table 5.3: FirstUsableLBA @ 0x28 and
    // LastUsableLBA @ 0x30. The previous +8-byte offsets read the
    // LastUsableLBA and PartitionEntryLBA as the usable range.
    let first = read_u64(sector, 40);
    let last = read_u64(sector, 48);
    let entries = read_u32(sector, 80);
    let entry_size = read_u32(sector, 84);
    if first > last
        || entries == 0
        || !(128..=4096).contains(&entry_size)
        || !entry_size.is_multiple_of(8)
    {
        return Err(GptError::InvalidRange);
    }
    Ok(GptHeader {
        first_usable_lba: first,
        last_usable_lba: last,
        partition_entry_lba: read_u64(sector, 72),
        partition_count: entries,
        partition_size: entry_size,
    })
}

#[cfg(test)]
mod tests {
    use super::{crc32, parse_header, GptError};

    fn valid_header() -> [u8; 512] {
        let mut sector = [0u8; 512];
        sector[0..8].copy_from_slice(b"EFI PART");
        sector[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        sector[12..16].copy_from_slice(&92u32.to_le_bytes());
        sector[24..32].copy_from_slice(&1u64.to_le_bytes());
        sector[32..40].copy_from_slice(&9999u64.to_le_bytes());
        sector[40..48].copy_from_slice(&34u64.to_le_bytes());
        sector[48..56].copy_from_slice(&9900u64.to_le_bytes());
        // Sentinels make the old, shifted offsets fail deterministically.
        sector[56..64].copy_from_slice(&0xfeed_face_cafe_beefu64.to_le_bytes());
        sector[72..80].copy_from_slice(&2u64.to_le_bytes());
        sector[80..84].copy_from_slice(&128u32.to_le_bytes());
        sector[84..88].copy_from_slice(&128u32.to_le_bytes());
        sector[88..92].copy_from_slice(&0u32.to_le_bytes());
        let checksum = crc32(&sector[..92]);
        sector[16..20].copy_from_slice(&checksum.to_le_bytes());
        sector
    }

    #[test]
    fn reads_usable_lba_fields_at_uefi_offsets() {
        let header = parse_header(&valid_header()).expect("valid GPT header");
        assert_eq!(header.first_usable_lba, 34);
        assert_eq!(header.last_usable_lba, 9900);
        assert_eq!(header.partition_entry_lba, 2);
        assert_eq!(header.partition_count, 128);
        assert_eq!(header.partition_size, 128);
    }

    #[test]
    fn rejects_inverted_usable_lba_range() {
        let mut sector = valid_header();
        sector[40..48].copy_from_slice(&9901u64.to_le_bytes());
        sector[48..56].copy_from_slice(&9900u64.to_le_bytes());
        sector[16..20].fill(0);
        let checksum = crc32(&sector[..92]);
        sector[16..20].copy_from_slice(&checksum.to_le_bytes());
        assert_eq!(parse_header(&sector), Err(GptError::InvalidRange));
    }

    #[test]
    fn rejects_corrupted_header_crc() {
        let mut sector = valid_header();
        sector[40] ^= 1;
        assert_eq!(parse_header(&sector), Err(GptError::BadCrc));
    }
}
