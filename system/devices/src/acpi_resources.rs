//! Parse ACPI resource templates returned by an AML interpreter.
//!
//! This module deliberately does not parse AML bytecode. Callers must pass the
//! evaluated byte buffer returned by a PCI root bridge's _CRS method.
//! Supported descriptors are the standard Word/DWord/QWord and Extended
//! address-space descriptors, Memory24/Memory32/FixedMemory32, and IO/FixedIO.
//! Unknown descriptors are skipped according to their encoded length.
//!
//! Address-space translation offsets are preserved and applied with checked
//! arithmetic. The parser is a validation boundary only: it does not reserve
//! resources, map MMIO, or grant device capabilities.

use alloc::vec::Vec;

/// Resource address-space kind encoded by ACPI address descriptors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// System memory aperture.
    Memory,
    /// System I/O port aperture.
    Io,
    /// PCI bus-number range.
    BusNumber,
}

/// A validated resource aperture with inclusive minimum and maximum bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceRange {
    /// Address-space kind.
    pub kind: ResourceKind,
    /// Firmware-provided minimum address before translation.
    pub minimum: u64,
    /// Firmware-provided maximum address before translation (inclusive).
    pub maximum: u64,
    /// ACPI address translation offset.
    pub translation_offset: u64,
    /// Number of bytes or bus numbers in the range.
    pub length: u64,
    /// Raw General Flags from an address-space descriptor; absent on legacy descriptors.
    pub general_flags: Option<u8>,
    /// Raw Type-Specific Flags from an address-space descriptor; absent on legacy descriptors.
    pub type_specific_flags: Option<u8>,
    /// Explicit ResourceProducer classification where the descriptor format defines it.
    /// `None` means the wire format does not provide an unambiguous producer bit.
    pub producer: Option<bool>,
    /// Extended-descriptor Type-Specific Attributes (_ATT), when present.
    pub type_specific_attributes: Option<u64>,
}

impl ResourceRange {
    /// First address after applying the ACPI translation offset.
    pub fn translated_start(self) -> Result<u64, ResourceError> {
        self.minimum
            .checked_add(self.translation_offset)
            .ok_or(ResourceError::AddressOverflow)
    }

    /// Last address after applying the ACPI translation offset (inclusive).
    pub fn translated_end(self) -> Result<u64, ResourceError> {
        if self.length == 0 {
            return Err(ResourceError::InvalidRange);
        }
        self.translated_start()?
            .checked_add(self.length - 1)
            .ok_or(ResourceError::AddressOverflow)
    }
}

/// Failure while validating an ACPI resource template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceError {
    /// Descriptor header or payload is truncated.
    Truncated,
    /// A known descriptor has an unexpected payload length.
    InvalidDescriptorLength,
    /// Address-space identifier is not supported by this resource contract.
    UnsupportedAddressSpace(u8),
    /// Minimum, maximum, or length describes an impossible range.
    InvalidRange,
    /// The resource template has no EndTag descriptor.
    MissingEndTag,
    /// A non-zero EndTag checksum does not validate the complete template.
    InvalidChecksum,
    /// Bytes follow EndTag other than its optional checksum byte.
    TrailingData,
    /// Address arithmetic overflowed.
    AddressOverflow,
}

