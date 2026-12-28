# GOS-P0-SECURITY-REMEDIATION-PLAN v1.0

**Status:** DRAFT — implementation tracking baseline  
**Repository:** `A-TownChain-Okosystems/globus-os`  
**Base branch:** `main`  
**Base HEAD:** `4bb01acc4c953fa26d745a2ccb10f66348183c8d`  
**Base Tree:** `bed9eb37a927e0bc659f3fb97691a695314613ae`  
**Working branch:** `fix/gos-p0-security-remediation-2026-12-19`  
**Change policy:** No direct changes to `main`; no merge without explicit approval.

## 1. Purpose

Convert the read-only ShivaCore kernel rest-audit into a controlled, evidence-driven remediation programme. The reported suite result of 826/826 passing is retained as a baseline only; it does not close paths not exercised by that suite.

The audit report supplied for this work describes four probe-reproduced issue groups and additional source-reviewed findings. Exact probe artifacts and run logs must be attached or independently reproduced before any finding is marked VERIFIED.

## 2. Baseline and evidence rules

- Every implementation PR must record repository, branch, base HEAD, resulting HEAD, and Tree SHA.
- Every finding must link to the affected source path, a regression test, and the relevant CI or hardware evidence.
- Keep TESTED, CI_VERIFIED, E2E_VERIFIED, and VERIFIED distinct.
- A passing unit suite is not evidence of correct APIC hardware behavior, TLB shootdown safety, or ring-3 fault containment.
- No remediation may introduce a second capability authority, IRQ registry, memory allocator, or parallel implementation of an existing subsystem.
- Do not merge this plan or remediation PRs automatically. Human review and explicit merge authorization remain required.

## 3. P0 — security and kernel availability

### GOS-SEC-001 — User pointer validation / IPC fault containment

**Reported location:** `modules/atc-shivacore/kernel/src/userspace.rs`, `interrupts.rs`  
**Reported failure:** Address-window validation can accept a user range that is not actually mapped; the subsequent kernel copy can fault in Ring 0.

**Required remediation**
- Validate the complete range with checked arithmetic and validate the actual page-table mappings and required permissions for every covered page.
- Ensure mapping layout and validation share one source of truth; include heap pages and page-rounded data boundaries.
- Copy user data through a fault-contained mechanism or reject invalid mappings before dereferencing.
- Convert bad user pointers into a syscall error; do not allow an ordinary Ring-3 request to panic the kernel.

**Acceptance**
- Tests cover unmapped first/middle/last pages, cross-region ranges, zero length, overflow, read-only code, heap, stack boundaries, and page-rounding edges.
- A Ring-3 adversarial probe cannot cause a Ring-0 panic.
- Hardware/QEMU evidence identifies the tested paging mode and exact kernel commit.

### GOS-IRQ-001 — LAPIC LVT register addressing and mask semantics

**Reported location:** `modules/atc-shivacore/kernel/src/apic.rs`  
**Reported failure:** Register stepping from 0x350 can alias unrelated LVT entries; mask/unmask operations do not implement the claimed per-vector ACK hold.

**Required remediation**
- Replace arithmetic register selection with an explicit, validated mapping from supported interrupt vector to the actual IOAPIC redirection entry or supported LAPIC source.
- Separate IOAPIC line masking from LAPIC LVT control; do not claim device-line masking through an unrelated LVT register.
- Define ACK, EOI, mask, unmask, and timeout semantics as distinct state transitions.
- Reject unsupported vectors and sources without touching hardware.

**Acceptance**
- Unit tests prove each logical line maps to exactly one valid register/entry.
- QEMU and supported hardware tests read back the configured entries and verify mask/ACK/unmask behavior.
- SC-006 claims are updated to match demonstrated hardware behavior.

### GOS-IRQ-002 — IDT exception and spurious vector coverage

**Reported location:** `modules/atc-shivacore/kernel/src/apic.rs`, `interrupts.rs`  
**Reported failure:** APIC spurious vector 0xFF is enabled without an IDT handler; multiple architectural exceptions lack explicit handlers.

**Required remediation**
- Install a dedicated spurious-interrupt handler for the configured SVR vector.
- Install architecturally correct exception handlers for all applicable vectors, including correct error-code and IST treatment.
- Distinguish fatal machine-check/NMI handling from ordinary recoverable exceptions; do not funnel unrelated exceptions into a generic protection-violation path.
- Ensure spurious interrupts do not receive an incorrect EOI.

**Acceptance**
- IDT construction tests enumerate the configured exception and APIC vectors.
- QEMU tests inject or safely simulate supported exception classes and verify the intended handler path.
- The configured SVR vector is present in the IDT before the APIC is enabled.

### GOS-SEC-002 — Audit-chain result integrity

**Reported location:** `modules/atc-shivacore/kernel/src/security.rs`  
**Reported failure:** The audit-chain hash omits the authorization result, allowing an Allowed/Denied mutation without changing the chain hash.

