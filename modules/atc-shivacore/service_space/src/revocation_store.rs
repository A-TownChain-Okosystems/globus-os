//! Durable revocation journal for remote capabilities.
//!
//! The block-backed implementation uses an append-only, versioned log. A successful
//! mutation is acknowledged only after the device flushes it and a read-back verifies
//! the record. A torn/corrupt log or unsupported flush fails closed.
//!
//! The storage range must be reserved exclusively. Callers must serialize writers and
//! protect the device against rollback/replacement. Checksums detect accidental corruption;
//! they are not an authenticity mechanism.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use globus_devices::block::{BlockDevice, BlockRequest};

const MAGIC: &[u8; 8] = b"ATCRV001";
const SUPER_MAGIC: &[u8; 8] = b"ATCRVSB1";
const VERSION: u16 = 1;
const HEADER_LEN: usize = 28;
const CHECKSUM_LEN: usize = 4;
const KIND_TICKET: u8 = 1;
const KIND_REVOKE: u8 = 2;
const MAX_KEY_FIELD: usize = 96;

/// Stable identity for a ticket. Nonces are scoped to their issuer DID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RevocationKey {
    /// DID of the ticket issuer; empty only for a global nonce key.
    pub issuer_did: String,
    /// Ticket nonce scoped to the issuer DID.
    pub nonce: String,
}

impl RevocationKey {
    /// Creates a validated issuer-scoped revocation key.
    pub fn new(issuer_did: &str, nonce: &str) -> Result<Self, RevocationStoreError> {
        if issuer_did.is_empty()
            || issuer_did.len() > MAX_KEY_FIELD
            || nonce.is_empty()
            || nonce.len() > MAX_KEY_FIELD
        {
            return Err(RevocationStoreError::InvalidKey);
        }
        Ok(Self {
            issuer_did: issuer_did.to_string(),
            nonce: nonce.to_string(),
        })
    }

    /// Compatibility key for nonce-only revocation; it revokes that nonce for every issuer.
    pub fn global_nonce(nonce: &str) -> Result<Self, RevocationStoreError> {
        if nonce.is_empty() || nonce.len() > MAX_KEY_FIELD {
            return Err(RevocationStoreError::InvalidKey);
        }
        Ok(Self {
            issuer_did: String::new(),
            nonce: nonce.to_string(),
        })
    }
}

/// Errors returned by revocation-store validation, persistence, and recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevocationStoreError {
    /// A ticket identity contains an empty or oversized field.
    InvalidKey,
    /// A journal record is malformed, out of sequence, or has an invalid checksum.
    Corrupt,
    /// The append-only journal has no free record slots.
    Full,
    /// A block-device read or write failed.
    Io,
    /// The block device cannot guarantee persistence through a flush operation.
    FlushUnsupported,
    /// A ticket was registered with a different parent than its existing lineage.
    LineageConflict,
    /// The referenced parent ticket has no registered lineage record.
    MissingParent,
    /// A cycle was found while traversing ticket ancestry.
    LineageCycle,
    /// A prior storage failure poisoned the active store instance.
    Poisoned,
    /// The reserved block range has not been explicitly formatted.
    NotInitialized,
    /// Formatting was attempted on a range that is already initialized.
    AlreadyInitialized,
    /// The journal superblock is invalid or does not match the configured range.
    InvalidSuperblock,
    /// The requested block range or block geometry is invalid.
    InvalidGeometry,
}

/// Implementations must serialize writers and make successful mutations durable.
pub trait RevocationStore {
    /// Returns whether the ticket identity has been revoked.
    fn is_revoked(&self, key: &RevocationKey) -> Result<bool, RevocationStoreError>;
    /// Returns the registered parent identity, or an error if lineage is unknown.
    fn parent_of(&self, key: &RevocationKey)
    -> Result<Option<RevocationKey>, RevocationStoreError>;
    /// Persists a ticket identity and its optional parent relationship.
    fn register_ticket(
        &mut self,
        key: &RevocationKey,
        parent: Option<&RevocationKey>,
    ) -> Result<(), RevocationStoreError>;
    /// Persists revocation of a ticket identity; returns false if already revoked.
    fn revoke(&mut self, key: &RevocationKey) -> Result<bool, RevocationStoreError>;

