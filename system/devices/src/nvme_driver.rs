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

/// Fehler eines Schritts der DMA-Bereinigung.
///
/// Jeder Schritt, der nicht nachweislich gelingt, haelt den Speicher fest:
/// Erst wenn der Controller kein DMA mehr ausfuehrt, darf die Abbildung
/// fallen, und erst wenn sie gefallen ist, duerfen die Seiten zurueck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupError {
    /// Der Controller liess sich nicht nachweislich stoppen.
    Stop(NvmeControllerError),
    /// Die Abbildung liess sich nicht aufheben.
    Unmap(IommuError),
    /// Die Seiten liessen sich nicht freigeben.
    Free(DmaAllocError),
}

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
    /// Ein Bereinigungsschritt ist fehlgeschlagen. Abbildung und Seiten
    /// bleiben reserviert; [`NvmeDriver::release`] setzt beim offenen Schritt
    /// fort.
    Cleanup(CleanupError),
    /// Der Controller ist fehlgeschlagen und die DMA-Bereinigung blieb
    /// unvollstaendig. Der Speicher bleibt reserviert, bis
    /// [`NvmeDriver::release`] ihn zurueckgibt.
    CleanupFailed {
        /// Fehler des Controllers, der die Bereinigung ausgeloest hat.
        controller: NvmeControllerError,
        /// Der Schritt, der dabei fehlgeschlagen ist.
        cleanup: CleanupError,
    },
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

/// Zustand der DMA-Ressourcen eines Controllers.
///
/// Die Varianten folgen dem Freigabepfad — DMA stoppen, Abbildung aufheben,
/// Seiten freigeben — und jeder erreichte Zustand ist ein Wiederaufnahmepunkt
/// fuer einen abgebrochenen Versuch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmaCleanupState {
    /// Controller laeuft; Abbildung und Seiten sind aktiv.
    Active,
    /// Der Controller fuehrt kein DMA mehr aus; die Abbildung steht noch.
    DmaStopped,
    /// Die Abbildung ist aufgehoben; die Seiten sind noch belegt.
    Unmapped,
    /// Die Seiten sind freigegeben; nichts mehr offen.
    Released,
    /// Der Versuch, DMA zu stoppen, ist fehlgeschlagen: ob der Controller
    /// noch DMA ausfuehrt, ist offen. Abbildung und Seiten bleiben
    /// reserviert, der naechste [`NvmeDriver::release`] wiederholt den Stopp.
    RecoveryRequired,
}

/// Letzter abgeschlossener Schritt der DMA-Bereinigung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CleanupStep {
    /// Noch nichts bereinigt: der Controller kann DMA ausfuehren.
    Mapped,
    /// Der Stopp-Versuch ist fehlgeschlagen; ob noch DMA laeuft, ist offen.
    Unknown,
    /// Der Controller hat DMA nachweislich gestoppt.
    DmaStopped,
    /// Die Abbildung ist aufgehoben.
    Unmapped,
    /// Die Seiten sind freigegeben.
    Released,
}

/// Belegte Admin-Queue-Seiten samt ihrer Abbildung.
///
/// Der Datensatz ist die Wahrheit ueber den DMA-Puffer: Er nennt Geraet,
/// Domain und Adresse, damit die Freigabe genau die Abbildung aufhebt, die
/// angelegt wurde, und er nennt den letzten abgeschlossenen Schritt, damit
/// ein abgebrochener Versuch dort fortgesetzt wird, statt geraten zu werden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AdminQueueMemory {
    device: DeviceId,
    domain: DmaDomainId,
    iova: u64,
    allocation: DmaAllocation,
    step: CleanupStep,
}

impl AdminQueueMemory {
    fn new(device: DeviceId, domain: DmaDomainId, iova: u64, allocation: DmaAllocation) -> Self {
        Self {
            device,
            domain,
            iova,
            allocation,
            step: CleanupStep::Mapped,
        }
    }

