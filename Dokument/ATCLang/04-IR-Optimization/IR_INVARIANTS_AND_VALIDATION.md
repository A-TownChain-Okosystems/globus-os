# ATCLang – IR Invariants and Validation

> Status: IR CONTRACT DRAFT / VALIDATOR REQUIREMENTS

## 1. Responsibility

Intermediate representations separate source-language semantics from backend-specific bytecode generation. Every lowering boundary must preserve the observable semantics defined by the language specification.

## 2. Proposed representation pipeline

The architecture may use HIR, typed IR and a lower-level control-flow representation. These are candidate stages, not frozen public formats. The current IR specification is draft; do not treat stage names or serialized layouts as normative until ATC-IR is approved.

## 3. Minimum IR invariants

Each IR version must define:
- type correctness and explicit conversion operations;
- control-flow graph well-formedness;
- dominance and terminator rules where applicable;
- function and block signature consistency;
- value definition/use validity;
- memory and ownership semantics;
- explicit side effects and host-capability operations;
- bounded resource and integer semantics;
- deterministic ordering where ordering affects output;
- source-location provenance for diagnostics.

## 4. Validator boundaries

Validate after parsing/lowering, after semantic typing, after each transformation pass where invariants can be affected, and immediately before backend emission. A validator must reject malformed IR; it must not repair invalid IR silently.

## 5. Pass contract

Every pass declares:
- input and output IR versions;
- preconditions and postconditions;
- semantic-preservation argument;
- determinism requirements;
- resource limits;
- diagnostics and failure behavior;
- tests and differential evidence.

## 6. Serialization

If IR is serialized, the format needs an explicit version, canonical encoding, size limits and compatibility rules. Internal in-memory IR must not accidentally become a stable external ABI.

## 7. Current evidence

The standalone repository contains an IR source file and a draft IR specification. This establishes an implementation surface, not a complete HIR/TIR/MIR pipeline or a frozen IR ABI. Exact structures and invariants must be extracted from the current source and reconciled with ATC-IR before claiming implementation completeness.