    /// Checks the key and all ancestors. Missing metadata and cycles fail closed.
    fn is_revoked_in_chain(&self, key: &RevocationKey) -> Result<bool, RevocationStoreError> {
        let mut current = Some(key.clone());
        let mut visited = BTreeSet::new();
        while let Some(candidate) = current {
            if !visited.insert(candidate.clone()) {
                return Err(RevocationStoreError::LineageCycle);
            }
            if self.is_revoked(&candidate)? {
                return Ok(true);
            }
            current = self.parent_of(&candidate)?;
        }
        Ok(false)
    }
}

/// Volatile implementation for tests and explicitly ephemeral use only.
#[derive(Debug, Default, Clone)]
pub struct InMemoryRevocationStore {
    parents: BTreeMap<RevocationKey, Option<RevocationKey>>,
    revoked: BTreeSet<RevocationKey>,
}
impl InMemoryRevocationStore {
    /// Creates an empty volatile store for tests or explicitly ephemeral use.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RevocationStore for InMemoryRevocationStore {
    fn is_revoked(&self, key: &RevocationKey) -> Result<bool, RevocationStoreError> {
        Ok(self.revoked.contains(key)
            || self.revoked.contains(&RevocationKey {
                issuer_did: String::new(),
                nonce: key.nonce.clone(),
            }))
    }
    fn parent_of(
        &self,
        key: &RevocationKey,
    ) -> Result<Option<RevocationKey>, RevocationStoreError> {
        self.parents
            .get(key)
            .cloned()
            .ok_or(RevocationStoreError::MissingParent)
    }
    fn register_ticket(
        &mut self,
        key: &RevocationKey,
        parent: Option<&RevocationKey>,
    ) -> Result<(), RevocationStoreError> {
        if let Some(existing) = self.parents.get(key) {
            if existing.as_ref() != parent {
                return Err(RevocationStoreError::LineageConflict);
            }
            return Ok(());
        }
        if let Some(parent_key) = parent
            && !self.parents.contains_key(parent_key)
        {
            return Err(RevocationStoreError::MissingParent);
        }
        self.parents.insert(key.clone(), parent.cloned());
        Ok(())
    }
    fn revoke(&mut self, key: &RevocationKey) -> Result<bool, RevocationStoreError> {
        Ok(self.revoked.insert(key.clone()))
    }
}

/// Append-only block-device journal. Its block range must be reserved exclusively.
pub struct BlockRevocationStore<D> {
    device: D,
    start_lba: u64,
    capacity: u64,
    next_slot: u64,
    next_sequence: u64,
    parents: BTreeMap<RevocationKey, Option<RevocationKey>>,
    revoked: BTreeSet<RevocationKey>,
    poisoned: bool,
}

impl<D: BlockDevice> BlockRevocationStore<D> {
    /// Initializes a previously blank reserved range. Formatting is explicit: open()
    /// never treats a missing superblock as an empty, valid revocation database.
    pub fn format(
        mut device: D,
        start_lba: u64,
        capacity: u64,
    ) -> Result<Self, RevocationStoreError> {
        validate_region(device.geometry(), start_lba, capacity)?;
        let size = device.geometry().block_size as usize;
        let mut existing = vec![0u8; size];
        device
            .read(
                BlockRequest {
                    lba: start_lba,
                    blocks: 1,
                    write: false,
                },
                &mut existing,
            )
            .map_err(|_| RevocationStoreError::Io)?;
        if existing.iter().any(|byte| *byte != 0) {
            return Err(RevocationStoreError::AlreadyInitialized);
        }
        let mut superblock = vec![0u8; size];
        encode_superblock(start_lba, capacity, &mut superblock)?;
        let request = BlockRequest {
            lba: start_lba,
            blocks: 1,
            write: true,
        };
        device
            .write(request, &superblock)
            .map_err(|_| RevocationStoreError::Io)?;
        device
            .flush()
            .map_err(|_| RevocationStoreError::FlushUnsupported)?;
        let mut verify = vec![0u8; size];
        device
            .read(
                BlockRequest {
                    write: false,
                    ..request
                },
                &mut verify,
            )
            .map_err(|_| RevocationStoreError::Io)?;
        if verify != superblock {
            return Err(RevocationStoreError::Io);
        }
        Self::open(device, start_lba, capacity)
    }

