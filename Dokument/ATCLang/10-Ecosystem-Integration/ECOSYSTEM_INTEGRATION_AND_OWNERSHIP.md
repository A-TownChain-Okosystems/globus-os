# ATCLang – Ecosystem Integration and Ownership

> Status: INTEGRATION CONTRACT BASELINE / END-TO-END OPEN

## 1. Component ownership

| Component | Owns | Must not own |
|---|---|---|
| `atc-standards` | Normative governance and approved cross-project standards | Compiler runtime implementation |
| `atclang` | Language specifications and canonical Rust compiler/toolchain implementation, subject to governance | Blockchain consensus, ledger state or production ATC-VM |
| `atc-vm` | Canonical bytecode verification and contract execution | Source-language grammar and compiler optimization policy |
| `ATC-SDK` | Client APIs, developer integration and transaction submission | Consensus or a second VM |
| `A-TownChain` | L1 protocol, transactions, consensus and chain state | Compiler language semantics |
| `GlobusOS/ShivaCore` | OS and kernel services for supported deployment targets | Contract language or chain consensus rules |

## 2. Integration flow

Source → canonical ATCLang compiler → versioned artifact/ATCB payload → independent ATC-VM verification → deterministic execution under VM host capabilities → blockchain state transition and commit.

The SDK may package, submit and query artifacts, but it does not change their semantics or bypass VM verification.

## 3. Version handshake

An integration manifest must bind language version, compiler build, profile, bytecode version, artifact/envelope version, ABI version, host-interface version and minimum/compatible VM version. Unknown or incompatible combinations fail closed.

## 4. Trust boundaries

Compiler output is untrusted input to the VM verifier. SDK and RPC inputs are untrusted at the chain boundary. Contract host calls are untrusted requests until authorized and charged by the VM. No component may infer trust from the fact that another component produced an artifact.

## 5. Integration acceptance

Require:
- shared bytecode and ABI golden vectors;
- canonical VM verifier acceptance;
- deterministic execution and state-transition tests;
- explicit host capability and resource-cost tests;
- SDK/RPC round-trip;
- cross-version compatibility tests;
- crash/retry behavior for submission and execution;
- SHA-bound evidence for every repository revision and artifact.

## 6. Open integration conflicts

The prior baseline records ATCA versus ATCE/0x02 artifact layering as unresolved, ABI and VM execution contracts as drafts, and full Contract support as absent in the audited compiler status. These issues block production integration until resolved normatively and tested end to end.
