// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
//! ShivaCore Kernel — Remote-Capability-Tickets (RCT) (Rust).
//!
//! Portiert remote_capability.py (Python, 08.07.2026) nach Rust.
//! Erlaubt es, eine Capability kryptographisch signiert an einen fremden
//! Knoten (DID) zu delegieren — ohne zentrale Vermittlungsinstanz.
//!
//! Eigenschaften:
//! - Signaturpruefung: jedes Ticket wird kryptographisch verifiziert
//! - Replay-Schutz: Nonce-Store verhindert Wiedereinspielung
//! - Delegationsketten: mehrstufige Delegation mit Attenuation
//! - Constraints: max_operations, deadline, energy_budget

use alloc::vec;
extern crate alloc;

use crate::revocation_store::{InMemoryRevocationStore, RevocationKey, RevocationStore};
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::did::{CryptoProvider, Did};
use shivacore::capability::Rights;

/// Fehler bei Ticket-Operationen
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketError {
    /// Die Signatur des Ausstellers passt nicht zum Inhalt.
    InvalidSignature,
    /// Das Ticket ist an eine andere DID adressiert.
    WrongSubject,
    /// Die Nonce wurde bereits eingeloest.
    Replay,
    /// Die Frist des Tickets ist abgelaufen.
    Expired,
    /// Das Ticket oder ein Eltern-Ticket wurde widerrufen.
    Revoked,
    /// Deadline ist nicht endlich oder negativ.
    InvalidDeadline,
    /// Der Aussteller des Kindtickets ist nicht der Subject des Elterntickets.
    ChainIssuerMismatch,
    /// Das Kindticket erweitert das Energie-Budget des Elterntickets.
    ChainEnergyBudgetExpanded,
    /// Die Einschraenkungen lassen keine Operation zu.
    ConstraintsTooStrict,
    /// Ein Glied der Kette verweist nicht auf seinen Vorgaenger.
    ChainBroken,
    /// Ein Glied der Kette erweitert die Rechte.
    ChainRightsExpanded,
    /// Ein Glied der Kette erlaubt mehr Operationen als sein Vorgaenger.
    ChainOpsExpanded,
    /// Ein Glied der Kette laeuft laenger als sein Vorgaenger.
    ChainDeadlineExtended,
    /// Ein Glied der Kette nennt eine andere Ressource als sein Vorgaenger.
    ResourceMismatch,
    /// Die Kette enthaelt kein Ticket.
    EmptyChain,
    /// Ein Ticket enthaelt unbekannte Capability-Rechtebits.
    InvalidRights,
    /// Der Eltern-Capability fehlt das Recht zur Delegation.
    NoDelegateRight,
    /// Das angefragte Kindrecht ist nach S-4 nicht delegierbar.
    NonDelegableRights,
    /// Die Zahl erlaubter Operationen ist erreicht; die Capability wird dabei widerrufen.
    MaxOperationsExceeded,
    /// Die Capability ist widerrufen.
    CapabilityRevoked,
    /// Der dauerhafte Revocation-Speicher ist nicht verfuegbar oder inkonsistent.
    RevocationStoreFailure,
}

/// Ressourcen-Deskriktor im Ticket
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceDescriptor {
    /// Art der Ressource.
    pub resource_type: String,
    /// Kennung der Ressource.
    pub resource_id: u64,
    /// Eingeraeumte Rechte als Bitmenge.
    pub rights: Rights,
}

/// Einschraenkungen fuer ein Ticket
#[derive(Debug, Clone, PartialEq)]
pub struct Constraints {
    /// Hoechstzahl erlaubter Operationen; 0 macht das Ticket unbrauchbar.
    pub max_operations: u32,
    /// Zeitpunkt, bis zu dem das Ticket gilt, in Sekunden seit der Epoche.
    pub deadline_unix: f64,
    /// Energiebudget in Mikrojoule, sofern gesetzt.
    pub energy_budget_uj: Option<u64>,
}

/// Remote-Capability-Ticket — kryptographisch signierte Delegation
#[derive(Debug, Clone)]
pub struct RemoteCapabilityTicket {
    /// Aussteller des Tickets.
    pub issuer_did: Did,
    /// Empfaenger; nur diese DID kann das Ticket einloesen.
    pub subject_did: Did,
    /// Ressource samt Rechten.
    pub resource: ResourceDescriptor,
    /// Einschraenkungen des Tickets.
    pub constraints: Constraints,
    /// Einmalwert gegen Wiedereinspielung.
    pub nonce: String,
    /// Signatur des Ausstellers ueber die signierte Nutzlast.
    pub issuer_signature: Vec<u8>,
    /// Nonce des Vorgaengertickets bei einer Delegationskette.
    pub parent_ticket_nonce: Option<String>,
}

/// Domain-Separation fuer Remote-Capability-Tickets, gleiche Konvention wie
/// `p2p_secure::DOMAIN_SEPARATION`. Ohne diesen Tag waere eine Ticket-Signatur
/// gegen Signaturen anderer Protokolle austauschbar.
pub const RCT_DOMAIN_SEPARATION: &[u8] = b"ATC-RCT-v1\0";

/// Laengenpraefix fuer variable Felder: sonst sind Feldgrenzen nicht eindeutig
/// und zwei verschiedene Tickets koennen dieselbe Signaturbasis haben.
fn push_field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