    /// Opens an initialized store and replays its complete append-only journal.
    pub fn open(
        mut device: D,
        start_lba: u64,
        capacity: u64,
    ) -> Result<Self, RevocationStoreError> {
        validate_region(device.geometry(), start_lba, capacity)?;
        let size = device.geometry().block_size as usize;
        let mut superblock = vec![0u8; size];
        device
            .read(
                BlockRequest {
                    lba: start_lba,
                    blocks: 1,
                    write: false,
                },
                &mut superblock,
            )
            .map_err(|_| RevocationStoreError::Io)?;
        if superblock.iter().all(|byte| *byte == 0) {
            return Err(RevocationStoreError::NotInitialized);
        }
        decode_superblock(&superblock, start_lba, capacity)?;
        let mut store = Self {
            device,
            start_lba: start_lba + 1,
            capacity,
            next_slot: 0,
            next_sequence: 1,
            parents: BTreeMap::new(),
            revoked: BTreeSet::new(),
            poisoned: false,
        };
        store.recover()?;
        Ok(store)
    }

    /// Returns the underlying block device after relinquishing the store.
    pub fn into_device(self) -> D {
        self.device
    }

    fn recover(&mut self) -> Result<(), RevocationStoreError> {
        let size = self.device.geometry().block_size as usize;
        let mut saw_empty = false;
        for slot in 0..self.capacity {
            let mut block = vec![0u8; size];
            self.device
                .read(
                    BlockRequest {
                        lba: self.start_lba + slot,
                        blocks: 1,
                        write: false,
                    },
                    &mut block,
                )
                .map_err(|_| RevocationStoreError::Io)?;
            if block.iter().all(|b| *b == 0) {
                saw_empty = true;
                continue;
            }
            if saw_empty {
                return Err(RevocationStoreError::Corrupt);
            }
            let (sequence, kind, key, parent) = decode_record(&block)?;
            if sequence != self.next_sequence {
                return Err(RevocationStoreError::Corrupt);
            }
            self.apply_record(kind, key, parent)?;
            self.next_sequence = self
                .next_sequence
                .checked_add(1)
                .ok_or(RevocationStoreError::Corrupt)?;
            self.next_slot += 1;
        }
        Ok(())
    }

    fn apply_record(
        &mut self,
        kind: u8,
        key: RevocationKey,
        parent: Option<RevocationKey>,
    ) -> Result<(), RevocationStoreError> {
        match kind {
            KIND_TICKET => {
                if let Some(existing) = self.parents.get(&key) {
                    if existing != &parent {
                        return Err(RevocationStoreError::LineageConflict);
                    }
                } else {
                    if let Some(ref p) = parent
                        && !self.parents.contains_key(p)
                    {
                        return Err(RevocationStoreError::MissingParent);
                    }
                    self.parents.insert(key, parent);
                }
            }
            KIND_REVOKE => {
                self.revoked.insert(key);
            }
            _ => return Err(RevocationStoreError::Corrupt),
        }
        Ok(())
    }

    fn append(
        &mut self,
        kind: u8,
        key: &RevocationKey,
        parent: Option<&RevocationKey>,
    ) -> Result<(), RevocationStoreError> {
        if self.poisoned {
            return Err(RevocationStoreError::Poisoned);
        }
        if self.next_slot >= self.capacity {
            return Err(RevocationStoreError::Full);
        }
        let mut block = vec![0u8; self.device.geometry().block_size as usize];
        encode_record(self.next_sequence, kind, key, parent, &mut block)?;
        let request = BlockRequest {
            lba: self.start_lba + self.next_slot,
            blocks: 1,
            write: true,
        };
        if self.device.write(request, &block).is_err() {
            self.poisoned = true;
            return Err(RevocationStoreError::Io);
        }
        if self.device.flush().is_err() {
            self.poisoned = true;
            return Err(RevocationStoreError::FlushUnsupported);
        }
        let mut verify = vec![0u8; block.len()];
        if self
            .device
            .read(
                BlockRequest {
                    write: false,
                    ..request
                },
                &mut verify,
            )
            .is_err()
            || verify != block
        {
            self.poisoned = true;
            return Err(RevocationStoreError::Io);
        }
        self.next_slot += 1;
        self.next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(RevocationStoreError::Corrupt)?;
        Ok(())
    }
}