/// Parse an evaluated ACPI resource template.
///
/// The input is the byte array returned by AML evaluation of _CRS, not an
/// AML table or raw DSDT/SSDT byte stream.
pub fn parse_resource_template(bytes: &[u8]) -> Result<Vec<ResourceRange>, ResourceError> {
    let mut ranges = Vec::new();
    let mut offset = 0usize;

    while offset < bytes.len() {
        let tag = bytes[offset];
        offset += 1;

        if tag & 0x80 == 0 {
            let item_type = (tag >> 3) & 0x0f;
            let length = usize::from(tag & 0x07);
            let end = offset
                .checked_add(length)
                .ok_or(ResourceError::AddressOverflow)?;
            let payload = bytes.get(offset..end).ok_or(ResourceError::Truncated)?;
            offset = end;

            if item_type == 0x0f {
                if length != 1 {
                    return Err(ResourceError::InvalidDescriptorLength);
                }
                if offset != bytes.len() {
                    return Err(ResourceError::TrailingData);
                }
                let checksum = bytes[offset - 1];
                if checksum != 0
                    && bytes[..offset]
                        .iter()
                        .fold(0u8, |sum, byte| sum.wrapping_add(*byte))
                        != 0
                {
                    return Err(ResourceError::InvalidChecksum);
                }
                return Ok(ranges);
            }

            match item_type {
                // IO Port Descriptor (small item type 8).
                0x08 => {
                    require_len(payload, 7)?;
                    let minimum = read_u16(payload, 1)?;
                    let maximum = read_u16(payload, 3)?;
                    let length = u64::from(payload[6]);
                    push_range(
                        &mut ranges,
                        ResourceKind::Io,
                        u64::from(minimum),
                        u64::from(maximum),
                        0,
                        length,
                    )?;
                }
                // Fixed IO Port Descriptor (small item type 9).
                0x09 => {
                    require_len(payload, 3)?;
                    let base = u64::from(read_u16(payload, 0)?);
                    let length = u64::from(payload[2]);
                    let maximum = base
                        .checked_add(length.saturating_sub(1))
                        .ok_or(ResourceError::AddressOverflow)?;
                    push_range(&mut ranges, ResourceKind::Io, base, maximum, 0, length)?;
                }
                _ => {}
            }
        } else {
            if offset + 2 > bytes.len() {
                return Err(ResourceError::Truncated);
            }
            let item_type = tag & 0x7f;
            let length = usize::from(u16::from_le_bytes([bytes[offset], bytes[offset + 1]]));
            offset += 2;
            let end = offset
                .checked_add(length)
                .ok_or(ResourceError::AddressOverflow)?;
            let payload = bytes.get(offset..end).ok_or(ResourceError::Truncated)?;
            offset = end;

            match item_type {
                // Memory24: flags, minimum, maximum, alignment, length.
                0x01 => {
                    require_len(payload, 9)?;
                    let minimum = u64::from(read_u16(payload, 1)?);
                    let maximum = u64::from(read_u16(payload, 3)?);
                    let length = u64::from(read_u16(payload, 7)?);
                    push_range(
                        &mut ranges,
                        ResourceKind::Memory,
                        minimum,
                        maximum,
                        0,
                        length,
                    )?;
                }
                // Memory32: flags, minimum, maximum, alignment, length.
                0x05 => {
                    require_len(payload, 17)?;
                    let minimum = u64::from(read_u32(payload, 1)?);
                    let maximum = u64::from(read_u32(payload, 5)?);
                    let length = u64::from(read_u32(payload, 13)?);
                    push_range(
                        &mut ranges,
                        ResourceKind::Memory,
                        minimum,
                        maximum,
                        0,
                        length,
                    )?;
                }
                // FixedMemory32: information, base, length.
                0x06 => {
                    require_len(payload, 9)?;
                    let base = u64::from(read_u32(payload, 1)?);
                    let length = u64::from(read_u32(payload, 5)?);
                    let maximum = base
                        .checked_add(length.saturating_sub(1))
                        .ok_or(ResourceError::AddressOverflow)?;
                    push_range(&mut ranges, ResourceKind::Memory, base, maximum, 0, length)?;
                }
                // Word/DWord/QWord Address Space descriptors.
                0x08 => parse_address_descriptor(payload, 2, &mut ranges)?,
                0x07 => parse_address_descriptor(payload, 4, &mut ranges)?,
                0x0a => parse_address_descriptor(payload, 8, &mut ranges)?,
                // Extended Address Space descriptor carries an explicit producer/consumer bit.
                0x0b => parse_extended_address_descriptor(payload, &mut ranges)?,
                _ => {}
            }
        }
    }

    Err(ResourceError::MissingEndTag)
}

fn parse_address_descriptor(
    payload: &[u8],
    width: usize,
    ranges: &mut Vec<ResourceRange>,
) -> Result<(), ResourceError> {
    let expected = 3 + width * 5;
    require_len(payload, expected)?;
    let address_space = payload[0];
    let kind = match address_space {
        0 => ResourceKind::Memory,
        1 => ResourceKind::Io,
        2 => ResourceKind::BusNumber,
        other => return Err(ResourceError::UnsupportedAddressSpace(other)),
    };
    let general_flags = payload[1];
    if general_flags & 0xf0 != 0 {
        return Err(ResourceError::InvalidDescriptorLength);
    }
    let type_specific_flags = payload[2];
    // ACPI 6.6 defines bit 0 as ignored for Word/DWord/QWord descriptors.
    // Do not infer ResourceProducer from it; only the Extended descriptor below
    // carries an explicit producer/consumer classification.
    let minimum = read_width(payload, 3 + width, width)?;
    let maximum = read_width(payload, 3 + width * 2, width)?;
    let translation_offset = read_width(payload, 3 + width * 3, width)?;
    let length = read_width(payload, 3 + width * 4, width)?;
    push_range_with_flags(
        ranges,
        kind,
        minimum,
        maximum,
        translation_offset,
        length,
        ResourceRangeFlags {
            general_flags: Some(general_flags),
            type_specific_flags: Some(type_specific_flags),
            ..ResourceRangeFlags::default()
        },
    )
}

