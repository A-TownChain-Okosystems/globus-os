//! Erste Grundstruktur des NVMe-Treibers fuer physische Speichergeraete.
//!
//! Die Bausteine eines NVMe-Treibers liegen einzeln vor: PCI-Kennung,
//! Registerfenster, Controller-Zustandsmaschine, Seitenrahmen fuer DMA-Puffer
//! und IOMMU-Abbildung. Was fehlte, ist das Zusammenfuehren zu einem Geraet:
//! ein Objekt, das eine PCI-Funktion bindet, ihren Controller hochfaehrt, den
//! Namensraum uebernimmt und als [`BlockDevice`] angeboten wird.
//!
//! # Ehrliche Grenze (Stand 22.12.2026)
//!
//! Es gibt noch keinen Transport zu echter Hardware. Konkret fehlt:
//!
//! * das Abbilden der BAR0 auf echte MMIO-Adressen — `MmioMapper` hat keine
//!   Implementierung im Baum, `BarWindow` ist ein Speicherfenster
//! * das Absetzen eines Kommandos in den Queue-Ring und das Abholen der
//!   Fertigmeldung (Doorbell-Register, Phase-Bit)
//! * das Auslesen des `Identify`-Antwortsatzes aus dem DMA-Puffer; gelesen
//!   wird hier nur der Antwortsatz, den der Aufrufer bereits hat
//!
//! Deshalb endet der Treiber nach dem Hochfahren und dem Uebernehmen eines
//! Namensraums. [`BlockDevice::read`] und [`BlockDevice::write`] weisen jeden
//! Auftrag mit `NotReady` ab, statt Erfolg zu melden. Was heute wirklich
//! geschieht: erkennen, binden, hochfahren, Geometrie lesen, Auftraege
//! fail-closed pruefen und abweisen.

use crate::DeviceId;
use crate::block::{BlockDevice, BlockError, BlockGeometry, BlockRequest, validate_request};
use crate::dma_alloc::{DmaAllocError, DmaAllocation, FrameAllocator};
use crate::driver_lifecycle::{Driver, DriverError};
use crate::iommu::{DmaDomainId, Iommu, IommuError};
use crate::nvme_controller::{
    AdminQueueAddresses, ControllerState, NvmeController, NvmeControllerConfig,
    NvmeControllerError, NvmeMmio,
};
use crate::pci::{BarKind, PciBar, PciId, validate_bar};

/// Programmierschnittstelle, an der ein NVMe-Controller erkannt wird.
pub const NVME_PROG_IF: u8 = 0x02;

/// Byte 0 bis 8 im `Identify Namespace`-Antwortsatz: Anzahl logischer Bloecke.
const IDENTIFY_NSZE: usize = 0;
/// Byte 25: hoechster gueltiger Index der LBA-Format-Tabelle.
const IDENTIFY_NLBAF: usize = 25;
/// Byte 26: Index des aktiven LBA-Formats in den unteren vier Bit.
const IDENTIFY_FLBAS: usize = 26;
/// Byte 128: Beginn der LBA-Format-Tabelle, vier Byte je Eintrag.
const IDENTIFY_LBA_FORMATS: usize = 128;
/// Bitversatz der Blockgroesse (LBADS) innerhalb eines LBA-Format-Eintrags.
const LBA_FORMAT_LBADS: usize = 2;
/// Kleinste Blockgroesse als Zweierpotenz: 2^9 = 512 Byte.
const MIN_LBADS: u8 = 9;
/// Groesste Blockgroesse als Zweierpotenz: 2^16 = 65536 Byte.
const MAX_LBADS: u8 = 16;

/// Fehler des NVMe-Treibers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NvmeDriverError {
    /// Die PCI-Kennung gehoert nicht zu einem NVMe-Controller.
    NotNvmeController,
    /// BAR0 fehlt, ist eine Port-Region oder unbrauchbar.
    InvalidBar,
    /// Der Controller meldet einen Fehler.
    Controller(NvmeControllerError),
    /// Der Seitenrahmen-Allokator konnte keinen Puffer liefern.
    Dma(DmaAllocError),
    /// Die IOMMU hat die Abbildung abgelehnt.
    Iommu(IommuError),
    /// Der Antwortsatz ist kuerzer als das aktive LBA-Format.
    IdentifyTruncated,
    /// Der aktive LBA-Format-Index liegt ausserhalb der Tabelle.
    UnsupportedLbaFormat,
    /// Der Namensraum ist leer oder seine Blockgroesse passt nicht zum Vertrag.
    InvalidGeometry,
    /// Der Controller ist nicht bereit oder der Namensraum nicht bekannt.
    NotReady,
    /// Der Treiber wurde angehalten oder freigegeben.
    Closed,
    /// Der Controller ist bereits hochgefahren.
    AlreadyUp,
}