impl<D: BlockDevice> RevocationStore for BlockRevocationStore<D> {
    fn is_revoked(&self, key: &RevocationKey) -> Result<bool, RevocationStoreError> {
        Ok(self.revoked.contains(key)
            || self.revoked.contains(&RevocationKey {
                issuer_did: String::new(),
                nonce: key.nonce.clone(),
            }))
    }
    fn parent_of(
        &self,
        key: &RevocationKey,
    ) -> Result<Option<RevocationKey>, RevocationStoreError> {
        self.parents
            .get(key)
            .cloned()
            .ok_or(RevocationStoreError::MissingParent)
    }
    fn register_ticket(
        &mut self,
        key: &RevocationKey,
        parent: Option<&RevocationKey>,
    ) -> Result<(), RevocationStoreError> {
        if let Some(existing) = self.parents.get(key) {
            if existing.as_ref() != parent {
                return Err(RevocationStoreError::LineageConflict);
            }
            return Ok(());
        }
        if let Some(parent_key) = parent
            && !self.parents.contains_key(parent_key)
        {
            return Err(RevocationStoreError::MissingParent);
        }
        self.append(KIND_TICKET, key, parent)?;
        self.parents.insert(key.clone(), parent.cloned());
        Ok(())
    }
    fn revoke(&mut self, key: &RevocationKey) -> Result<bool, RevocationStoreError> {
        if self.revoked.contains(key) {
            return Ok(false);
        }
        self.append(KIND_REVOKE, key, None)?;
        self.revoked.insert(key.clone());
        Ok(true)
    }
}

fn validate_region(
    geometry: globus_devices::block::BlockGeometry,
    start_lba: u64,
    capacity: u64,
) -> Result<(), RevocationStoreError> {
    if !geometry.valid()
        || capacity == 0
        || start_lba
            .checked_add(1)
            .and_then(|first_log| first_log.checked_add(capacity))
            .filter(|end| *end <= geometry.block_count)
            .is_none()
        || (geometry.block_size as usize) < HEADER_LEN + CHECKSUM_LEN + 4 * MAX_KEY_FIELD
    {
        return Err(RevocationStoreError::InvalidGeometry);
    }
    Ok(())
}

fn encode_superblock(
    start_lba: u64,
    capacity: u64,
    out: &mut [u8],
) -> Result<(), RevocationStoreError> {
    if out.len() < 32 + CHECKSUM_LEN {
        return Err(RevocationStoreError::InvalidGeometry);
    }
    out.fill(0);
    out[..8].copy_from_slice(SUPER_MAGIC);
    out[8..10].copy_from_slice(&VERSION.to_le_bytes());
    out[12..20].copy_from_slice(&start_lba.to_le_bytes());
    out[20..28].copy_from_slice(&capacity.to_le_bytes());
    let end = out.len() - CHECKSUM_LEN;
    let sum = checksum(&out[..end]);
    out[end..].copy_from_slice(&sum.to_le_bytes());
    Ok(())
}

fn decode_superblock(
    input: &[u8],
    expected_start: u64,
    expected_capacity: u64,
) -> Result<(), RevocationStoreError> {
    if input.len() < 32 + CHECKSUM_LEN
        || &input[..8] != SUPER_MAGIC
        || u16::from_le_bytes([input[8], input[9]]) != VERSION
        || input[10..12].iter().any(|byte| *byte != 0)
    {
        return Err(RevocationStoreError::InvalidSuperblock);
    }
    let end = input.len() - CHECKSUM_LEN;
    let expected_sum = u32::from_le_bytes(
        input[end..]
            .try_into()
            .map_err(|_| RevocationStoreError::InvalidSuperblock)?,
    );
    if checksum(&input[..end]) != expected_sum || input[28..end].iter().any(|byte| *byte != 0) {
        return Err(RevocationStoreError::InvalidSuperblock);
    }
    let start = u64::from_le_bytes(
        input[12..20]
            .try_into()
            .map_err(|_| RevocationStoreError::InvalidSuperblock)?,
    );
    let capacity = u64::from_le_bytes(
        input[20..28]
            .try_into()
            .map_err(|_| RevocationStoreError::InvalidSuperblock)?,
    );
    if start != expected_start || capacity != expected_capacity {
        return Err(RevocationStoreError::InvalidSuperblock);
    }
    Ok(())
}

