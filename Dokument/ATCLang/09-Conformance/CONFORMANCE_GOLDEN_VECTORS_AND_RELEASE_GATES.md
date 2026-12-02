# ATCLang – Conformance, Golden Vectors and Release Gates

> Status: CONFORMANCE BASELINE / FULL RELEASE GATE OPEN

## 1. Evidence levels

Use explicit levels:
- `SPEC_DEFINED`: normative or draft rule exists; identify its status.
- `IMPLEMENTED`: source path and symbol demonstrate implementation.
- `UNIT_TESTED`: focused tests pass on exact revision.
- `CONFORMANCE_TESTED`: positive and negative vectors pass.
- `VM_INTEGRATION_TESTED`: canonical ATC-VM independently verifies and executes output.
- `E2E_VERIFIED`: source-to-VM execution and expected state transition are verified.
- `RELEASE_VERIFIED`: all required security, reproducibility, compatibility and provenance gates pass.

CI success alone does not imply VM integration, E2E or release verification.

## 2. Golden-vector classes

Maintain versioned vectors for:
- lexical tokens and source spans;
- grammar acceptance/rejection;
- semantic typing and diagnostics;
- IR serialization/invariants, if externally serialized;
- instruction encoding and canonical ATCB bytes;
- malformed and boundary bytecode;
- artifact/envelope encoding and hash boundaries;
- ABI arguments/results and host errors;
- gas/resource accounting;
- deterministic state transitions through the canonical VM.

Every vector must state specification version, input, expected output or error, and provenance.

## 3. Differential and negative testing

Where a reference implementation exists, compare results without promoting a local interpreter to production execution authority. Negative tests must prove fail-closed rejection of unsupported contracts, malformed bytecode, invalid ABI, unknown host capabilities and resource-limit violations.

## 4. Reproducibility

For a fixed source revision, compiler/toolchain, lockfile, build flags and target, record the output artifact SHA-256. Repeated clean builds must produce the same canonical payload. Explain any excluded metadata and its effect on hashes.

## 5. Required release evidence

A release candidate must bind:
- source commit and tree identity;
- normative spec versions;
- Rust toolchain and dependency lock;
- workflow run/job/step evidence;
- test and vector manifest;
- compiler artifact SHA-256;
- canonical VM revision and verifier result;
- end-to-end execution/state result;
- unresolved findings and approved residuals.

## 6. Current baseline

The prior audit found selected successful quality/security CI runs on the audited compiler HEAD, but did not establish a complete test/conformance run, canonical VM integration or production release evidence. Those gates remain open until rechecked on the exact candidate SHA.
