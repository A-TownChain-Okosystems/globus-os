# ATCLang – Security and Determinism Controls

> Status: SECURITY BASELINE / PRODUCTION GATES OPEN

## 1. Threat model

The compiler processes untrusted source, dependency metadata and potentially adversarial generated inputs. Its output is consumed by a security-critical VM. Threats include parser/compiler crashes, resource exhaustion, malformed or noncanonical bytecode, semantic miscompilation, nondeterministic output, dependency compromise and mismatch between compiler assumptions and VM enforcement.

## 2. Security invariants

- Invalid or unsupported programs never produce executable output.
- Every compiler phase has bounded resource behavior and explicit failure modes.
- Type, ownership and effect rules are versioned and enforced before code generation.
- Compiler output is independently verified by the canonical ATC-VM.
- No ambient filesystem, network, clock, random or process access in CONTRACT semantics.
- All host effects are explicit, versioned and capability-checked by the VM.
- Integer overflow, narrowing, serialization and resource-limit behavior are defined.
- Reproducible builds and artifact provenance are release requirements.

## 3. Determinism

Determinism must cover more than runtime execution. For fixed source bytes, spec/profile versions, compiler revision, dependency lock and build environment, the compiler should emit byte-identical canonical output. Any intentionally variable metadata must be excluded from the canonical payload or itself be canonically defined.

At runtime, the VM defines deterministic execution. The compiler must not introduce hidden time, entropy, host ordering or environment-dependent semantics.

## 4. Compiler hardening

Required controls include parser/IR fuzzing, malformed artifact tests, overflow tests, denial-of-service limits, dependency auditing, unsafe-code review, build provenance, signed release artifacts and independent verifier testing.

## 5. Supply-chain controls

Pin and audit dependencies; record toolchain and lockfile; generate SBOM/provenance where supported; verify release signatures; separate build-time tools from compiler runtime dependencies; and bind test evidence to exact commit and artifact hashes.

## 6. Residuals

This document does not assert that every control is implemented. The audited baseline leaves complete fuzzing, independent security audit, ABI/VM integration, reproducible release evidence and several execution contracts open.