fn checksum(bytes: &[u8]) -> u32 {
    let mut value = 0x811c9dc5u32;
    for byte in bytes {
        value = (value ^ u32::from(*byte)).wrapping_mul(0x01000193);
    }
    value
}
fn encode_record(
    sequence: u64,
    kind: u8,
    key: &RevocationKey,
    parent: Option<&RevocationKey>,
    out: &mut [u8],
) -> Result<(), RevocationStoreError> {
    if key.issuer_did.len() > MAX_KEY_FIELD
        || key.nonce.is_empty()
        || key.nonce.len() > MAX_KEY_FIELD
        || parent
            .map(|p| {
                p.issuer_did.len() > MAX_KEY_FIELD
                    || p.nonce.is_empty()
                    || p.nonce.len() > MAX_KEY_FIELD
            })
            .unwrap_or(false)
        || out.len() < HEADER_LEN + CHECKSUM_LEN + 4
    {
        return Err(RevocationStoreError::InvalidKey);
    }
    out.fill(0);
    out[..8].copy_from_slice(MAGIC);
    out[8..10].copy_from_slice(&VERSION.to_le_bytes());
    out[10] = kind;
    out[12..20].copy_from_slice(&sequence.to_le_bytes());
    let pi = parent.map(|p| p.issuer_did.as_bytes()).unwrap_or(&[]);
    let pn = parent.map(|p| p.nonce.as_bytes()).unwrap_or(&[]);
    for (i, len) in [key.issuer_did.len(), key.nonce.len(), pi.len(), pn.len()]
        .iter()
        .enumerate()
    {
        let start = 20 + i * 2;
        out[start..start + 2].copy_from_slice(&(*len as u16).to_le_bytes());
    }
    let mut offset = HEADER_LEN;
    for bytes in [key.issuer_did.as_bytes(), key.nonce.as_bytes(), pi, pn] {
        out[offset..offset + bytes.len()].copy_from_slice(bytes);
        offset += bytes.len();
    }
    let end = out.len() - CHECKSUM_LEN;
    let sum = checksum(&out[..end]);
    out[end..].copy_from_slice(&sum.to_le_bytes());
    Ok(())
}
fn decode_record(
    input: &[u8],
) -> Result<(u64, u8, RevocationKey, Option<RevocationKey>), RevocationStoreError> {
    if input.len() < HEADER_LEN + CHECKSUM_LEN
        || &input[..8] != MAGIC
        || u16::from_le_bytes([input[8], input[9]]) != VERSION
        || input[11] != 0
    {
        return Err(RevocationStoreError::Corrupt);
    }
    let end = input.len() - CHECKSUM_LEN;
    let expected = u32::from_le_bytes(
        input[end..]
            .try_into()
            .map_err(|_| RevocationStoreError::Corrupt)?,
    );
    if checksum(&input[..end]) != expected {
        return Err(RevocationStoreError::Corrupt);
    }
    let mut lengths = [0usize; 4];
    for (i, len) in lengths.iter_mut().enumerate() {
        let start = 20 + i * 2;
        *len = u16::from_le_bytes([input[start], input[start + 1]]) as usize;
        if *len > MAX_KEY_FIELD {
            return Err(RevocationStoreError::Corrupt);
        }
    }
    let payload_len: usize = lengths.iter().sum();
    if HEADER_LEN
        .checked_add(payload_len)
        .filter(|v| *v <= end)
        .is_none()
        || input[HEADER_LEN + payload_len..end].iter().any(|b| *b != 0)
    {
        return Err(RevocationStoreError::Corrupt);
    }
    let mut offset = HEADER_LEN;
    let mut fields = Vec::new();
    for len in lengths {
        let value = core::str::from_utf8(&input[offset..offset + len])
            .map_err(|_| RevocationStoreError::Corrupt)?;
        fields.push(value.to_string());
        offset += len;
    }
    let key = RevocationKey {
        issuer_did: fields[0].clone(),
        nonce: fields[1].clone(),
    };
    if key.nonce.is_empty() {
        return Err(RevocationStoreError::Corrupt);
    }
    let parent = if fields[2].is_empty() && fields[3].is_empty() {
        None
    } else if fields[2].is_empty() || fields[3].is_empty() {
        return Err(RevocationStoreError::Corrupt);
    } else {
        Some(RevocationKey {
            issuer_did: fields[2].clone(),
            nonce: fields[3].clone(),
        })
    };
    let sequence = u64::from_le_bytes(
        input[12..20]
            .try_into()
            .map_err(|_| RevocationStoreError::Corrupt)?,
    );
    Ok((sequence, input[10], key, parent))
}

