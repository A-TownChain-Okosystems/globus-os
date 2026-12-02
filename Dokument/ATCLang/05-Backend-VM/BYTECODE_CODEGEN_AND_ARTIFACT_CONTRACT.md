# ATCLang – Bytecode Code Generation and Artifact Contract

> Status: ATCB v1 FORMAT FROZEN / FULL CONTRACT INTEGRATION OPEN

## 1. Responsibility split

- ATCLang backend: lower validated IR, select instructions, encode canonical operands, construct the defined bytecode payload and perform compiler-side output checks.
- ATC-VM: independently verify the bytecode and execute it under the canonical VM rules.
- Artifact/container layer: carry versioned metadata and payload according to a separately approved envelope contract.

The compiler must never treat its own output validation as a substitute for VM verification.

## 2. ATCB v1 boundary

The audited architecture records ATCB v1 as frozen under ATC-BC-001. The compiler must implement the exact frozen instruction, operand, integer, ordering and size rules. Any discrepancy is a conformance defect, not an invitation to add compiler-specific semantics.

The previously recorded VM integration parameters (magic `ATCB`, u16 big-endian format version, u32 big-endian instruction count, and defined operation/stack/storage limits) must be checked against the current canonical bytecode and VM specifications before being repeated as executable constants. This document does not supersede those specifications.

## 3. Artifact versus envelope

The repository documentation identifies an ATCA artifact layer; the ecosystem also has an ATCE/0x02 envelope requirement. Their ownership, nesting, versioning, hashing boundary and signature coverage must be explicitly reconciled. They must not be treated as interchangeable names or concatenated formats without a normative decision.

## 4. Backend pipeline

1. Validate backend input IR.
2. Map supported operations to frozen ATCB instructions.
3. Resolve function and constant references deterministically.
4. Encode operands canonically.
5. Enforce instruction, stack and storage limits where statically knowable.
6. Emit the versioned payload and approved artifact metadata.
7. Run structural output validation.
8. Compare against golden bytecode vectors.

## 5. Fail-closed requirements

Unsupported source constructs, unrepresentable IR operations, unknown opcodes, unresolved symbols, invalid limits and incompatible target versions must fail compilation. The compiler must not emit partial or ambiguous executable artifacts.

## 6. Release gate

A backend release requires exact-spec golden vectors, independent ATC-VM verification, negative malformed-bytecode tests, deterministic output comparison and SHA-bound end-to-end execution evidence.