impl RemoteCapabilityTicket {
    /// Deterministische Byte-Repraesentation fuer Signatur/Verifikation.
    pub fn signing_payload(&self) -> Vec<u8> {
        let mut payload = Vec::new();
        payload.extend_from_slice(RCT_DOMAIN_SEPARATION);
        push_field(&mut payload, self.issuer_did.value.as_bytes());
        push_field(&mut payload, self.subject_did.value.as_bytes());
        push_field(&mut payload, self.resource.resource_type.as_bytes());
        payload.extend_from_slice(&self.resource.resource_id.to_le_bytes());
        // Rechte sind seit SC-006 16 Bit breit (SUBSCRIBE/ACK/SET_DEADLINE/
        // ACCESS kamen hinzu). Bis dahin war es ein Byte; Tickets aus der Zeit
        // davor haben eine andere Signatur-Basis und werden nicht mehr
        // gegengeprueft.
        payload.extend_from_slice(&self.resource.rights.bits().to_le_bytes());
        payload.extend_from_slice(&self.constraints.max_operations.to_le_bytes());
        // Deadline als ganzzahlige Mikrosekunden: f64 in einer Signaturbasis
        // bringt NaN und -0.0 mit und ist nicht byte-stabil. Gerundet wird von
        // Hand: `f64::round` setzt `std` voraus, dieser Crate ist `no_std`.
        let scaled = self.constraints.deadline_unix * 1_000_000.0;
        let deadline_us = if scaled < 0.0 {
            (scaled - 0.5) as i64
        } else {
            (scaled + 0.5) as i64
        };
        payload.extend_from_slice(&deadline_us.to_le_bytes());
        if let Some(eb) = self.constraints.energy_budget_uj {
            payload.extend_from_slice(&eb.to_le_bytes());
            payload.push(1);
        } else {
            payload.push(0);
        }
        push_field(&mut payload, self.nonce.as_bytes());
        if let Some(ref parent) = self.parent_ticket_nonce {
            push_field(&mut payload, parent.as_bytes());
            payload.push(1);
        } else {
            payload.push(0);
        }
        payload
    }
}

/// Erzeugt ein neues RCT nach strikter Rechtevalidierung.
pub fn try_issue_ticket<C: CryptoProvider>(
    issuer: &C,
    subject_did: Did,
    resource: ResourceDescriptor,
    constraints: Constraints,
    parent_ticket_nonce: Option<String>,
    nonce: String,
) -> Result<RemoteCapabilityTicket, TicketError> {
    Rights::try_from_bits(resource.rights.bits()).map_err(|_| TicketError::InvalidRights)?;
    // SIGN bleibt ohne versionierte, explizite Policy bereits bei Ausstellung
    // gesperrt; ein Ticket zu signieren, das jeder Resolver ablehnen muss,
    // waere ein irrefuehrender und nicht nutzbarer Grant.
    if resource.rights.has(Rights::SIGN) {
        return Err(TicketError::NonDelegableRights);
    }
    if !constraints.deadline_unix.is_finite() || constraints.deadline_unix < 0.0 {
        return Err(TicketError::InvalidDeadline);
    }
    if constraints.max_operations == 0 {
        return Err(TicketError::ConstraintsTooStrict);
    }
    let unsigned = RemoteCapabilityTicket {
        issuer_did: issuer.did().clone(),
        subject_did: subject_did.clone(),
        resource: resource.clone(),
        constraints: constraints.clone(),
        nonce: nonce.clone(),
        issuer_signature: Vec::new(),
        parent_ticket_nonce,
    };
    let signature = issuer.sign(&unsigned.signing_payload());
    Ok(RemoteCapabilityTicket {
        issuer_did: issuer.did().clone(),
        subject_did,
        resource,
        constraints,
        nonce,
        issuer_signature: signature,
        parent_ticket_nonce: unsigned.parent_ticket_nonce,
    })
}

/// Kompatibilitaetswrapper fuer vertrauenswuerdige interne Aufrufer.
/// Ungepruefte Rechtewerte muessen try_issue_ticket verwenden.
pub fn issue_ticket<C: CryptoProvider>(
    issuer: &C,
    subject_did: Did,
    resource: ResourceDescriptor,
    constraints: Constraints,
    parent_ticket_nonce: Option<String>,
    nonce: String,
) -> RemoteCapabilityTicket {
    try_issue_ticket(
        issuer,
        subject_did,
        resource,
        constraints,
        parent_ticket_nonce,
        nonce,
    )
    .expect("Ticket-Ausstellung mit ungueltigen Rechtebits")
}

/// Lokale Capability nach erfolgreicher Ticket-Einloesung
#[derive(Debug, Clone, PartialEq)]
pub struct LocalCap {
    /// Kennung der eingeloesten Capability, aus der Nonce gebildet.
    pub cap_id: String,
    /// Ressource samt Rechten.
    pub resource: ResourceDescriptor,
    /// Uebernommene Einschraenkungen.
    pub constraints: Constraints,
    /// Aussteller, der das Ticket signiert hat.
    pub issuer_did: Did,
    /// Bisher verbrauchte Operationen.
    pub operations_used: u32,
    /// True, sobald die Capability widerrufen ist.
    pub revoked: bool,
    /// Vollstaendige signierte Ticket-Abstammung, Root zuerst.
    pub lineage: Vec<RevocationKey>,
}

impl LocalCap {
    /// Capability ohne verbrauchte Operation, nicht widerrufen.
    pub fn new(
        cap_id: String,
        resource: ResourceDescriptor,
        constraints: Constraints,
        issuer_did: Did,
    ) -> Self {
        Self {
            cap_id,
            resource,
            constraints,
            issuer_did,
            operations_used: 0,
            revoked: false,
            lineage: Vec::new(),
        }
    }

    fn with_lineage(mut self, lineage: Vec<RevocationKey>) -> Self {
        self.lineage = lineage;
        self
    }

    /// Interner Zaehler; externe Aufrufer muessen den Resolver verwenden.
    fn consume_operation_local(&mut self) -> Result<(), TicketError> {
        if self.revoked {
            return Err(TicketError::CapabilityRevoked);
        }
        if self.operations_used >= self.constraints.max_operations {
            self.revoked = true;
            return Err(TicketError::MaxOperationsExceeded);
        }
        self.operations_used += 1;
        Ok(())
    }
}

/// Replay-Schutz: Nonce-Store
pub struct NonceStore {
    seen: BTreeSet<String>,
}

impl Default for NonceStore {
    fn default() -> Self {
        Self::new()
    }
}

impl NonceStore {
    /// Leerer Nonce-Speicher.
    pub fn new() -> Self {
        Self {
            seen: BTreeSet::new(),
        }
    }

    /// Gibt true zurueck wenn der Nonce NEU ist (und merkt ihn sich).
    /// false bei Replay-Versuch.
    pub fn check_and_record(&mut self, nonce: &str) -> bool {
        if self.seen.contains(nonce) {
            return false;
        }
        self.seen.insert(nonce.to_string());
        true
    }

    /// Prueft, ob ein Nonce bereits eingeloest wurde, ohne ihn zu veraendern.
    pub fn contains(&self, nonce: &str) -> bool {
        self.seen.contains(nonce)
    }
}