#[cfg(test)]
mod tests {
    use super::*;
    use globus_devices::block::{
        BlockDevice, BlockError, BlockGeometry, BlockRequest, MemoryBlockDevice,
    };

    struct NoFlushDevice(MemoryBlockDevice);

    impl BlockDevice for NoFlushDevice {
        fn geometry(&self) -> BlockGeometry {
            self.0.geometry()
        }

        fn read(
            &mut self,
            request: BlockRequest,
            destination: &mut [u8],
        ) -> Result<(), BlockError> {
            self.0.read(request, destination)
        }

        fn write(&mut self, request: BlockRequest, source: &[u8]) -> Result<(), BlockError> {
            self.0.write(request, source)
        }
    }

    fn key(issuer: &str, nonce: &str) -> RevocationKey {
        RevocationKey::new(issuer, nonce).unwrap()
    }

    #[test]
    fn parent_revocation_propagates_to_descendants() {
        let mut store = InMemoryRevocationStore::new();
        let root = key("did:a", "root");
        let child = key("did:b", "child");
        let leaf = key("did:c", "leaf");
        store.register_ticket(&root, None).unwrap();
        store.register_ticket(&child, Some(&root)).unwrap();
        store.register_ticket(&leaf, Some(&child)).unwrap();
        store.revoke(&root).unwrap();
        assert!(store.is_revoked_in_chain(&leaf).unwrap());
    }

    #[test]
    fn block_store_recovers_revocations_after_reopen() {
        let device = MemoryBlockDevice::new(BlockGeometry {
            block_size: 512,
            block_count: 16,
        })
        .unwrap();
        let mut store = BlockRevocationStore::format(device, 2, 8).unwrap();
        let root = key("did:a", "root");
        let child = key("did:b", "child");
        store.register_ticket(&root, None).unwrap();
        store.register_ticket(&child, Some(&root)).unwrap();
        store.revoke(&root).unwrap();
        let device = store.into_device();
        let reopened = BlockRevocationStore::open(device, 2, 8).unwrap();
        assert!(reopened.is_revoked_in_chain(&child).unwrap());
    }

    #[test]
    fn blank_store_requires_explicit_format_and_cannot_be_reformatted() {
        let device = MemoryBlockDevice::new(BlockGeometry {
            block_size: 512,
            block_count: 8,
        })
        .unwrap();
        assert!(matches!(
            BlockRevocationStore::open(device.clone(), 0, 4),
            Err(RevocationStoreError::NotInitialized)
        ));
        let store = BlockRevocationStore::format(device, 0, 4).unwrap();
        let device = store.into_device();
        assert!(matches!(
            BlockRevocationStore::format(device, 0, 4),
            Err(RevocationStoreError::AlreadyInitialized)
        ));
    }

    #[test]
    fn unsupported_flush_never_acknowledges_revocation_and_poisons_store() {
        let device = MemoryBlockDevice::new(BlockGeometry {
            block_size: 512,
            block_count: 8,
        })
        .unwrap();
        let formatted = BlockRevocationStore::format(device, 0, 4).unwrap();
        let mut store =
            BlockRevocationStore::open(NoFlushDevice(formatted.into_device()), 0, 4).unwrap();
        let key = key("did:a", "flush-failure");

        assert_eq!(
            store.revoke(&key),
            Err(RevocationStoreError::FlushUnsupported)
        );
        assert_eq!(store.revoke(&key), Err(RevocationStoreError::Poisoned));
        assert_eq!(store.is_revoked(&key), Ok(false));
    }

    #[test]
    fn corrupt_or_torn_record_fails_closed() {
        let device = MemoryBlockDevice::new(BlockGeometry {
            block_size: 512,
            block_count: 8,
        })
        .unwrap();
        let mut store = BlockRevocationStore::format(device, 0, 4).unwrap();
        store.register_ticket(&key("did:a", "root"), None).unwrap();
        let mut device = store.into_device();
        device
            .write(
                BlockRequest {
                    lba: 1,
                    blocks: 1,
                    write: true,
                },
                &[0xA5; 512],
            )
            .unwrap();
        assert!(matches!(
            BlockRevocationStore::open(device, 0, 4),
            Err(RevocationStoreError::Corrupt)
        ));
    }
}