**Required remediation**
- Include the canonical, unambiguous serialization of the result in the hashed record.
- Version the record/hash format and define deterministic encoding for every field.
- Reject unknown result encodings and verify chain continuity on read.

**Acceptance**
- Mutation tests alter only result (Allowed ↔ Denied) and must invalidate verification.
- Tests cover field-boundary ambiguity, unknown enum values, and chain truncation/reordering.
- Existing historical records remain interpretable through an explicit versioned compatibility path; do not silently rewrite history.

### GOS-SEC-003 — Capability rights and identity enforcement

**Reported locations:** `capability.rs`, `kernel_caps.rs`, `irq_bridge.rs`, `vfs.rs`  
**Reported failures:** `Rights::NONE` behavior, subscription replacement without revocation, ACK line/vector mismatch, and missing VFS type/ID validation.

**Required remediation**
- Make `Rights::NONE` represent no authority; make empty-right checks non-authorizing.
- Validate capability owner, type, stable identity, generation/revocation state, and requested rights at each use.
- Make IRQ subscription replacement an explicit revoke-then-grant transition, or reject replacement while an active subscription exists.
- Bind ACK to the exact line, vector, and capability identity recorded at subscription time.
- VFS operations must validate capability type and object identity in addition to owner and rights.
- Preserve the existing `CapabilityAuthority` as the sole authority; do not add a parallel capability implementation.

**Acceptance**
- Tests cover NONE, unknown bits, subset/superset rights, wrong owner, wrong type, wrong object ID, revoked/stale generation, duplicate grants, replacement, and mismatched ACK.
- Unauthorized operations fail closed and do not mutate state.
- Capability lifecycle tests demonstrate grant, delegate (if supported), use, revoke, and post-revoke denial.

## 4. P1 — reliability and lifecycle

| ID | Area | Reported issue | Required outcome |
|---|---|---|---|
| GOS-MEM-001 | Kernel heap | Heap mappings lack NX | Kernel heap writable and non-executable; verify architecture support and mapping flags |
| GOS-IRQ-003 | Timer IRQ | Blocking spin mutex in IRQ context | IRQ-safe nonblocking design; no unbounded lock acquisition in interrupt context |
| GOS-IRQ-004 | IRQ dispatch | Register-pattern mismatch calls panic | Bounded fault accounting and safe process/kernel policy; no panic on user-controlled mismatch |
| GOS-MEM-002 | Reclaim | Missing MADT leads to fail-open release | Fail closed unless CPU topology and shootdown safety are established |
| GOS-MEM-003 | Page tables | User page-table records are not reaped | Complete process teardown and safe page-table/frame reclamation |
| GOS-SCHED-001 | Spawn | Plan validates against wrong/default window | Validate against the exact target process layout and mapped ranges |
| GOS-SCHED-002 | Sleep | Context is not saved | Define and test complete context save/restore across sleep/wakeup |
| GOS-MEM-004 | Ramdisk | Payload regions may overlap and bypass `sys.` protection | Validate non-overlap, bounds, and protected namespace at parse and access time |
| GOS-SCHED-003 | Timer | Zero interval can spin indefinitely | Reject zero/invalid intervals and bound timer processing |

## 5. Reproduction and regression matrix

The supplied audit summary reports probes for:
- VFS read after seek beyond EOF.
- VFS write after seek near `u64::MAX`.
- File access with an IPC-channel capability.
- ELF `e_phoff` and `p_offset` overflow.
- Timer interval zero, which required SIGKILL after sustained looping.

Before closure, convert each probe into a deterministic regression test that:
1. Runs against the exact source revision.
2. Has a bounded timeout.
3. Asserts a typed error or safe rejection rather than panic/hang.
4. Captures command, environment, exit status, and commit SHA.
5. Does not rely solely on `should_panic` where the security contract requires graceful rejection.

The audit summary's phrase “four reproduced” must be reconciled with the individual probe list; count findings and test cases separately.

## 6. Delivery sequence

1. **P0-A — Capability and audit integrity:** GOS-SEC-002 and GOS-SEC-003.
2. **P0-B — IPC fault containment:** GOS-SEC-001.
3. **P0-C — Interrupt correctness:** GOS-IRQ-001 and GOS-IRQ-002.
4. **P1-A — Memory safety and reclaim:** GOS-MEM-001..004.
5. **P1-B — Scheduler and IRQ execution:** GOS-SCHED-001..003 and GOS-IRQ-003..004.
6. **Hardware acceptance:** QEMU plus documented physical-hardware runs where applicable.

Each delivery is a separate, reviewable change set with focused regression tests. Do not combine broad refactors with security fixes.

## 7. Closure criteria

A finding is not closed until:
- The root cause is corrected in the canonical implementation.
- A regression test fails on the pre-fix revision and passes on the fix revision.
- Relevant unit, integration, and hardware tests pass.
- The PR contains before/after evidence and exact SHAs.
- No new duplicate authority or implementation path was introduced.
- Review confirms the security invariant, not merely the test result.

**Current status:** All findings remain OPEN. This document records the remediation plan; it does not claim that any kernel defect has been fixed.