/// Remote-Capability-Resolver — laeuft als isolierter Userspace-Dienst
pub struct RemoteCapabilityResolver<S = InMemoryRevocationStore> {
    own_did: Did,
    nonces: NonceStore,
    revocation_store: S,
    current_time: f64,
}

impl RemoteCapabilityResolver<InMemoryRevocationStore> {
    /// Volatile resolver for tests and explicitly ephemeral use only.
    /// Production callers must inject BlockRevocationStore via with_store().
    pub fn new(own_did: Did) -> Self {
        Self::with_store(own_did, InMemoryRevocationStore::new())
            .expect("in-memory revocation store initialization")
    }
}

impl<S: RevocationStore> RemoteCapabilityResolver<S> {
    /// Creates a resolver with an injected store. BlockRevocationStore::open performs recovery.
    pub fn with_store(own_did: Did, revocation_store: S) -> Result<Self, TicketError> {
        Ok(Self {
            own_did,
            nonces: NonceStore::new(),
            revocation_store,
            current_time: 1_000_000.0,
        })
    }

    /// Returns the backing revocation store, consuming the resolver.
    pub fn into_store(self) -> S {
        self.revocation_store
    }

    /// Setzt die Zeit, gegen die Fristen geprueft werden.
    pub fn set_time(&mut self, t: f64) {
        self.current_time = t;
    }

    /// Legacy nonce-only revocation; deliberately global across issuers.
    /// Use try_revoke_ticket to observe durable-store failures.
    pub fn revoke_ticket(&mut self, nonce: &str) -> bool {
        self.try_revoke_ticket(nonce).unwrap_or(false)
    }

    /// Revokes the ticket identified by its nonce and persists the revocation.
    pub fn try_revoke_ticket(&mut self, nonce: &str) -> Result<bool, TicketError> {
        let key =
            RevocationKey::global_nonce(nonce).map_err(|_| TicketError::RevocationStoreFailure)?;
        self.revocation_store
            .revoke(&key)
            .map_err(|_| TicketError::RevocationStoreFailure)
    }

    /// Revokes exactly one issuer-scoped ticket identity.
    pub fn revoke_ticket_for(&mut self, issuer: &Did, nonce: &str) -> Result<bool, TicketError> {
        let key = RevocationKey::new(issuer.as_str(), nonce)
            .map_err(|_| TicketError::RevocationStoreFailure)?;
        self.revocation_store
            .revoke(&key)
            .map_err(|_| TicketError::RevocationStoreFailure)
    }

    /// Revalidates a previously derived capability against the durable parent chain.
    pub fn validate_capability(&self, cap: &LocalCap) -> Result<(), TicketError> {
        if cap.revoked || cap.lineage.is_empty() {
            return Err(TicketError::CapabilityRevoked);
        }
        let leaf = cap.lineage.last().ok_or(TicketError::CapabilityRevoked)?;
        if self
            .revocation_store
            .is_revoked_in_chain(leaf)
            .map_err(|_| TicketError::RevocationStoreFailure)?
        {
            return Err(TicketError::CapabilityRevoked);
        }
        Ok(())
    }

    /// The only supported operation-consumption path; checks every ancestor first.
    pub fn consume_operation(&self, cap: &mut LocalCap) -> Result<(), TicketError> {
        self.validate_capability(cap)?;
        cap.consume_operation_local()
    }

    /// Validiert ein eingehendes Ticket vollstaendig und erzeugt eine lokale Capability.
    pub fn resolve<C: CryptoProvider>(
        &mut self,
        ticket: &RemoteCapabilityTicket,
    ) -> Result<LocalCap, TicketError> {
        // Ein delegiertes Kindticket darf nicht ohne seine Elternkette
        // eingeloest werden: Sonst waere die Revocation eines Parents
        // durch direkten Aufruf von resolve() umgehbar.
        if ticket.parent_ticket_nonce.is_some() {
            return Err(TicketError::ChainBroken);
        }
        self.resolve_inner::<C>(ticket, None)
    }

    /// Interner Einloesepfad. Kettenaufrufer uebergeben die persistierte Abstammung.
    fn resolve_inner<C: CryptoProvider>(
        &mut self,
        ticket: &RemoteCapabilityTicket,
        lineage: Option<Vec<RevocationKey>>,
    ) -> Result<LocalCap, TicketError> {
        // 1. Signatur pruefen
        if !C::verify(
            &ticket.issuer_did,
            &ticket.signing_payload(),
            &ticket.issuer_signature,
        ) {
            return Err(TicketError::InvalidSignature);
        }
        // 2. Rechtebits nach erfolgreicher Signatur strikt validieren.
        Rights::try_from_bits(ticket.resource.rights.bits())
            .map_err(|_| TicketError::InvalidRights)?;
        // Ohne explizite Policy darf ein eingelöstes Ticket keine
        // Delegations-, Verwaltungs-, Audit- oder Signaturvollmacht erzeugen.
        let forbidden = Rights::DELEGATE | Rights::MANAGE | Rights::AUDIT | Rights::SIGN;
        if (ticket.resource.rights.0 & forbidden.0) != 0 {
            return Err(TicketError::NonDelegableRights);
        }

        // 3. Subject und Ticketidentitaet pruefen.
        if ticket.subject_did != self.own_did {
            return Err(TicketError::WrongSubject);
        }
        let key = RevocationKey::new(ticket.issuer_did.as_str(), &ticket.nonce)
            .map_err(|_| TicketError::RevocationStoreFailure)?;
        let lineage = match lineage {
            Some(keys) => keys,
            None => {
                self.revocation_store
                    .register_ticket(&key, None)
                    .map_err(|_| TicketError::RevocationStoreFailure)?;
                vec![key.clone()]
            }
        };
        let leaf = lineage.last().ok_or(TicketError::ChainBroken)?;
        if self
            .revocation_store
            .is_revoked_in_chain(leaf)
            .map_err(|_| TicketError::RevocationStoreFailure)?
        {
            return Err(TicketError::Revoked);
        }
        // 4. Replay-Schutz
        if !self.nonces.check_and_record(&ticket.nonce) {
            return Err(TicketError::Replay);
        }
        // 6. Deadline pruefen
        if !ticket.constraints.deadline_unix.is_finite() || ticket.constraints.deadline_unix < 0.0 {
            return Err(TicketError::InvalidDeadline);
        }
        if self.current_time > ticket.constraints.deadline_unix {
            return Err(TicketError::Expired);
        }
        // 7. Constraints pruefen
        if ticket.constraints.max_operations == 0 {
            return Err(TicketError::ConstraintsTooStrict);
        }

        Ok(LocalCap::new(
            format!("rct-{}", ticket.nonce),
            ticket.resource.clone(),
            ticket.constraints.clone(),
            ticket.issuer_did.clone(),
        )
        .with_lineage(lineage))
    }