impl From<NvmeControllerError> for NvmeDriverError {
    fn from(error: NvmeControllerError) -> Self {
        Self::Controller(error)
    }
}

impl From<DmaAllocError> for NvmeDriverError {
    fn from(error: DmaAllocError) -> Self {
        Self::Dma(error)
    }
}

impl From<IommuError> for NvmeDriverError {
    fn from(error: IommuError) -> Self {
        Self::Iommu(error)
    }
}

/// True, wenn die Kennung einen NVMe-Controller bezeichnet.
///
/// [`PciId::is_nvme`] prueft nur Klasse und Unterklasse; das
/// Programmierschnittstellen-Byte entscheidet, ob die Funktion wirklich das
/// NVMe-Registerinterface traegt. Ohne diese zweite Bedingung wuerde der
/// Treiber auch ein Geraet binden, das dieselbe Klasse anders bedient.
pub fn is_nvme_controller(id: PciId) -> bool {
    id.is_nvme() && id.prog_if == NVME_PROG_IF
}

/// Liest die Geraetegeometrie aus einem `Identify Namespace`-Antwortsatz.
///
/// Der Antwortsatz ist 4096 Byte gross; gebraucht werden die Blockzahl und die
/// Blockgroesse des aktiven LBA-Formats. Ein Antwortsatz, der die Tabelle nicht
/// vollstaendig traegt, wird abgewiesen statt mit Nullwerten fortgesetzt.
pub fn geometry_from_identify(payload: &[u8]) -> Result<BlockGeometry, NvmeDriverError> {
    if payload.len() < IDENTIFY_FLBAS + 1 {
        return Err(NvmeDriverError::IdentifyTruncated);
    }
    let mut nsze = [0u8; 8];
    nsze.copy_from_slice(&payload[IDENTIFY_NSZE..IDENTIFY_NSZE + 8]);
    let block_count = u64::from_le_bytes(nsze);

    let formats = u16::from(payload[IDENTIFY_NLBAF]) + 1;
    let active = usize::from(payload[IDENTIFY_FLBAS] & 0x0F);
    if active as u16 >= formats {
        return Err(NvmeDriverError::UnsupportedLbaFormat);
    }
    let entry = IDENTIFY_LBA_FORMATS + active * 4;
    if payload.len() < entry + 4 {
        return Err(NvmeDriverError::IdentifyTruncated);
    }
    let lbads = payload[entry + LBA_FORMAT_LBADS];
    if !(MIN_LBADS..=MAX_LBADS).contains(&lbads) {
        return Err(NvmeDriverError::UnsupportedLbaFormat);
    }
    let geometry = BlockGeometry {
        block_size: 1u32 << lbads,
        block_count,
    };
    if !geometry.valid() {
        return Err(NvmeDriverError::InvalidGeometry);
    }
    Ok(geometry)
}

/// Ein an eine PCI-Funktion gebundener NVMe-Treiber.
#[derive(Debug)]
pub struct NvmeDriver<M: NvmeMmio> {
    config: NvmeControllerConfig,
    mmio: M,
    controller: NvmeController,
    admin_memory: Option<DmaAllocation>,
    geometry: Option<BlockGeometry>,
    closed: bool,
}

impl<M: NvmeMmio> NvmeDriver<M> {
    /// Bindet den Treiber an eine PCI-Funktion und ihr Registerfenster.
    ///
    /// Geprueft werden Kennung und BAR, bevor irgendein Register beschrieben
    /// wird. Ein Geraet, das die Pruefung nicht besteht, bleibt unberuehrt.
    pub fn open(
        id: PciId,
        bar: PciBar,
        mmio: M,
        config: NvmeControllerConfig,
    ) -> Result<Self, NvmeDriverError> {
        if !is_nvme_controller(id) {
            return Err(NvmeDriverError::NotNvmeController);
        }
        validate_bar(bar).map_err(|_| NvmeDriverError::InvalidBar)?;
        if bar.index != 0 || bar.kind == BarKind::Io {
            return Err(NvmeDriverError::InvalidBar);
        }
        Ok(Self {
            config,
            mmio,
            controller: NvmeController::new(config)?,
            admin_memory: None,
            geometry: None,
            closed: false,
        })
    }

