//! Durchgehender Pfad ohne Hardware: Konfigurationsraum -> BAR-Groesse ->
//! Reservierung.
//!
//! Der Test schliesst die Luecke, die zwischen den bestehenden Teilen lag:
//! [`PciResourceManager`] kann nur reservieren, was eine [`PciBar`] beschreibt,
//! und die kam bisher von nirgends. Hier wird sie aus einem Geraetemodell
//! ermittelt und direkt reserviert — ohne echten Konfigurationszugriff und ohne
//! MMIO-Mapping. Der Test beweist die Naht, nicht dass ein echtes Geraet
//! funktioniert; die Grenze steht in `docs/audits/GOS-PCI-002-2026-12-23.md` §14.

use core::cell::RefCell;

use globus_devices::acpi_resources::parse_resource_template;
use globus_devices::pci::{BarKind, PciAddress, PciConfigAccess, PciError};
use globus_devices::pci_bar_probe::probe_bars;
use globus_devices::pci_resource::PciResourceManager;

const FUNCTION: PciAddress = PciAddress::new(0, 0, 4, 0);

/// Eine BAR im Geraetemodell: Index, Art, Basis, Groesse.
type FakeBar = (u8, BarKind, u64, u64);

/// Ein Geraet mit einer 64-Bit-BAR0 (16 KiB) und einer 32-Bit-BAR2 (4 KiB).
struct DeviceState {
    bars: [FakeBar; 2],
    probing: [bool; 2],
    command: u16,
    probe_saw_decode_enabled: bool,
}

impl DeviceState {
    fn new() -> Self {
        Self {
            bars: [
                (0, BarKind::Memory64, 0xFE00_0000, 0x4000),
                (2, BarKind::Memory32, 0xFE80_0000, 0x1000),
            ],
            probing: [false; 2],
            command: 0x0007,
            probe_saw_decode_enabled: false,
        }
    }

    /// Position und obere Haelfte zum Registeroffset.
    fn slot(&self, offset: u16) -> Option<(usize, bool)> {
        let relative = offset.checked_sub(0x10)?;
        if relative % 4 != 0 {
            return None;
        }
        let index = u8::try_from(relative / 4).ok()?;
        if index >= 6 {
            return None;
        }
        self.bars
            .iter()
            .position(|(bar_index, kind, ..)| {
                *bar_index == index
                    || (*kind == BarKind::Memory64 && bar_index.wrapping_add(1) == index)
            })
            .map(|position| (position, self.bars[position].0 != index))
    }
}

struct FakeDevice {
    state: RefCell<DeviceState>,
}

impl FakeDevice {
    fn new() -> Self {
        Self {
            state: RefCell::new(DeviceState::new()),
        }
    }
}

impl PciConfigAccess for FakeDevice {
    fn read_u32(&self, address: PciAddress, offset: u16) -> Result<u32, PciError> {
        if address != FUNCTION {
            return Err(PciError::InvalidAddress);
        }
        if offset == 0x04 {
            return Ok(u32::from(self.state.borrow().command));
        }
        if offset == 0x0C {
            // Type-0-Header: sechs BAR-Slots.
            return Ok(0);
        }
        let state = self.state.borrow();
        let Some((position, upper)) = state.slot(offset) else {
            return Ok(0);
        };
        let (_, kind, base, size) = state.bars[position];
        let mask = !(size - 1);
        Ok(if state.probing[position] {
            if upper {
                (mask >> 32) as u32
            } else {
                mask as u32
            }
        } else if upper {
            (base >> 32) as u32
        } else {
            // Bit 0 markiert eine Port-Region, Bits 2:1 die Breite.
            match kind {
                BarKind::Memory32 => (base as u32) & !0xF,
                BarKind::Memory64 => ((base as u32) & !0xF) | 0b100,
                BarKind::Io => (base as u32) | 0x1,
            }
        })
    }

    fn write_u32(&self, address: PciAddress, offset: u16, value: u32) -> Result<(), PciError> {
        if address != FUNCTION {
            return Err(PciError::InvalidAddress);
        }
        let mut state = self.state.borrow_mut();
        if offset == 0x04 {
            // Nur die 16 Command-Bits schreiben; Status ist W1C.
            state.command = value as u16;
            return Ok(());
        }
        let Some((position, upper)) = state.slot(offset) else {
            return Ok(());
        };
        if value == u32::MAX {
            if state.command & 0x0007 != 0 {
                state.probe_saw_decode_enabled = true;
            }
            state.probing[position] = true;
            return Ok(());
        }
        state.probing[position] = false;
        let (index, kind, base, size) = state.bars[position];
        let base = if upper {
            (u64::from(value) << 32) | (base & 0xFFFF_FFFF)
        } else {
            (base & !0xFFFF_FFFF) | u64::from(value & !0xF)
        };
        state.bars[position] = (index, kind, base, size);
        Ok(())
    }
}

#[test]
fn probed_bars_are_reserved_without_hardware() {
    let mut device = FakeDevice::new();
    let bars = probe_bars(&mut device, FUNCTION).expect("BAR-Groessen");

    assert_eq!(
        bars.len(),
        2,
        "die obere Haelfte von BAR0 ist keine eigene BAR"
    );
    assert_eq!(bars[0].size, 0x4000);
    {
        let state = device.state.borrow();
        assert_eq!(
            state.command, 0x0007,
            "Command-Register muss wiederhergestellt sein"
        );
        assert!(
            !state.probe_saw_decode_enabled,
            "BAR-Probe-Write darf nicht bei aktivem Decode oder Bus Mastering erfolgen"
        );
    }
    assert_eq!(bars[1].index, 2);
    assert_eq!(bars[1].size, 0x1000);

    // PCI root-bridge _CRS: a QWord memory descriptor. ACPI 6.6 ignores
    // General Flags bit 0 for QWord descriptors; in this context it remains
    // a host-bridge aperture rather than being misclassified as a consumer.
    let mut crs = vec![0x8a, 43, 0];
    crs.extend_from_slice(&[0, 1, 0]);
    for value in [
        0u64,
        0xFE00_0000,
        0xFFFE_FFFF,
        0,
        0x01FF_0000,
    ] {
        crs.extend_from_slice(&value.to_le_bytes());
    }
    crs.extend_from_slice(&[0x79, 0]);
    let ranges = parse_resource_template(&crs).expect("PCI-Root-Bridge-_CRS");
    assert_eq!(ranges[0].producer, None);
    let mut resources = PciResourceManager::from_acpi_resources(&ranges)
        .expect("validierte PCI-Host-Bridge-Aperture");
    for bar in &bars {
        resources.reserve(FUNCTION, *bar).expect("Reservierung");
    }
    assert_eq!(resources.reservations().len(), 2);
    assert!(resources.find(0xFE00_0000).is_some());
    assert!(resources.find(0xFE80_0000).is_some());
    assert!(
        resources.find(0xFE00_4000).is_none(),
        "BAR0 endet nach 16 KiB"
    );
}