    /// Mehrstufige Delegation (Bob -> Charlie -> Alice).
    /// Jedes Ticket muss gueltig sein UND darf Rechte nur einschraenken (Attenuation).
    pub fn resolve_chain<C: CryptoProvider>(
        &mut self,
        chain: &[RemoteCapabilityTicket],
    ) -> Result<LocalCap, TicketError> {
        if chain.is_empty() {
            return Err(TicketError::EmptyChain);
        }

        // 1. Signaturen aller Kettenglieder vor jeder Rechteauswertung pruefen.
        for ticket in chain {
            if !C::verify(
                &ticket.issuer_did,
                &ticket.signing_payload(),
                &ticket.issuer_signature,
            ) {
                return Err(TicketError::InvalidSignature);
            }
        }

        // 2. Rechtebits und Zeit-/Constraint-Grundlagen aller Kettenglieder pruefen.
        for ticket in chain {
            Rights::try_from_bits(ticket.resource.rights.bits())
                .map_err(|_| TicketError::InvalidRights)?;
            if !ticket.constraints.deadline_unix.is_finite()
                || ticket.constraints.deadline_unix < 0.0
            {
                return Err(TicketError::InvalidDeadline);
            }
            if ticket.constraints.max_operations == 0 {
                return Err(TicketError::ConstraintsTooStrict);
            }
        }

        // 3. Kettenintegritaet pruefen (Attenuation).
        if chain[0].parent_ticket_nonce.is_some() {
            return Err(TicketError::ChainBroken);
        }
        for i in 1..chain.len() {
            let parent = &chain[i - 1];
            let child = &chain[i];

            // Kettenbruch und Identitaetsbindung zwischen Parent-Subject und Child-Issuer.
            if child.parent_ticket_nonce.as_deref() != Some(&parent.nonce) {
                return Err(TicketError::ChainBroken);
            }
            if child.issuer_did != parent.subject_did {
                return Err(TicketError::ChainIssuerMismatch);
            }
            // Andere Ressource
            if child.resource.resource_type != parent.resource.resource_type
                || child.resource.resource_id != parent.resource.resource_id
            {
                return Err(TicketError::ResourceMismatch);
            }
            // S-4/I-2/I-6/I-7: nicht delegierbare Rechte zuerst klassifizieren.
            // Das gilt auch dann, wenn das verbotene Recht zugleich eine
            // Erweiterung gegenueber dem Parent darstellt.
            let forbidden = Rights::DELEGATE | Rights::MANAGE | Rights::AUDIT | Rights::SIGN;
            if (child.resource.rights.0 & forbidden.0) != 0 {
                return Err(TicketError::NonDelegableRights);
            }
            // Rechte erweitert (I-1).
            if (child.resource.rights.0 & !parent.resource.rights.0) != 0 {
                return Err(TicketError::ChainRightsExpanded);
            }
            // Delegation setzt DELEGATE im Eltern-Ticket voraus.
            if !parent.resource.rights.has(Rights::DELEGATE) {
                return Err(TicketError::NoDelegateRight);
            }
            // max_operations erweitert
            if child.constraints.max_operations > parent.constraints.max_operations {
                return Err(TicketError::ChainOpsExpanded);
            }
            // Deadline erweitert
            if child.constraints.deadline_unix > parent.constraints.deadline_unix {
                return Err(TicketError::ChainDeadlineExtended);
            }
            match (
                parent.constraints.energy_budget_uj,
                child.constraints.energy_budget_uj,
            ) {
                (Some(_), None) => return Err(TicketError::ChainEnergyBudgetExpanded),
                (Some(parent_budget), Some(child_budget)) if child_budget > parent_budget => {
                    return Err(TicketError::ChainEnergyBudgetExpanded);
                }
                _ => {}
            }
        }

        // 4. Alle Nonces der Kette muessen neu und untereinander eindeutig sein.
        let mut chain_nonces = BTreeSet::new();
        for ticket in chain {
            if self.nonces.contains(&ticket.nonce) || !chain_nonces.insert(ticket.nonce.clone()) {
                return Err(TicketError::Replay);
            }
        }

        // 5. Vorab pruefen, damit Parent-Nonces nur bei einer ansonsten
        // gueltigen Kette verbraucht werden.
        let final_ticket = &chain[chain.len() - 1];
        if final_ticket.subject_did != self.own_did {
            return Err(TicketError::WrongSubject);
        }
        if !final_ticket.constraints.deadline_unix.is_finite()
            || final_ticket.constraints.deadline_unix < 0.0
        {
            return Err(TicketError::InvalidDeadline);
        }
        if self.current_time > final_ticket.constraints.deadline_unix {
            return Err(TicketError::Expired);
        }
        if final_ticket.constraints.max_operations == 0 {
            return Err(TicketError::ConstraintsTooStrict);
        }

        // Abstammung dauerhaft registrieren, bevor eine lokale Capability entsteht.
        let mut lineage: Vec<RevocationKey> = Vec::with_capacity(chain.len());
        for (index, ticket) in chain.iter().enumerate() {
            let key = RevocationKey::new(ticket.issuer_did.as_str(), &ticket.nonce)
                .map_err(|_| TicketError::RevocationStoreFailure)?;
            let parent = if index == 0 {
                None
            } else {
                lineage.get(index - 1)
            };
            self.revocation_store
                .register_ticket(&key, parent)
                .map_err(|_| TicketError::RevocationStoreFailure)?;
            if self
                .revocation_store
                .is_revoked_in_chain(&key)
                .map_err(|_| TicketError::RevocationStoreFailure)?
            {
                return Err(TicketError::Revoked);
            }
            lineage.push(key);
        }

        // Parent-Tickets sind nach erfolgreicher, persistierter Delegation verbraucht.
        for ticket in &chain[..chain.len() - 1] {
            self.nonces.check_and_record(&ticket.nonce);
        }

        // Das letzte Ticket traegt die vollstaendige Abstammung in die LocalCap.
        self.resolve_inner::<C>(final_ticket, Some(lineage))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::did::SoftwareSigner;

    fn alice() -> SoftwareSigner {
        SoftwareSigner::new("alice")
    }
    fn bob() -> SoftwareSigner {
        SoftwareSigner::new("bob")
    }
    fn charlie() -> SoftwareSigner {
        SoftwareSigner::new("charlie")
    }

    fn make_resource() -> ResourceDescriptor {
        ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x1000,
            rights: Rights::READ | Rights::WRITE,
        }
    }