fn parse_extended_address_descriptor(
    payload: &[u8],
    ranges: &mut Vec<ResourceRange>,
) -> Result<(), ResourceError> {
    // Resource type, general flags, type flags, revision, reserved, then five
    // 64-bit address fields and the 64-bit type-specific attribute field.
    require_len(payload, 53)?;
    let kind = match payload[0] {
        0 => ResourceKind::Memory,
        1 => ResourceKind::Io,
        2 => ResourceKind::BusNumber,
        other => return Err(ResourceError::UnsupportedAddressSpace(other)),
    };
    if payload[3] != 1 || payload[4] != 0 {
        return Err(ResourceError::InvalidDescriptorLength);
    }
    let general_flags = payload[1];
    if general_flags & 0xf0 != 0 {
        return Err(ResourceError::InvalidDescriptorLength);
    }
    let minimum = read_width(payload, 13, 8)?;
    let maximum = read_width(payload, 21, 8)?;
    let translation_offset = read_width(payload, 29, 8)?;
    let length = read_width(payload, 37, 8)?;
    let type_specific_attributes = read_width(payload, 45, 8)?;
    push_range_with_flags(
        ranges,
        kind,
        minimum,
        maximum,
        translation_offset,
        length,
        ResourceRangeFlags {
            general_flags: Some(general_flags),
            type_specific_flags: Some(payload[2]),
            producer: Some(general_flags & 1 == 0),
            type_specific_attributes: Some(type_specific_attributes),
        },
    )
}

fn push_range(
    ranges: &mut Vec<ResourceRange>,
    kind: ResourceKind,
    minimum: u64,
    maximum: u64,
    translation_offset: u64,
    length: u64,
) -> Result<(), ResourceError> {
    push_range_with_flags(
        ranges,
        kind,
        minimum,
        maximum,
        translation_offset,
        length,
        ResourceRangeFlags::default(),
    )
}

#[derive(Default)]
struct ResourceRangeFlags {
    general_flags: Option<u8>,
    type_specific_flags: Option<u8>,
    producer: Option<bool>,
    type_specific_attributes: Option<u64>,
}

fn push_range_with_flags(
    ranges: &mut Vec<ResourceRange>,
    kind: ResourceKind,
    minimum: u64,
    maximum: u64,
    translation_offset: u64,
    length: u64,
    flags: ResourceRangeFlags,
) -> Result<(), ResourceError> {
    if length == 0 || maximum < minimum {
        return Err(ResourceError::InvalidRange);
    }
    let last = minimum
        .checked_add(length - 1)
        .ok_or(ResourceError::AddressOverflow)?;
    if last > maximum {
        return Err(ResourceError::InvalidRange);
    }
    let range = ResourceRange {
        kind,
        minimum,
        maximum,
        translation_offset,
        length,
        general_flags: flags.general_flags,
        type_specific_flags: flags.type_specific_flags,
        producer: flags.producer,
        type_specific_attributes: flags.type_specific_attributes,
    };
    // Validate the translated aperture now, not later during MMIO mapping.
    range.translated_end()?;
    ranges.push(range);
    Ok(())
}