    /// Faehrt den Controller hoch: Admin-Queue-Speicher, Abbildung, Queue-Register, Enable.
    ///
    /// Endet im Zustand `Enabling`. Bereit wird der Controller erst, wenn die
    /// Hardware es meldet ([`Self::poll_ready`]). Schlaegt ein Schritt fehl,
    /// werden die belegten Seiten und die Abbildung zurueckgegeben, damit ein
    /// zweiter Versuch denselben Speicher wieder findet.
    ///
    /// Abgebildet wird ueber [`Iommu::map_for`] fuer genau dieses Geraet. Ist
    /// das Geraet der Domain nicht zugeordnet, schlaegt die Abbildung fehl und
    /// die belegten Seiten gehen zurueck.
    pub fn bring_up(
        &mut self,
        frames: &mut FrameAllocator,
        iommu: &mut impl Iommu,
        device: DeviceId,
        domain: DmaDomainId,
        iova: u64,
    ) -> Result<(), NvmeDriverError> {
        if self.closed {
            return Err(NvmeDriverError::Closed);
        }
        if self.admin_memory.is_some() {
            return Err(NvmeDriverError::AlreadyUp);
        }
        let page = u64::from(self.config.page_size);
        let allocation = frames.allocate(page * 2)?;
        let region = allocation.region(iova, true);
        if let Err(error) = iommu.map_for(device, domain, region) {
            let _ = frames.free(allocation);
            return Err(NvmeDriverError::Iommu(error));
        }
        let addresses = AdminQueueAddresses {
            submission: iova,
            completion: iova + page,
        };
        let started = self
            .controller
            .configure_admin_queues(&mut self.mmio, addresses)
            .and_then(|()| self.controller.enable(&mut self.mmio));
        if let Err(error) = started {
            let _ = iommu.unmap_for(device, domain, iova);
            let _ = frames.free(allocation);
            return Err(NvmeDriverError::Controller(error));
        }
        self.admin_memory = Some(allocation);
        Ok(())
    }

    /// Meldet den Controller bereit, sobald die Hardware es anzeigt.
    ///
    /// Ein echter Treiber wartet hier mit Zeitgrenze und Reset-Pfad; das ist
    /// Aufgabe der Poll-Schleife des Aufrufers, nicht dieser Grundstruktur.
    pub fn poll_ready(&mut self) -> Result<(), NvmeDriverError> {
        Ok(self.controller.poll_ready(&self.mmio)?)
    }

    /// Uebernimmt einen `Identify Namespace`-Antwortsatz als Geraetegeometrie.
    ///
    /// Nur bereit, wenn der Controller bereit ist: eine Geometrie ohne
    /// antwortenden Controller waere eine Behauptung.
    pub fn attach_namespace(&mut self, payload: &[u8]) -> Result<BlockGeometry, NvmeDriverError> {
        if self.closed || self.controller.state() != ControllerState::Ready {
            return Err(NvmeDriverError::NotReady);
        }
        let geometry = geometry_from_identify(payload)?;
        self.geometry = Some(geometry);
        Ok(geometry)
    }

    /// Zustand des Controllers.
    pub fn state(&self) -> ControllerState {
        self.controller.state()
    }

    /// Bekannte Geometrie, sobald ein Namensraum uebernommen wurde.
    ///
    /// Heisst nicht `geometry`, weil [`BlockDevice`] diesen Namen schon mit
    /// einer anderen Rueckgabe belegt: dort steht die Geometrie, hier ob es
    /// ueberhaupt eine gibt.
    pub fn namespace_geometry(&self) -> Option<BlockGeometry> {
        self.geometry
    }

    /// Belegte Admin-Queue-Seiten.
    pub fn admin_memory(&self) -> Option<DmaAllocation> {
        self.admin_memory
    }