    fn make_delegating_resource() -> ResourceDescriptor {
        ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x1000,
            rights: Rights::READ | Rights::WRITE | Rights::DELEGATE,
        }
    }

    fn make_constraints(max_ops: u32, deadline: f64) -> Constraints {
        Constraints {
            max_operations: max_ops,
            deadline_unix: deadline,
            energy_budget_uj: None,
        }
    }

    #[test]
    fn test_issue_and_resolve_ticket() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());

        let ticket = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-1".to_string(),
        );

        let cap = resolver.resolve::<SoftwareSigner>(&ticket).unwrap();
        assert_eq!(cap.cap_id, "rct-nonce-1");
        assert_eq!(cap.operations_used, 0);
        assert!(!cap.revoked);
    }

    #[test]
    fn child_ticket_cannot_bypass_parent_chain_revocation_checks() {
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        let child = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(5, 2_000_000.0),
            Some("parent-nonce".to_string()),
            "child-nonce".to_string(),
        );
        assert_eq!(
            resolver.resolve::<SoftwareSigner>(&child),
            Err(TicketError::ChainBroken)
        );
    }

    #[test]
    fn test_invalid_signature_rejected() {
        let alice = alice();
        let bob = bob();
        let eve = SoftwareSigner::new("eve");
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());

        // Eve signiert, behauptet aber Alice zu sein (unmoeglich ohne Alice's Key)
        let ticket = issue_ticket(
            &eve,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-2".to_string(),
        );

        // Manuell Issuer-DID auf Alice setzen (Forge-Versuch)
        let mut forged = ticket.clone();
        forged.issuer_did = alice.did().clone();

        let result = resolver.resolve::<SoftwareSigner>(&forged);
        assert_eq!(result, Err(TicketError::InvalidSignature));
    }

    #[test]
    fn test_ticket_issuer_rejects_unknown_rights_before_signing() {
        let alice = alice();
        let bob = bob();
        let result = try_issue_ticket(
            &alice,
            bob.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights(0x2000),
            },
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-invalid-issue".to_string(),
        );
        assert!(matches!(result, Err(TicketError::InvalidRights)));
    }

    #[test]
    fn test_issuer_rejects_sign_without_explicit_policy() {
        let alice = alice();
        let bob = bob();
        let mut resource = make_resource();
        resource.rights = Rights::READ | Rights::SIGN;
        assert!(matches!(
            try_issue_ticket::<SoftwareSigner>(
                &alice,
                bob.did().clone(),
                resource,
                make_constraints(10, 2_000_000.0),
                None,
                "nonce-sign-without-policy".to_string(),
            ),
            Err(TicketError::NonDelegableRights)
        ));
    }

    #[test]
    fn test_unknown_rights_rejected_after_signature_verification() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());
        // Simuliert ein bereits signiertes, aber nicht normkonformes Fremdticket.
        let mut ticket = RemoteCapabilityTicket {
            issuer_did: alice.did().clone(),
            subject_did: bob.did().clone(),
            resource: ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights(0x2000),
            },
            constraints: make_constraints(10, 2_000_000.0),
            nonce: "nonce-unknown-rights".to_string(),
            issuer_signature: Vec::new(),
            parent_ticket_nonce: None,
        };
        ticket.issuer_signature = alice.sign(&ticket.signing_payload());
        assert_eq!(
            resolver.resolve::<SoftwareSigner>(&ticket),
            Err(TicketError::InvalidRights)
        );
    }

    #[test]
    fn test_parent_ticket_cannot_be_replayed_for_another_child() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-parent-once".to_string(),
        );
        let child = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(5, 1_500_000.0),
            Some("nonce-parent-once".to_string()),
            "nonce-child-once".to_string(),
        );
        resolver
            .resolve_chain::<SoftwareSigner>(&[parent.clone(), child])
            .unwrap();

        let second_child = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(5, 1_500_000.0),
            Some("nonce-parent-once".to_string()),
            "nonce-child-second".to_string(),
        );
        assert_eq!(
            resolver.resolve_chain::<SoftwareSigner>(&[parent, second_child]),
            Err(TicketError::Replay)
        );
    }

    #[test]
    fn test_revoked_ticket_blocks_direct_redemption() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());
        let ticket = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-revoked".to_string(),
        );
        assert!(resolver.revoke_ticket("nonce-revoked"));
        assert_eq!(
            resolver.resolve::<SoftwareSigner>(&ticket),
            Err(TicketError::Revoked)
        );
    }

    #[test]
    fn test_revoked_parent_ticket_blocks_chain_redemption() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-parent-revoked".to_string(),
        );
        let child = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(5, 1_500_000.0),
            Some("nonce-parent-revoked".to_string()),
            "nonce-child-revoked".to_string(),
        );
        resolver.revoke_ticket("nonce-parent-revoked");
        assert_eq!(
            resolver.resolve_chain::<SoftwareSigner>(&[parent, child]),
            Err(TicketError::Revoked)
        );
    }

    #[test]
    fn durable_parent_revocation_survives_resolver_restart_and_invalidates_derived_cap() {
        use crate::revocation_store::BlockRevocationStore;
        use globus_devices::block::{BlockGeometry, MemoryBlockDevice};

        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let device = MemoryBlockDevice::new(BlockGeometry {
            block_size: 512,
            block_count: 32,
        })
        .unwrap();
        let store = BlockRevocationStore::format(device, 4, 20).unwrap();
        let mut resolver =
            RemoteCapabilityResolver::with_store(charlie.did().clone(), store).unwrap();

        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "durable-parent".to_string(),
        );
        let child = issue_ticket(
            &bob,
            charlie.did().clone(),
            make_resource(),
            make_constraints(5, 1_500_000.0),
            Some("durable-parent".to_string()),
            "durable-child".to_string(),
        );
        let mut derived = resolver
            .resolve_chain::<SoftwareSigner>(&[parent, child])
            .unwrap();

        // Simulate process restart: close resolver, reopen the same block range and recover.
        let device = resolver.into_store().into_device();
        let store = BlockRevocationStore::open(device, 4, 20).unwrap();
        let mut after_restart =
            RemoteCapabilityResolver::with_store(charlie.did().clone(), store).unwrap();

        // Revoke the parent after the child capability has already been derived.
        assert!(
            after_restart
                .revoke_ticket_for(alice.did(), "durable-parent")
                .unwrap()
        );
        let device = after_restart.into_store().into_device();

        // Simulate another restart after the durable revoke commit.
        let store = BlockRevocationStore::open(device, 4, 20).unwrap();
        let recovered = RemoteCapabilityResolver::with_store(charlie.did().clone(), store).unwrap();
        assert_eq!(
            recovered.consume_operation(&mut derived),
            Err(TicketError::CapabilityRevoked)
        );
    }

    #[test]
    fn test_wrong_subject_rejected() {
        let alice = alice();
        let bob = bob();
        // Resolver ist Bob, aber Ticket ist fuer Charlie
        let charlie_did = charlie().did().clone();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());

        let ticket = issue_ticket(
            &alice,
            charlie_did,
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-3".to_string(),
        );

        let result = resolver.resolve::<SoftwareSigner>(&ticket);
        assert_eq!(result, Err(TicketError::WrongSubject));
    }

    #[test]
    fn test_replay_protection() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());

        let ticket = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-replay".to_string(),
        );

        // Erste Einloesung: OK
        assert!(resolver.resolve::<SoftwareSigner>(&ticket).is_ok());
        // Zweite Einloesung (gleicher Nonce): Replay
        let result = resolver.resolve::<SoftwareSigner>(&ticket);
        assert_eq!(result, Err(TicketError::Replay));
    }

    #[test]
    fn test_expired_ticket_rejected() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());
        resolver.set_time(3_000_000.0); // Zeit nach Deadline

        let ticket = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 1_000_000.0),
            None,
            "nonce-exp".to_string(),
        );

        let result = resolver.resolve::<SoftwareSigner>(&ticket);
        assert_eq!(result, Err(TicketError::Expired));
    }

    #[test]
    fn test_constraints_too_strict() {
        let alice = alice();
        let bob = bob();
        let result = try_issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(0, 2_000_000.0),
            None,
            "nonce-strict".to_string(),
        );
        assert!(matches!(result, Err(TicketError::ConstraintsTooStrict)));
    }

    #[test]
    fn test_non_finite_deadline_rejected_before_signing() {
        let alice = alice();
        let bob = bob();
        let result = try_issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, f64::NAN),
            None,
            "nonce-invalid-deadline".to_string(),
        );
        assert!(matches!(result, Err(TicketError::InvalidDeadline)));
    }

    #[test]
    fn test_local_cap_consumption() {
        let alice = alice();
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());
        let ticket = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(3, 2_000_000.0),
            None,
            "nonce-consume".to_string(),
        );
        let mut cap = resolver.resolve::<SoftwareSigner>(&ticket).unwrap();

        assert!(resolver.consume_operation(&mut cap).is_ok());
        assert_eq!(cap.operations_used, 1);
        assert!(resolver.consume_operation(&mut cap).is_ok());
        assert_eq!(cap.operations_used, 2);
        assert!(resolver.consume_operation(&mut cap).is_ok());
        assert_eq!(cap.operations_used, 3);
        // 4. Operation: ueberschritten
        let result = resolver.consume_operation(&mut cap);
        assert_eq!(result, Err(TicketError::MaxOperationsExceeded));
        assert!(cap.revoked);
        // Nach Widerruf: weitere Operationen blockiert
        let result = resolver.consume_operation(&mut cap);
        assert_eq!(result, Err(TicketError::CapabilityRevoked));
    }

    #[test]
    fn test_delegation_chain_alice_bob_charlie() {
        // Alice -> Bob -> Charlie (Delegationskette)
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        // Ticket 1: Alice -> Bob (volle Rechte, 100 Ops)
        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(100, 2_000_000.0),
            None,
            "nonce-t1".to_string(),
        );

        // Ticket 2: Bob -> Charlie (eingeschraenkte Rechte: nur READ, 50 Ops)
        let attenuated_resource = ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x1000,
            rights: Rights::READ, // Nur READ, nicht WRITE/DELEGATE
        };
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            attenuated_resource,
            make_constraints(50, 1_500_000.0),
            Some("nonce-t1".to_string()),
            "nonce-t2".to_string(),
        );

        let chain = vec![t1, t2];
        let cap = resolver.resolve_chain::<SoftwareSigner>(&chain).unwrap();
        assert_eq!(cap.cap_id, "rct-nonce-t2");
        assert_eq!(cap.constraints.max_operations, 50);
    }

    #[test]
    fn test_chain_broken_nonce() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(100, 2_000_000.0),
            None,
            "nonce-real-1".to_string(),
        );
        // t2 referenziert falschen Parent-Nonce
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            make_resource(),
            make_constraints(50, 1_500_000.0),
            Some("nonce-WRONG".to_string()),
            "nonce-real-2".to_string(),
        );

        let result = resolver.resolve_chain::<SoftwareSigner>(&[t1, t2]);
        assert_eq!(result, Err(TicketError::ChainBroken));
    }

    #[test]
    fn test_chain_rejects_unrelated_child_issuer() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let dave = SoftwareSigner::new("dave");
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-issuer-parent".to_string(),
        );
        let child = issue_ticket(
            &dave,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(5, 1_500_000.0),
            Some("nonce-issuer-parent".to_string()),
            "nonce-issuer-child".to_string(),
        );
        assert_eq!(
            resolver.resolve_chain::<SoftwareSigner>(&[parent, child]),
            Err(TicketError::ChainIssuerMismatch)
        );
    }

    #[test]
    fn test_chain_rights_expansion_rejected() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        // Alice gibt Bob nur READ
        let limited = ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x1000,
            rights: Rights::READ,
        };
        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            limited,
            make_constraints(100, 2_000_000.0),
            None,
            "nonce-lim-1".to_string(),
        );
        // Bob versucht, Charlie READ+WRITE zu geben (Rechte-Erweiterung!)
        let expanded = ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x1000,
            rights: Rights::READ | Rights::WRITE, // Erweiterung!
        };
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            expanded,
            make_constraints(50, 1_500_000.0),
            Some("nonce-lim-1".to_string()),
            "nonce-lim-2".to_string(),
        );

        let result = resolver.resolve_chain::<SoftwareSigner>(&[t1, t2]);
        assert_eq!(result, Err(TicketError::ChainRightsExpanded));
    }

    #[test]
    fn test_chain_rejects_non_delegable_child_rights() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        // The parent needs DELEGATE for the chain, but must not request SIGN:
        // SIGN issuance is rejected before a ticket can be constructed.
        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "s4-parent".to_string(),
        );
        for (index, forbidden) in [Rights::DELEGATE, Rights::MANAGE, Rights::AUDIT]
            .into_iter()
            .enumerate()
        {
            let child = issue_ticket(
                &bob,
                charlie.did().clone(),
                ResourceDescriptor {
                    resource_type: "MEMORY".to_string(),
                    resource_id: 0x1000,
                    rights: Rights::READ | forbidden,
                },
                make_constraints(5, 1_500_000.0),
                Some("s4-parent".to_string()),
                format!("s4-child-{index}"),
            );
            assert_eq!(
                resolver.resolve_chain::<SoftwareSigner>(&[parent.clone(), child]),
                Err(TicketError::NonDelegableRights)
            );
        }

        // SIGN is denied at issuance, not later during chain resolution.
        let sign_result = try_issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ | Rights::SIGN,
            },
            make_constraints(5, 1_500_000.0),
            Some("s4-parent".to_string()),
            "s4-child-sign".to_string(),
        );
        assert!(matches!(sign_result, Err(TicketError::NonDelegableRights)));
    }

    #[test]
    fn test_chain_ops_expansion_rejected() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-ops-1".to_string(),
        );
        // Bob versucht, Charlie 50 Ops zu geben (mehr als Alice's 10!)
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(50, 1_500_000.0),
            Some("nonce-ops-1".to_string()),
            "nonce-ops-2".to_string(),
        );

        let result = resolver.resolve_chain::<SoftwareSigner>(&[t1, t2]);
        assert_eq!(result, Err(TicketError::ChainOpsExpanded));
    }

    #[test]
    fn test_chain_energy_budget_expansion_rejected() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());
        let mut parent_constraints = make_constraints(10, 2_000_000.0);
        parent_constraints.energy_budget_uj = Some(100);
        let parent = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            parent_constraints,
            None,
            "nonce-energy-parent".to_string(),
        );
        let mut child_constraints = make_constraints(5, 1_500_000.0);
        child_constraints.energy_budget_uj = Some(101);
        let child = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            child_constraints,
            Some("nonce-energy-parent".to_string()),
            "nonce-energy-child".to_string(),
        );
        assert_eq!(
            resolver.resolve_chain::<SoftwareSigner>(&[parent, child]),
            Err(TicketError::ChainEnergyBudgetExpanded)
        );
    }

    #[test]
    fn test_chain_deadline_extension_rejected() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(100, 1_000_000.0),
            None,
            "nonce-dl-1".to_string(),
        );
        // Bob versucht, Charlie eine laengere Deadline zu geben
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(50, 2_000_000.0), // laenger!
            Some("nonce-dl-1".to_string()),
            "nonce-dl-2".to_string(),
        );

        let result = resolver.resolve_chain::<SoftwareSigner>(&[t1, t2]);
        assert_eq!(result, Err(TicketError::ChainDeadlineExtended));
    }

    #[test]
    fn test_chain_resource_mismatch_rejected() {
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let mut resolver = RemoteCapabilityResolver::new(charlie.did().clone());

        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(100, 2_000_000.0),
            None,
            "nonce-res-1".to_string(),
        );
        // Bob versucht, Ticket fuer eine ANDERE Ressource
        let other_resource = ResourceDescriptor {
            resource_type: "MEMORY".to_string(),
            resource_id: 0x2000, // Andere Resource-ID!
            rights: Rights::READ,
        };
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            other_resource,
            make_constraints(50, 1_500_000.0),
            Some("nonce-res-1".to_string()),
            "nonce-res-2".to_string(),
        );

        let result = resolver.resolve_chain::<SoftwareSigner>(&[t1, t2]);
        assert_eq!(result, Err(TicketError::ResourceMismatch));
    }

    #[test]
    fn test_empty_chain_rejected() {
        let bob = bob();
        let mut resolver = RemoteCapabilityResolver::new(bob.did().clone());
        let result = resolver.resolve_chain::<SoftwareSigner>(&[]);
        assert_eq!(result, Err(TicketError::EmptyChain));
    }

    #[test]
    fn test_signing_payload_deterministic() {
        let alice = alice();
        let bob = bob();
        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-det".to_string(),
        );
        let t2 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_resource(),
            make_constraints(10, 2_000_000.0),
            None,
            "nonce-det".to_string(),
        );
        // Gleiche Parameter → gleiche Payload
        assert_eq!(t1.signing_payload(), t2.signing_payload());
    }

    #[test]
    fn test_three_hop_delegation_is_rejected_without_subdelegation_right() {
        // Alice -> Bob -> Charlie -> Dave (3-Hop Kette)
        let alice = alice();
        let bob = bob();
        let charlie = charlie();
        let dave = SoftwareSigner::new("dave");
        let mut resolver = RemoteCapabilityResolver::new(dave.did().clone());

        // Alice -> Bob (100 ops, all rights)
        let t1 = issue_ticket(
            &alice,
            bob.did().clone(),
            make_delegating_resource(),
            make_constraints(100, 2_000_000.0),
            None,
            "hop-1".to_string(),
        );
        // Bob -> Charlie (50 ops, READ only)
        let t2 = issue_ticket(
            &bob,
            charlie.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(50, 1_800_000.0),
            Some("hop-1".to_string()),
            "hop-2".to_string(),
        );
        // Charlie -> Dave (10 ops, READ only)
        let t3 = issue_ticket(
            &charlie,
            dave.did().clone(),
            ResourceDescriptor {
                resource_type: "MEMORY".to_string(),
                resource_id: 0x1000,
                rights: Rights::READ,
            },
            make_constraints(10, 1_500_000.0),
            Some("hop-2".to_string()),
            "hop-3".to_string(),
        );

        let chain = vec![t1, t2, t3];
        assert_eq!(
            resolver.resolve_chain::<SoftwareSigner>(&chain),
            Err(TicketError::NoDelegateRight)
        );
    }
}