fn require_len(payload: &[u8], expected: usize) -> Result<(), ResourceError> {
    if payload.len() == expected {
        Ok(())
    } else {
        Err(ResourceError::InvalidDescriptorLength)
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, ResourceError> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or(ResourceError::Truncated)?;
    Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, ResourceError> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or(ResourceError::Truncated)?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn read_width(bytes: &[u8], offset: usize, width: usize) -> Result<u64, ResourceError> {
    match width {
        2 => Ok(u64::from(read_u16(bytes, offset)?)),
        4 => Ok(u64::from(read_u32(bytes, offset)?)),
        8 => {
            let value = bytes
                .get(offset..offset + 8)
                .ok_or(ResourceError::Truncated)?;
            Ok(u64::from_le_bytes([
                value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7],
            ]))
        }
        _ => Err(ResourceError::InvalidDescriptorLength),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end_tag() -> [u8; 2] {
        [0x79, 0]
    }

    #[test]
    fn parses_qword_memory_aperture_and_translation() {
        let mut bytes = alloc::vec![0x8a, 43, 0];
        bytes.extend_from_slice(&[0, 0, 0]);
        for value in [0u64, 0x1_0000_0000, 0x1_0fff_ffff, 0x1000, 0x1000] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&end_tag());
        let ranges = parse_resource_template(&bytes).unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].kind, ResourceKind::Memory);
        assert_eq!(ranges[0].minimum, 0x1_0000_0000);
        assert_eq!(ranges[0].translation_offset, 0x1000);
        assert_eq!(ranges[0].general_flags, Some(0));
        assert_eq!(ranges[0].type_specific_flags, Some(0));
        assert_eq!(ranges[0].producer, None);
        assert_eq!(ranges[0].type_specific_attributes, None);
        assert_eq!(ranges[0].translated_start(), Ok(0x1_0000_1000));
        assert_eq!(ranges[0].translated_end(), Ok(0x1_0000_1fff));
    }

    #[test]
    fn parses_io_address_space() {
        let mut bytes = alloc::vec![0x88, 13, 0];
        bytes.extend_from_slice(&[1, 0, 0]);
        // Address descriptor order: granularity, minimum, maximum, translation, length.
        for value in [0, 0x100u16, 0x1ff, 0, 0x100] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&end_tag());
        let ranges = parse_resource_template(&bytes).unwrap();
        assert_eq!(ranges[0].kind, ResourceKind::Io);
        assert_eq!(ranges[0].translated_end(), Ok(0x1ff));
    }

    fn extended_memory_descriptor(general_flags: u8) -> Vec<u8> {
        let mut bytes = alloc::vec![0x8b, 53, 0];
        let mut payload = alloc::vec![0u8; 53];
        payload[0] = 0; // System memory
        payload[1] = general_flags;
        payload[3] = 1; // Extended descriptor revision
        payload[13..21].copy_from_slice(&0x8000_0000u64.to_le_bytes());
        payload[21..29].copy_from_slice(&0x80ff_ffffu64.to_le_bytes());
        payload[29..37].copy_from_slice(&0u64.to_le_bytes());
        payload[37..45].copy_from_slice(&0x0100_0000u64.to_le_bytes());
        bytes.extend_from_slice(&payload);
        bytes.extend_from_slice(&end_tag());
        bytes
    }

    #[test]
    fn extended_address_descriptor_preserves_explicit_producer_flags() {
        let producer = parse_resource_template(&extended_memory_descriptor(0)).unwrap();
        assert_eq!(producer.len(), 1);
        assert_eq!(producer[0].producer, Some(true));
        assert_eq!(producer[0].general_flags, Some(0));
        assert_eq!(producer[0].type_specific_flags, Some(0));
        assert_eq!(producer[0].type_specific_attributes, Some(0));
        assert_eq!(producer[0].translated_start(), Ok(0x8000_0000));
        assert_eq!(producer[0].translated_end(), Ok(0x80ff_ffff));

        let consumer = parse_resource_template(&extended_memory_descriptor(1)).unwrap();
        assert_eq!(consumer[0].producer, Some(false));
    }

    #[test]
    fn extended_address_descriptor_rejects_reserved_general_flags() {
        assert_eq!(
            parse_resource_template(&extended_memory_descriptor(0x10)),
            Err(ResourceError::InvalidDescriptorLength)
        );
    }

    #[test]
    fn qword_general_flag_bit_zero_is_not_misclassified_as_producer() {
        let mut bytes = alloc::vec![0x8a, 43, 0];
        bytes.extend_from_slice(&[0, 1, 0]);
        for value in [0u64, 0x1000, 0x1fff, 0, 0x1000] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&end_tag());
        let ranges = parse_resource_template(&bytes).unwrap();
        assert_eq!(ranges[0].general_flags, Some(1));
        assert_eq!(ranges[0].producer, None);
    }

    #[test]
    fn rejects_range_whose_length_exceeds_maximum() {
        let mut bytes = alloc::vec![0x88, 13, 0];
        bytes.extend_from_slice(&[0, 0, 0]);
        for value in [0x100u16, 0x10f, 0, 0x10, 0x20] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&end_tag());
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::InvalidRange)
        );
    }

    #[test]
    fn rejects_translation_overflow() {
        let mut bytes = alloc::vec![0x8a, 43, 0];
        bytes.extend_from_slice(&[0, 0, 0]);
        for value in [u64::MAX - 0xfff, u64::MAX, u64::MAX, 0x1000, 0x1000] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&end_tag());
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::AddressOverflow)
        );
    }

    #[test]
    fn rejects_missing_end_tag() {
        let bytes = [0u8];
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::MissingEndTag)
        );
    }

    #[test]
    fn rejects_invalid_nonzero_end_tag_checksum() {
        let bytes = [0x79, 1];
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::InvalidChecksum)
        );
    }

    #[test]
    fn rejects_trailing_bytes_after_end_tag() {
        let bytes = [0x79, 0, 0];
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::TrailingData)
        );
    }

    #[test]
    fn rejects_truncated_large_descriptor() {
        let bytes = [0x8a, 43, 0, 0];
        assert_eq!(
            parse_resource_template(&bytes),
            Err(ResourceError::Truncated)
        );
    }
}