    /// Gibt Abbildung und Admin-Queue-Seiten zurueck und schliesst den Treiber.
    pub fn release(
        &mut self,
        frames: &mut FrameAllocator,
        iommu: &mut impl Iommu,
        device: DeviceId,
        domain: DmaDomainId,
        iova: u64,
    ) -> Result<(), NvmeDriverError> {
        let Some(allocation) = self.admin_memory.take() else {
            self.closed = true;
            self.geometry = None;
            return Ok(());
        };
        iommu.unmap_for(device, domain, iova)?;
        frames.free(allocation)?;
        self.closed = true;
        self.geometry = None;
        Ok(())
    }

    /// Gemeinsame Vorpruefung fuer Lese- und Schreibauftraege.
    ///
    /// Reihenfolge: erst der Zustand, dann der Auftrag. Ein Auftrag ausserhalb
    /// des Geraets meldet `OutOfRange`, nicht `NotReady` — der Aufrufer soll
    /// den Unterschied zwischen "falsch gefragt" und "noch nicht da" sehen.
    fn check(&self, request: BlockRequest, buffer_len: usize) -> Result<(), BlockError> {
        if self.closed || self.controller.state() != ControllerState::Ready {
            return Err(BlockError::NotReady);
        }
        // Der Vertrag liefert ohne Namensraum eine ungueltige Geometrie, die
        // `validate_request` abweist; die inherente Methode liefert `Option`.
        let geometry = BlockDevice::geometry(self);
        validate_request(geometry, request)?;
        let needed = (geometry.block_size as usize)
            .checked_mul(request.blocks as usize)
            .ok_or(BlockError::Overflow)?;
        if buffer_len != needed {
            return Err(BlockError::InvalidBuffer);
        }
        Ok(())
    }
}

impl<M: NvmeMmio> Driver for NvmeDriver<M> {
    fn name(&self) -> &str {
        "nvme"
    }

    /// Startet nur einen Controller, der den Bereitschaftsstatus meldet.
    fn start(&mut self) -> Result<(), DriverError> {
        if self.closed || self.controller.state() != ControllerState::Ready {
            return Err(DriverError::InitializationFailed);
        }
        Ok(())
    }

    /// Schliesst den Treiber fuer Auftraege; die DMA-Seiten gibt [`NvmeDriver::release`] zurueck.
    fn stop(&mut self) {
        self.closed = true;
        self.geometry = None;
    }
}

impl<M: NvmeMmio> BlockDevice for NvmeDriver<M> {
    /// Geometrie des uebernommenen Namensraums.
    ///
    /// Ohne Namensraum ist sie ungueltig (Blockgroesse 0), damit
    /// [`validate_request`] jeden Auftrag abweist statt einen leeren zu erlauben.
    fn geometry(&self) -> BlockGeometry {
        self.geometry.unwrap_or(BlockGeometry {
            block_size: 0,
            block_count: 0,
        })
    }

    /// Prueft den Auftrag und weist ihn dann ab: der Kommandopfad fehlt noch.
    fn read(&mut self, request: BlockRequest, destination: &mut [u8]) -> Result<(), BlockError> {
        self.check(request, destination.len())?;
        Err(BlockError::NotReady)
    }