#[cfg(test)]
mod rct_signature_contract {
    use super::*;
    use crate::did::SoftwareSigner;

    fn ticket(issuer: &str, subject: &str, deadline: f64) -> RemoteCapabilityTicket {
        RemoteCapabilityTicket {
            issuer_did: Did::new(issuer),
            subject_did: Did::new(subject),
            resource: ResourceDescriptor {
                resource_type: "ipc".to_string(),
                resource_id: 7,
                rights: Rights::READ,
            },
            constraints: Constraints {
                max_operations: 10,
                deadline_unix: deadline,
                energy_budget_uj: None,
            },
            nonce: "n1".to_string(),
            issuer_signature: vec![],
            parent_ticket_nonce: None,
        }
    }

    #[test]
    fn rights_field_keeps_two_byte_little_endian_encoding() {
        let mut t = ticket("i", "s", 1.0);
        t.resource.resource_type = "ipc".to_string();
        t.resource.rights = Rights::ACCESS | Rights::SIGN;
        let payload = t.signing_payload();
        // 4+1 issuer, 4+1 subject, 4+3 resource type, 8-byte resource id.
        let rights_offset = RCT_DOMAIN_SEPARATION.len() + 5 + 5 + 7 + 8;
        assert_eq!(
            &payload[rights_offset..rights_offset + 2],
            &(0x1100u16).to_le_bytes()
        );
    }