    /// Oeffentlicher Zustand: der erreichte Schritt.
    fn state(&self) -> DmaCleanupState {
        match self.step {
            CleanupStep::Mapped => DmaCleanupState::Active,
            CleanupStep::Unknown => DmaCleanupState::RecoveryRequired,
            CleanupStep::DmaStopped => DmaCleanupState::DmaStopped,
            CleanupStep::Unmapped => DmaCleanupState::Unmapped,
            CleanupStep::Released => DmaCleanupState::Released,
        }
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
    admin_memory: Option<AdminQueueMemory>,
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
    /// Hardware es meldet ([`Self::poll_ready`]).
    ///
    /// Abgebildet wird ueber [`Iommu::map_for`] fuer genau dieses Geraet. Ist
    /// das Geraet der Domain nicht zugeordnet, schlaegt die Abbildung fehl und
    /// die belegten Seiten gehen zurueck — DMA hat dann nie stattgefunden.
    ///
    /// Scheitert der Controller nach der Abbildung, wird der Speicher
    /// transaktional zurueckgegeben: erst DMA stoppen und bestaetigen, dann
    /// die Abbildung aufheben, dann die Seiten freigeben. Bleibt ein Schritt
    /// offen, meldet der Treiber [`NvmeDriverError::CleanupFailed`] und haelt
    /// Abbildung und Seiten fest; [`Self::release`] setzt dort fort.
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
            // Ohne Abbildung hat kein DMA stattgefunden: die Seiten duerfen
            // sofort zurueck.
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
            // Ab hier ist DMA moeglich. Erst stoppen und bestaetigen, dann die
            // Abbildung aufheben, erst danach die Seiten freigeben.
            let mut memory = AdminQueueMemory::new(device, domain, iova, allocation);
            return match self.cleanup(&mut memory, frames, iommu) {
                Ok(()) => Err(NvmeDriverError::Controller(error)),
                Err(cleanup) => {
                    // Ein Schritt ist offen: Abbildung und Seiten bleiben
                    // reserviert, damit der Controller nicht auf Speicher
                    // zugreift, den der Allokator neu vergeben hat.
                    self.admin_memory = Some(memory);
                    Err(NvmeDriverError::CleanupFailed {
                        controller: error,
                        cleanup,
                    })
                }
            };
        }
        self.admin_memory = Some(AdminQueueMemory::new(device, domain, iova, allocation));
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

    /// Belegte Admin-Queue-Seiten; `None`, solange keine Seite gehalten wird.
    pub fn admin_memory(&self) -> Option<DmaAllocation> {
        self.admin_memory
            .filter(|memory| memory.step != CleanupStep::Released)
            .map(|memory| memory.allocation)
    }

    /// Zustand der DMA-Ressourcen; `None`, wenn der Treiber nie hochgefahren ist.
    pub fn cleanup_state(&self) -> Option<DmaCleanupState> {
        self.admin_memory.map(|memory| memory.state())
    }

    /// Stoppt DMA, hebt die Abbildung auf und gibt die Admin-Queue-Seiten zurueck.
    ///
    /// Die Freigabe ist transaktional und in dieser Reihenfolge festgelegt:
    /// erst DMA stoppen und bestaetigen, dann die Abbildung aufheben, erst
    /// danach die Seiten freigeben. Gelingt ein Schritt nicht, bleibt der
    /// Speicher reserviert und [`Self::cleanup_state`] meldet
    /// [`DmaCleanupState::RecoveryRequired`]; ein erneuter Aufruf setzt beim
    /// offenen Schritt fort. Bereits freigegebene Seiten werden nicht ein
    /// zweites Mal freigegeben, und eine bereits aufgehobene Abbildung wird
    /// nicht erneut aufgehoben.
    pub fn release(
        &mut self,
        frames: &mut FrameAllocator,
        iommu: &mut impl Iommu,
    ) -> Result<(), NvmeDriverError> {
        self.closed = true;
        self.geometry = None;
        let Some(mut memory) = self.admin_memory else {
            return Ok(());
        };
        let result = self.cleanup(&mut memory, frames, iommu);
        self.admin_memory = Some(memory);
        result.map_err(NvmeDriverError::Cleanup)
    }