    /// Prueft den Auftrag und weist ihn dann ab: der Kommandopfad fehlt noch.
    fn write(&mut self, request: BlockRequest, source: &[u8]) -> Result<(), BlockError> {
        self.check(request, source.len())?;
        Err(BlockError::NotReady)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iommu::SoftwareIommu;
    use crate::nvme_controller::{CSTS, CSTS_RDY};
    use crate::nvme_mmio::BarWindow;

    const POOL: u64 = 0x1000_0000;
    const IOVA: u64 = 0x4000;
    const DOMAIN: DmaDomainId = DmaDomainId(3);
    const DEVICE: DeviceId = DeviceId(3);

    fn config() -> NvmeControllerConfig {
        NvmeControllerConfig {
            admin_queue_depth: 32,
            io_queue_depth: 256,
            page_size: 4096,
        }
    }

    fn nvme_id() -> PciId {
        PciId {
            vendor: 0x1b36,
            device: 0x0010,
            class: 0x01,
            subclass: 0x08,
            prog_if: NVME_PROG_IF,
        }
    }

    fn bar0() -> PciBar {
        PciBar {
            index: 0,
            kind: BarKind::Memory64,
            base: 0xfe00_0000,
            size: 0x4000,
            prefetchable: false,
        }
    }

    /// Treiber mit Registerfenster, in dem der Controller Bereitschaft meldet.
    fn bound_driver() -> NvmeDriver<BarWindow> {
        let mut mmio = BarWindow::new(8192).expect("Fenster");
        mmio.poke32(CSTS, CSTS_RDY);
        NvmeDriver::open(nvme_id(), bar0(), mmio, config()).expect("Bindung")
    }

    fn frames() -> FrameAllocator {
        FrameAllocator::new(POOL, 2).expect("zwei Seiten")
    }

    fn iommu() -> SoftwareIommu {
        let mut iommu = SoftwareIommu::default();
        iommu.create_domain(DOMAIN).expect("Domain");
        iommu.assign_device(DOMAIN, DEVICE).expect("Geraet");
        iommu
    }

    /// Ein Antwortsatz mit einem Namensraum und einem LBA-Format.
    fn identify(block_count: u64, lbads: u8) -> alloc::vec::Vec<u8> {
        let mut payload = alloc::vec![0u8; 4096];
        payload[IDENTIFY_NSZE..IDENTIFY_NSZE + 8].copy_from_slice(&block_count.to_le_bytes());
        payload[IDENTIFY_NLBAF] = 0;
        payload[IDENTIFY_FLBAS] = 0;
        payload[IDENTIFY_LBA_FORMATS + LBA_FORMAT_LBADS] = lbads;
        payload
    }

    fn ready_driver() -> (NvmeDriver<BarWindow>, FrameAllocator, SoftwareIommu) {
        let mut driver = bound_driver();
        let mut frames = frames();
        let mut iommu = iommu();
        driver
            .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
            .expect("Hochfahren");
        driver.poll_ready().expect("Bereitschaft");
        (driver, frames, iommu)
    }

    #[test]
    fn probe_requires_the_nvme_programming_interface() {
        assert!(is_nvme_controller(nvme_id()));
        // Klasse 01/08 mit fremdem Interface ist kein NVMe-Controller.
        assert!(!is_nvme_controller(PciId {
            prog_if: 0x01,
            ..nvme_id()
        }));
        // Ein Netzwerkgeraet ist es nie.
        assert!(!is_nvme_controller(PciId {
            class: 0x02,
            subclass: 0x00,
            prog_if: 0x00,
            ..nvme_id()
        }));
    }

    #[test]
    fn open_rejects_foreign_identity_and_bar() {
        let mmio = || BarWindow::new(8192).expect("Fenster");
        assert_eq!(
            NvmeDriver::open(
                PciId {
                    class: 0x01,
                    subclass: 0x06,
                    ..nvme_id()
                },
                bar0(),
                mmio(),
                config()
            )
            .unwrap_err(),
            NvmeDriverError::NotNvmeController
        );
        assert_eq!(
            NvmeDriver::open(nvme_id(), PciBar { index: 1, ..bar0() }, mmio(), config())
                .unwrap_err(),
            NvmeDriverError::InvalidBar
        );
        assert_eq!(
            NvmeDriver::open(
                nvme_id(),
                PciBar {
                    kind: BarKind::Io,
                    ..bar0()
                },
                mmio(),
                config()
            )
            .unwrap_err(),
            NvmeDriverError::InvalidBar
        );
    }

    #[test]
    fn bring_up_maps_queue_memory_and_waits_for_the_device() {
        let mut driver = bound_driver();
        let mut frames = frames();
        let mut iommu = iommu();
        driver
            .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
            .expect("Hochfahren");

        // Der Controller steht auf "Einschalten laeuft", nicht auf bereit.
        assert_eq!(driver.state(), ControllerState::Enabling);
        assert_eq!(frames.free_pages(), 0);
        let mappings = iommu.mappings(DOMAIN).expect("Abbildungen");
        assert_eq!(mappings.len(), 1);
        assert_eq!(mappings[0].region.iova, IOVA);
        assert_eq!(mappings[0].region.length, 8192);
        assert_eq!(mappings[0].owner, DEVICE);

        driver.poll_ready().expect("Bereitschaft");
        assert_eq!(driver.state(), ControllerState::Ready);
        // Ein zweites Hochfahren wuerde die Queue-Adressen ueberschreiben.
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::AlreadyUp
        );
    }