    #[test]
    fn signing_payload_matches_two_byte_rights_golden_vector() {
        let mut t = ticket("i", "s", 1.0);
        t.resource.rights = Rights::ACCESS | Rights::SIGN;
        let payload = t.signing_payload();
        let expected: [u8; 58] = [
            0x41, 0x54, 0x43, 0x2D, 0x52, 0x43, 0x54, 0x2D, 0x76, 0x31, 0x00, 0x01, 0x00, 0x00,
            0x00, 0x69, 0x01, 0x00, 0x00, 0x00, 0x73, 0x03, 0x00, 0x00, 0x00, 0x69, 0x70, 0x63,
            0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x0A, 0x00, 0x00, 0x00,
            0x40, 0x42, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x6E,
            0x31, 0x00,
        ];
        assert_eq!(payload.as_slice(), &expected);
    }

    #[test]
    fn signed_ticket_matches_software_signer_golden_vector() {
        let signer = SoftwareSigner::new("i");
        let mut t = ticket(signer.did().as_str(), "s", 1.0);
        t.resource.rights = Rights::ACCESS | Rights::SIGN;
        let payload = t.signing_payload();
        let signature = signer.sign(&payload);
        let expected: [u8; 75] = [
            0x28, 0x3D, 0x2A, 0x44, 0x3B, 0x2A, 0x3D, 0x44, 0x1F, 0x58, 0x69, 0x79, 0x69, 0x69,
            0x69, 0x0D, 0x00, 0x0D, 0x53, 0x1A, 0x01, 0x00, 0x1F, 0x08, 0x0A, 0x06, 0x1B, 0x0C,
            0x53, 0x5F, 0x50, 0x68, 0x69, 0x69, 0x69, 0x1A, 0x6A, 0x69, 0x69, 0x69, 0x00, 0x19,
            0x0A, 0x6E, 0x69, 0x69, 0x69, 0x69, 0x69, 0x69, 0x69, 0x69, 0x78, 0x63, 0x69, 0x69,
            0x69, 0x29, 0x2B, 0x66, 0x69, 0x69, 0x69, 0x69, 0x69, 0x69, 0x6B, 0x69, 0x69, 0x69,
            0x07, 0x58, 0x69, 0x36, 0x39,
        ];
        assert_eq!(signature.as_slice(), &expected);
        assert!(SoftwareSigner::verify(signer.did(), &payload, &signature));
    }