    /// Fuehrt die Bereinigung ab dem erreichten Schritt aus.
    ///
    /// Ein Fehler laesst den Schritt stehen und gibt nichts frei: der
    /// naechste Aufruf beginnt genau dort wieder.
    fn cleanup(
        &mut self,
        memory: &mut AdminQueueMemory,
        frames: &mut FrameAllocator,
        iommu: &mut impl Iommu,
    ) -> Result<(), CleanupError> {
        if matches!(memory.step, CleanupStep::Mapped | CleanupStep::Unknown) {
            if let Err(error) = self.controller.disable(&mut self.mmio) {
                // Ohne bestaetigten Stopp bleibt offen, ob DMA laeuft.
                memory.step = CleanupStep::Unknown;
                return Err(CleanupError::Stop(error));
            }
            memory.step = CleanupStep::DmaStopped;
        }
        if memory.step == CleanupStep::DmaStopped {
            if let Err(error) = iommu.unmap_for(memory.device, memory.domain, memory.iova) {
                return Err(CleanupError::Unmap(error));
            }
            memory.step = CleanupStep::Unmapped;
        }
        if memory.step == CleanupStep::Unmapped {
            if let Err(error) = frames.free(memory.allocation) {
                return Err(CleanupError::Free(error));
            }
            memory.step = CleanupStep::Released;
        }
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
    use crate::iommu::{DmaRegion, SoftwareIommu};
    use crate::nvme_controller::{CC, CC_EN, CSTS, CSTS_CFS, CSTS_RDY};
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

    /// Registerfenster mit Controller-Verhalten: `CSTS.RDY` folgt `CC.EN`.
    ///
    /// [`BarWindow`] allein kennt keinen Controller; ohne dieses Verhalten
    /// bliebe `RDY` nach dem Abschalten stehen und jeder Freigabepfad saehe
    /// einen Controller, der nicht stoppt. Genau diesen Fall stellt
    /// [`Self::stuck`] her.
    #[derive(Debug, Clone)]
    struct ControllerWindow {
        window: BarWindow,
        stops_dma: bool,
    }

    impl ControllerWindow {
        fn new() -> Self {
            Self {
                window: BarWindow::new(8192).expect("Fenster"),
                stops_dma: true,
            }
        }

        /// Controller meldet einen fatalen Fehler, laesst sich aber abstellen.
        fn fatal() -> Self {
            let mut window = Self::new();
            window.window.poke32(CSTS, CSTS_CFS);
            window
        }

        /// Controller meldet einen fatalen Fehler und behaelt `RDY` bei.
        fn stuck() -> Self {
            let mut window = Self::new();
            window.window.poke32(CSTS, CSTS_CFS | CSTS_RDY);
            Self {
                stops_dma: false,
                ..window
            }
        }
    }

    impl NvmeMmio for ControllerWindow {
        fn read32(&self, offset: u64) -> u32 {
            self.window.read32(offset)
        }
        fn read64(&self, offset: u64) -> u64 {
            self.window.read64(offset)
        }
        fn write32(&mut self, offset: u64, value: u32) {
            self.window.write32(offset, value);
            if offset == CC {
                if value & CC_EN != 0 {
                    self.window.poke32(CSTS, CSTS_RDY);
                } else if self.stops_dma {
                    self.window.poke32(CSTS, 0);
                }
            }
        }
        fn write64(&mut self, offset: u64, value: u64) {
            self.window.write64(offset, value);
        }
    }

    /// Treiber auf einem Registerfenster mit dem angegebenen Controller.
    fn driver_with(mmio: ControllerWindow) -> NvmeDriver<ControllerWindow> {
        NvmeDriver::open(nvme_id(), bar0(), mmio, config()).expect("Bindung")
    }

    /// Treiber mit Registerfenster, in dem der Controller Bereitschaft meldet.
    fn bound_driver() -> NvmeDriver<ControllerWindow> {
        driver_with(ControllerWindow::new())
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

    /// IOMMU, deren Freigabe fehlschlaegt, solange `fail_unmap` gesetzt ist.
    #[derive(Debug)]
    struct FlakyIommu {
        inner: SoftwareIommu,
        fail_unmap: bool,
    }

    impl FlakyIommu {
        fn failing() -> Self {
            Self {
                inner: iommu(),
                fail_unmap: true,
            }
        }

        fn mappings(&self) -> &[crate::iommu::DmaMapping] {
            self.inner.mappings(DOMAIN).expect("Abbildungen")
        }
    }

    impl Iommu for FlakyIommu {
        fn map_for(
            &mut self,
            device: DeviceId,
            domain: DmaDomainId,
            region: DmaRegion,
        ) -> Result<(), IommuError> {
            self.inner.map_for(device, domain, region)
        }
        fn unmap_for(
            &mut self,
            device: DeviceId,
            domain: DmaDomainId,
            iova: u64,
        ) -> Result<(), IommuError> {
            if self.fail_unmap {
                return Err(IommuError::MappingDenied);
            }
            self.inner.unmap_for(device, domain, iova)
        }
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

    fn ready_driver() -> (NvmeDriver<ControllerWindow>, FrameAllocator, SoftwareIommu) {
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
        assert_eq!(mappings[0].device, DEVICE);
        assert_eq!(mappings[0].region.iova, IOVA);
        assert_eq!(mappings[0].region.length, 8192);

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
        driver.release(&mut frames, &mut iommu).expect("Freigabe");
        assert_eq!(frames.free_pages(), 2);
        assert!(iommu.mappings(DOMAIN).expect("Abbildungen").is_empty());
        assert_eq!(driver.cleanup_state(), Some(DmaCleanupState::Released));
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

    #[test]
    fn failed_controller_start_returns_the_pages() {
        let mut driver = driver_with(ControllerWindow::fatal());
        let mut frames = frames();
        let mut iommu = iommu();
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::Controller(NvmeControllerError::ControllerFatal)
        );
        assert_eq!(frames.free_pages(), 2);
        assert!(iommu.mappings(DOMAIN).expect("Abbildungen").is_empty());
        assert!(driver.admin_memory().is_none());
        assert_eq!(driver.state(), ControllerState::Reset);
        assert_eq!(driver.cleanup_state(), None);
    }

    #[test]
    fn nvme_007_failed_unmap_keeps_the_pages_reserved() {
        // Der Controller faellt beim Einschalten aus, und die IOMMU laesst
        // ihre Abbildung nicht aufheben.
        let mut driver = driver_with(ControllerWindow::fatal());
        let mut frames = frames();
        let mut iommu = FlakyIommu::failing();
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::CleanupFailed {
                controller: NvmeControllerError::ControllerFatal,
                cleanup: CleanupError::Unmap(IommuError::MappingDenied),
            }
        );
        // DMA ist gestoppt, aber die Seiten bleiben belegt und abgebildet.
        assert_eq!(frames.free_pages(), 0);
        assert!(driver.admin_memory().is_some());
        assert_eq!(iommu.mappings().len(), 1);
        // DMA ist gestoppt; die Abbildung steht noch.
        assert_eq!(driver.cleanup_state(), Some(DmaCleanupState::DmaStopped));

        // Nach der Reparatur setzt release() beim offenen Schritt fort.
        iommu.fail_unmap = false;
        driver.release(&mut frames, &mut iommu).expect("Freigabe");
        assert_eq!(frames.free_pages(), 2);
        assert!(iommu.mappings().is_empty());
        assert_eq!(driver.cleanup_state(), Some(DmaCleanupState::Released));
    }

    #[test]
    fn nvme_008_failed_free_keeps_the_recovery_state() {
        let (mut driver, mut frames, mut iommu) = ready_driver();
        // Ein fremder Allokator kennt die Seiten nicht: die Freigabe scheitert.
        let mut fremd = FrameAllocator::new(0x2000_0000, 2).expect("Pool");
        assert_eq!(
            driver.release(&mut fremd, &mut iommu).unwrap_err(),
            NvmeDriverError::Cleanup(CleanupError::Free(DmaAllocError::NotOwned))
        );
        // Die Abbildung ist weg, die Seiten sind noch belegt.
        assert_eq!(driver.cleanup_state(), Some(DmaCleanupState::Unmapped));
        assert!(driver.admin_memory().is_some());
        // Die Abbildung ist bereits aufgehoben und wird nicht erneut aufgehoben.
        assert!(iommu.mappings(DOMAIN).expect("Abbildungen").is_empty());
        assert_eq!(frames.free_pages(), 0);

        // Der richtige Allokator gibt die Seiten zurueck.
        driver.release(&mut frames, &mut iommu).expect("Freigabe");
        assert_eq!(frames.free_pages(), 2);
        assert_eq!(driver.cleanup_state(), Some(DmaCleanupState::Released));
    }

    #[test]
    fn nvme_009_repeated_release_frees_nothing_twice() {
        let (mut driver, mut frames, mut iommu) = ready_driver();
        driver.release(&mut frames, &mut iommu).expect("Freigabe");
        assert_eq!(frames.free_pages(), 2);
        // Die zweite Freigabe findet nichts mehr und meldet keinen Fehler.
        driver
            .release(&mut frames, &mut iommu)
            .expect("zweite Freigabe");
        assert_eq!(frames.free_pages(), 2);
        assert!(driver.admin_memory().is_none());
    }

    #[test]
    fn nvme_010_controller_that_cannot_stop_keeps_the_memory() {
        let mut driver = driver_with(ControllerWindow::stuck());
        let mut frames = frames();
        let mut iommu = iommu();
        assert_eq!(
            driver
                .bring_up(&mut frames, &mut iommu, DEVICE, DOMAIN, IOVA)
                .unwrap_err(),
            NvmeDriverError::CleanupFailed {
                controller: NvmeControllerError::ControllerFatal,
                cleanup: CleanupError::Stop(NvmeControllerError::Timeout),
            }
        );
        // Ohne nachweislichen DMA-Stopp bleibt Speicher belegt und abgebildet.
        assert_eq!(frames.free_pages(), 0);
        assert!(driver.admin_memory().is_some());
        assert_eq!(iommu.mappings(DOMAIN).expect("Abbildungen").len(), 1);
        assert_eq!(
            driver.cleanup_state(),
            Some(DmaCleanupState::RecoveryRequired)
        );

        // Auch der Freigabeversuch kommt ohne Stopp nicht weiter.
        assert_eq!(
            driver.release(&mut frames, &mut iommu).unwrap_err(),
            NvmeDriverError::Cleanup(CleanupError::Stop(NvmeControllerError::Timeout))
        );
        assert_eq!(frames.free_pages(), 0);
        assert_eq!(iommu.mappings(DOMAIN).expect("Abbildungen").len(), 1);
    }
}
