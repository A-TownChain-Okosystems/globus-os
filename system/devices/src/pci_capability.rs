//! Conventional PCI capability-list parsing.
//!
//! Discovery only: this module never enables or configures a capability.
//! PCIe Extended Capabilities (0x100..=0xFFF) are a separate list.

use crate::pci::{PciAddress, PciConfigAccess, PciError};
use alloc::vec::Vec;

/// PCI Status-register bit indicating that a conventional capability list exists.
pub const PCI_STATUS_CAPABILITIES_LIST: u32 = 1 << 20;
/// First legal offset for a conventional PCI capability header.
pub const PCI_CAPABILITY_MIN_OFFSET: u8 = 0x40;
/// Last legal DWORD-aligned offset for a conventional PCI capability header.
pub const PCI_CAPABILITY_MAX_OFFSET: u8 = 0xFC;
/// Maximum number of distinct conventional capability headers.
pub const MAX_PCI_CAPABILITIES: usize = 48;

/// Well-known conventional PCI capability identifiers.
pub mod id {
    /// Power Management Interface capability.
    pub const POWER_MANAGEMENT: u8 = 0x01;
    /// Message Signaled Interrupts capability.
    pub const MSI: u8 = 0x05;
    /// PCI Express capability.
    pub const PCI_EXPRESS: u8 = 0x10;
    /// MSI-X capability.
    pub const MSIX: u8 = 0x11;
    /// Advanced Features capability.
    pub const ADVANCED_FEATURES: u8 = 0x13;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// One discovered conventional PCI capability header.
pub struct PciCapability {
    /// Byte offset of the capability header in configuration space.
    pub offset: u8,
    /// Capability identifier from the first header byte.
    pub id: u8,
    /// Next capability offset, or None when this is the final entry.
    pub next_offset: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Failure while traversing a conventional PCI capability list.
pub enum PciCapabilityError {
    /// The configuration-space backend rejected a read.
    ConfigAccessFailed,
    /// The function uses a header type without a supported capability pointer.
    UnsupportedHeaderType,
    /// The Status register advertises a list but its pointer is zero.
    NullPointerWithListFlag,
    /// A non-zero pointer is outside the conventional capability area.
    PointerOutOfRange,
    /// A capability pointer is not DWORD aligned.
    MisalignedPointer,
    /// Capability ID zero is reserved.
    InvalidCapabilityId,
    /// The linked list contains a cycle.
    CycleDetected,
    /// The list exceeds the possible conventional capability header slots.
    TooManyCapabilities,
}

impl From<PciError> for PciCapabilityError {
    fn from(_: PciError) -> Self {
        Self::ConfigAccessFailed
    }
}

fn capability_pointer_register(header_type: u8) -> Result<u16, PciCapabilityError> {
    match header_type & 0x7F {
        0x00 | 0x01 => Ok(0x34),
        0x02 => Ok(0x14),
        _ => Err(PciCapabilityError::UnsupportedHeaderType),
    }
}

fn validate_pointer(pointer: u8) -> Result<(), PciCapabilityError> {
    if pointer & 0x03 != 0 {
        return Err(PciCapabilityError::MisalignedPointer);
    }
    if !(PCI_CAPABILITY_MIN_OFFSET..=PCI_CAPABILITY_MAX_OFFSET).contains(&pointer) {
        return Err(PciCapabilityError::PointerOutOfRange);
    }
    Ok(())
}

/// Parse conventional PCI capabilities in hardware list order.
///
/// Checks the Status register's Capabilities List bit, follows at most 48
/// DWORD-aligned headers in 0x40..=0xFC, and rejects malformed pointers,
/// reserved ID zero, cycles, and config-space read failures. Unknown
/// non-zero IDs are preserved for forward compatibility.
///
/// This function is read-only. It never enables MSI/MSI-X or writes config
/// space. PCIe Extended Capabilities are deliberately outside this parser.
pub fn parse_capabilities(
    config: &impl PciConfigAccess,
    address: PciAddress,
) -> Result<Vec<PciCapability>, PciCapabilityError> {
    let status_and_command = config.read_u32(address, 0x04)?;
    if status_and_command & PCI_STATUS_CAPABILITIES_LIST == 0 {
        return Ok(Vec::new());
    }

    let header = config.read_u32(address, 0x0C)?;
    let header_type = ((header >> 16) & 0xFF) as u8;
    let pointer_register = capability_pointer_register(header_type)?;
    let pointer_word = config.read_u32(address, pointer_register)?;
    let mut pointer = (pointer_word & 0xFF) as u8;
    if pointer == 0 {
        return Err(PciCapabilityError::NullPointerWithListFlag);
    }

    let mut visited = 0u64;
    let mut capabilities = Vec::new();
    while pointer != 0 {
        validate_pointer(pointer)?;
        let bit = 1u64 << (u32::from(pointer) / 4);
        if visited & bit != 0 {
            return Err(PciCapabilityError::CycleDetected);
        }
        visited |= bit;

        if capabilities.len() == MAX_PCI_CAPABILITIES {
            return Err(PciCapabilityError::TooManyCapabilities);
        }

        let header = config.read_u32(address, u16::from(pointer))?;
        let capability_id = (header & 0xFF) as u8;
        if capability_id == 0 {
            return Err(PciCapabilityError::InvalidCapabilityId);
        }
        let next = ((header >> 8) & 0xFF) as u8;
        capabilities.push(PciCapability {
            offset: pointer,
            id: capability_id,
            next_offset: (next != 0).then_some(next),
        });
        pointer = next;
    }
    Ok(capabilities)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeConfig {
        words: [u32; 1024],
        fail_offset: Option<u16>,
    }

    impl FakeConfig {
        fn new() -> Self {
            Self {
                words: [0; 1024],
                fail_offset: None,
            }
        }

        fn set_word(&mut self, offset: u16, value: u32) {
            self.words[usize::from(offset / 4)] = value;
        }

        fn set_header_type(&mut self, header_type: u8) {
            self.set_word(0x0C, u32::from(header_type) << 16);
        }

        fn set_list_present(&mut self, present: bool) {
            let status = if present {
                PCI_STATUS_CAPABILITIES_LIST
            } else {
                0
            };
            self.set_word(0x04, status);
        }

        fn set_pointer(&mut self, register: u16, pointer: u8) {
            self.set_word(register, u32::from(pointer));
        }

        fn set_capability(&mut self, offset: u8, capability_id: u8, next: u8) {
            let header = u32::from(capability_id) | (u32::from(next) << 8);
            self.set_word(u16::from(offset), header);
        }
    }

    impl PciConfigAccess for FakeConfig {
        fn read_u32(&self, _: PciAddress, offset: u16) -> Result<u32, PciError> {
            if self.fail_offset == Some(offset) || offset & 3 != 0 || offset >= 4096 {
                return Err(PciError::ConfigAccessFailed);
            }
            Ok(self.words[usize::from(offset / 4)])
        }

        fn write_u32(&self, _: PciAddress, _: u16, _: u32) -> Result<(), PciError> {
            Ok(())
        }
    }

    fn address() -> PciAddress {
        PciAddress::new(0, 0, 1, 0)
    }

    #[test]
    fn absent_status_bit_means_no_capability_list() {
        let mut config = FakeConfig::new();
        config.set_header_type(0);
        config.set_pointer(0x34, 0x40);
        assert_eq!(parse_capabilities(&config, address()), Ok(Vec::new()));
    }

    #[test]
    fn parses_multiple_capabilities_in_linked_list_order() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0x80);
        config.set_pointer(0x34, 0x40);
        config.set_capability(0x40, id::POWER_MANAGEMENT, 0x48);
        config.set_capability(0x48, id::MSI, 0x60);
        config.set_capability(0x60, id::MSIX, 0);