    #[test]
    fn payload_carries_domain_separation() {
        let p = ticket("did:shivacore:aa", "did:shivacore:bb", 1.0).signing_payload();
        assert!(
            p.starts_with(RCT_DOMAIN_SEPARATION),
            "Ticket-Signaturen brauchen einen Domain-Tag"
        );
    }

    #[test]
    fn shifted_field_boundaries_do_not_collide() {
        // Ohne Laengenpraefix ergaben diese beiden Tickets identische Bytes:
        // "AB" + "C" == "A" + "BC". Mit Laengenpraefix nicht mehr.
        let a = ticket("AB", "C", 1.0).signing_payload();
        let b = ticket("A", "BC", 1.0).signing_payload();
        assert_ne!(a, b, "Feldgrenzen muessen eindeutig sein");

        let mut naive = Vec::new();
        naive.extend_from_slice(b"AB");
        naive.extend_from_slice(b"C");
        let mut naive2 = Vec::new();
        naive2.extend_from_slice(b"A");
        naive2.extend_from_slice(b"BC");
        assert_eq!(naive, naive2, "Beleg fuer die alte Ambiguitaet");
    }

    #[test]
    fn deadline_is_encoded_stably() {
        // -0.0 und 0.0 sind derselbe Zeitpunkt und muessen dieselben Bytes
        // ergeben; rohe f64-Bytes haetten sich unterschieden.
        assert_eq!(
            ticket("i", "s", -0.0).signing_payload(),
            ticket("i", "s", 0.0).signing_payload()
        );
        // Sub-Mikrosekunden-Rauschen darf die Signaturbasis nicht kippen.
        assert_eq!(
            ticket("i", "s", 1.5).signing_payload(),
            ticket("i", "s", 1.5000000001).signing_payload()
        );
        assert_ne!(
            ticket("i", "s", 1.5).signing_payload(),
            ticket("i", "s", 1.6).signing_payload()
        );
    }

    #[test]
    fn different_nonces_stay_distinct() {
        let mut t = ticket("i", "s", 1.0);
        let a = t.signing_payload();
        t.nonce = "n2".to_string();
        assert_ne!(a, t.signing_payload());
    }
}
