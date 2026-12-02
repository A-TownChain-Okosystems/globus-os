# ATCLang – Host Interface and Standard Library Contract

> Status: ABI / STDLIB DRAFTS – INTEGRATION OPEN

## 1. Separation of responsibilities

- ATCLang compiler resolves and emits calls to declared interfaces.
- Standard library defines source-level APIs and deterministic helper semantics.
- ATC-VM owns contract execution, host capability enforcement, state access and resource charging.
- A-TownChain owns blockchain protocol state and consensus.
- SDKs provide client-side integration; they do not become an alternative contract runtime.

## 2. Host interface

Every host function must have a stable identifier, version, typed argument/result schema, effect classification, authorization rule, deterministic error model and resource-cost rule. Host calls must be explicit in IR and bytecode mapping.

CONTRACT profile must not access ambient host functionality. Unknown host functions, capability identifiers or ABI versions must fail closed.

## 3. Standard library partition

### Deterministic core
Primitive operations, bounded collections, string/byte handling, numeric utilities and canonical serialization helpers.

### Contract-facing APIs
Address/account types, storage operations, events, contract calls and transaction-context access, only where the canonical VM host contract defines them.

### Cryptography
Expose approved cryptographic interfaces and exact encodings. Do not silently substitute algorithms or create a compiler-local consensus/security implementation.

## 4. State and serialization

The standard library must not own a second blockchain state engine. Storage operations are requests to the VM host. Serialization must define canonical byte order, integer bounds, map ordering, invalid-input behavior and versioning.

## 5. Error and resource behavior

Every API defines deterministic errors and resource accounting. A library helper must not hide unbounded work or host calls. Cost semantics must be consistent with the VM's normative gas/resource schedule.

## 6. Open gates

ATC-ABI and ATC-STDLIB are recorded as drafts in the audited baseline. Therefore public signatures, host IDs, storage/event semantics and compatibility promises remain provisional until those specifications are approved and independently tested.