        assert_eq!(
            parse_capabilities(&config, address()),
            Ok(alloc::vec![
                PciCapability {
                    offset: 0x40,
                    id: id::POWER_MANAGEMENT,
                    next_offset: Some(0x48),
                },
                PciCapability {
                    offset: 0x48,
                    id: id::MSI,
                    next_offset: Some(0x60),
                },
                PciCapability {
                    offset: 0x60,
                    id: id::MSIX,
                    next_offset: None,
                },
            ])
        );
    }

    #[test]
    fn uses_cardbus_pointer_register_for_header_type_two() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0x02);
        config.set_pointer(0x14, 0x40);
        config.set_capability(0x40, id::ADVANCED_FEATURES, 0);

        assert_eq!(
            parse_capabilities(&config, address()),
            Ok(alloc::vec![PciCapability {
                offset: 0x40,
                id: id::ADVANCED_FEATURES,
                next_offset: None,
            }])
        );
    }

    #[test]
    fn rejects_zero_pointer_when_status_advertises_list() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::NullPointerWithListFlag)
        );
    }

    #[test]
    fn rejects_unsupported_header_type() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0x03);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::UnsupportedHeaderType)
        );
    }

    #[test]
    fn rejects_unaligned_pointer() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x42);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::MisalignedPointer)
        );
    }

    #[test]
    fn rejects_pointer_below_conventional_capability_area() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x3C);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::PointerOutOfRange)
        );
    }

    #[test]
    fn accepts_highest_legal_header_offset() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0xFC);
        config.set_capability(0xFC, id::MSI, 0);
        assert_eq!(
            parse_capabilities(&config, address()).unwrap()[0].offset,
            0xFC
        );
    }

    #[test]
    fn detects_cycles_without_revisiting_a_capability() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x40);
        config.set_capability(0x40, id::MSI, 0x48);
        config.set_capability(0x48, id::MSIX, 0x40);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::CycleDetected)
        );
    }

    #[test]
    fn rejects_malformed_next_pointer() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x40);
        config.set_capability(0x40, id::MSI, 0x42);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::MisalignedPointer)
        );
    }

    #[test]
    fn rejects_reserved_zero_capability_id() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x40);
        config.set_capability(0x40, 0, 0);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::InvalidCapabilityId)
        );
    }

    #[test]
    fn propagates_config_space_read_failures() {
        let mut config = FakeConfig::new();
        config.set_list_present(true);
        config.set_header_type(0);
        config.set_pointer(0x34, 0x40);
        config.fail_offset = Some(0x40);
        assert_eq!(
            parse_capabilities(&config, address()),
            Err(PciCapabilityError::ConfigAccessFailed)
        );
    }
}