    #[test]
    fn failed_mapping_returns_the_pages() {
        let mut driver = bound_driver();
        let mut frames = frames();
        // Keine Domain angelegt: die IOMMU lehnt ab.
        let mut iommu = SoftwareIommu::default();
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::Iommu(IommuError::DomainNotFound)
        );
        assert_eq!(frames.free_pages(), 2);
        assert_eq!(driver.state(), ControllerState::Reset);
        assert!(driver.admin_memory().is_none());
    }

    #[test]
    fn identify_payload_becomes_geometry() {
        let (mut driver, _, _) = ready_driver();
        let geometry = driver
            .attach_namespace(&identify(1024, 9))
            .expect("Geometrie");
        assert_eq!(geometry.block_size, 512);
        assert_eq!(geometry.block_count, 1024);
        assert_eq!(driver.namespace_geometry(), Some(geometry));

        // 4 KiB-Bloecke kommen aus derselben Tabelle.
        let geometry = driver
            .attach_namespace(&identify(8, 12))
            .expect("Geometrie");
        assert_eq!(geometry.block_size, 4096);
        assert_eq!(geometry.block_count, 8);
    }

    #[test]
    fn broken_identify_payloads_are_rejected() {
        assert_eq!(
            geometry_from_identify(&[0u8; 20]).unwrap_err(),
            NvmeDriverError::IdentifyTruncated
        );

        // Aktives Format zeigt auf einen Eintrag, den der Namensraum nicht hat.
        let mut beyond_table = identify(1, 9);
        beyond_table[IDENTIFY_NLBAF] = 0;
        beyond_table[IDENTIFY_FLBAS] = 3;
        assert_eq!(
            geometry_from_identify(&beyond_table).unwrap_err(),
            NvmeDriverError::UnsupportedLbaFormat
        );

        // 2^20 Byte je Block traegt der Block-Vertrag nicht.
        assert_eq!(
            geometry_from_identify(&identify(1, 20)).unwrap_err(),
            NvmeDriverError::UnsupportedLbaFormat
        );

        // Ein Namensraum ohne Bloecke ist keine Geometrie.
        assert_eq!(
            geometry_from_identify(&identify(0, 9)).unwrap_err(),
            NvmeDriverError::InvalidGeometry
        );
    }

    #[test]
    fn block_requests_fail_closed_until_the_command_path_exists() {
        let (mut driver, _, _) = ready_driver();
        let mut buffer = alloc::vec![0u8; 512];

        // Ohne Namensraum ist die Geometrie ungueltig.
        assert_eq!(
            driver.read(
                BlockRequest {
                    lba: 0,
                    blocks: 1,
                    write: false
                },
                &mut buffer
            ),
            Err(BlockError::InvalidGeometry)
        );

        driver.attach_namespace(&identify(4, 9)).expect("Geometrie");
        // Gueltiger Auftrag: geprueft, dann abgewiesen, weil der Pfad fehlt.
        assert_eq!(
            driver.read(
                BlockRequest {
                    lba: 0,
                    blocks: 1,
                    write: false
                },
                &mut buffer
            ),
            Err(BlockError::NotReady)
        );
        // Falscher Auftrag meldet den Grund, nicht "nicht bereit".
        assert_eq!(
            driver.write(
                BlockRequest {
                    lba: 4,
                    blocks: 1,
                    write: true
                },
                &buffer
            ),
            Err(BlockError::OutOfRange)
        );
        assert_eq!(
            driver.write(
                BlockRequest {
                    lba: 0,
                    blocks: 2,
                    write: true
                },
                &buffer
            ),
            Err(BlockError::InvalidBuffer)
        );
    }

    #[test]
    fn release_returns_pages_and_closes_the_driver() {
        let (mut driver, mut frames, mut iommu) = ready_driver();
        driver.attach_namespace(&identify(4, 9)).expect("Geometrie");
        driver
            .release(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
            .expect("Freigabe");
        assert_eq!(frames.free_pages(), 2);
        assert!(iommu.mappings(DOMAIN).expect("Abbildungen").is_empty());
        assert!(driver.namespace_geometry().is_none());
        assert_eq!(
            driver.start().unwrap_err(),
            DriverError::InitializationFailed
        );
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::Closed
        );
    }
}
