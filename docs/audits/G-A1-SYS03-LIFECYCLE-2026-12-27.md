# G-A1 / SYS-03 — Process Lifecycle Evidence Manifest

- Schema: `globusos.g-a1-sys03-evidence.v1`
- Date: 2026-12-27
- Repository: `A-TownChain-Okosystems/globus-os`
- Work branch: `fix/g-a1-sys03-lifecycle-cleanup-2026-12-27`
- Stacked base: `feat/gos-mmio-001-window-lifecycle`
- Base SHA: `7825ea49e4346ad8657357fb9fa19634e9c6be9b`
- Implementation + workflow HEAD before manifest refresh: `9cb29f4100eb4b032077d8c8e93f417a5bc5fc67`
- PR: [#175](https://github.com/A-TownChain-Okosystems/globus-os/pull/175) — Draft, stacked on PR #165
- Parent PR: [#165](https://github.com/A-TownChain-Okosystems/globus-os/pull/165) — remains Open / Draft
- `main` SHA observed during this round: `249cf66ed273eae84991ebc7238068f2c0f04f87`

## Source blob identities at implementation code HEAD

| Path | Blob SHA |
|---|---|
| `modules/atc-shivacore/kernel/src/interrupts.rs` | `b1e0fd345c5f28f03634e2220c2ce57a44d4798c` |
| `modules/atc-shivacore/kernel/src/user_sched.rs` | `f22c48d5a7b76590728540152c639e45f166023c` |
| `modules/atc-shivacore/kernel/src/main.rs` | `4b11d0ecf598f8cbf4b47a1a6863df8a33647971` |
| `modules/atc-shivacore/kernel/src/ipc_lifecycle.rs` | `955564802e0475a70202ce9a171e2bde7342af71` |
| `modules/atc-shivacore/kernel/src/console_owner.rs` | `58db5c853fbc7ad00ff8083a006a91a6c0d90be7` |
| `modules/atc-shivacore/kernel/src/services.rs` | `b6d9fa13da4b3dacfacc20e4df4eed78662303cb` |
| `.github/workflows/shivacore-kernel.yml` | `6c1f404adb93cdb0936da2b6896a208bc65638eb` |

## Status

**G-A1: BLOCKED**  
**SYS-03: NOT_ESTABLISHED**

This manifest records implementation changes and current verification boundaries. It does not declare the lifecycle verified.

## Productive lifecycle graph

```text
Voluntary Ring-3 Exit
  syscall_gate_rust()
    -> exit_current_process()
      -> services::restart() [restart path preserves existing capabilities]
      -> terminate_process_and_switch() [terminal path]
        -> cleanup_process()
        -> process.exit audit
        -> UserScheduler::exit_process() [Zombie]
        -> CR3 switch + saved-context restore

Terminal user-mode exception
  handle_exception()
    -> terminate_process_and_switch() [same terminal path]
      -> cleanup_process()
      -> process.exit audit
      -> UserScheduler::exit_process() [Zombie]
      -> CR3 switch + saved-context restore

cleanup_process(pid)
  -> SYSCALL_GATE.revoke_all_for(pid)
  -> ipc_lifecycle::release_process(pid)
       -> CHANNELS.release(pid)
       -> HANDLES.release_all(pid)
  -> framebuffer::take_back_from(pid)
  -> local TLB flush
  -> process.cleanup audit
```

The service-restart decision remains before terminal cleanup. A service restart therefore does not revoke capabilities or reclaim its console ownership.

## Corrections on the work branch

1. Voluntary exits and terminal user-mode exceptions now converge on `terminate_process_and_switch()`. Cleanup, exit audit, Zombie transition, CR3 selection, and context restoration have one implementation.
2. `cleanup_process()` emits `process.cleanup`, not `process.exit`. A resource-cleanup operation (including the synthetic boot self-test) is no longer misreported as a real process termination.
3. The voluntary exit path no longer performs a second TLB flush; `cleanup_process()` owns the invalidation.
4. The boot self-test invokes the actual `cleanup_process()` implementation and seeds isolated capabilities, an owned IPC channel with a queued message, a process-local handle, and Console ownership. PASS requires successful Console claim and reclaim as well as capability, channel, and handle cleanup.
5. BIOS and UEFI QEMU acceptance loops require `ShivaCore: Exit-Cleanup-Selbsttest: PASS`; the boot evidence manifest records `exit_cleanup_validation`.
5. The separate `UserProcessSystem` helper is documented as an isolated scheduler/userspace test model, not the live Ring-3 lifecycle. Its `kill()` now rejects unknown, inconsistent, or already-exited processes instead of always returning `true`.
6. Added structural regression tests asserting that syscall and exception termination share the same terminal orchestrator and that resource cleanup is not audited as process exit. Added a test for unknown/repeated kills in the isolated model.

## Lock and ownership observations

- The `SYSCALL_GATE` guard is dropped before `ipc_lifecycle::release_process()`.
- `release_process()` takes the `CHANNELS` and `HANDLES` locks in separate scopes; it does not hold both simultaneously.
- Console ownership uses the atomic `ConsoleOwner` claim/release operation.
- The scheduler lock is acquired only after resource cleanup; the next process CR3 is read in a separate lock scope.
- These are local path observations, not yet a complete global lock-order proof across every IRQ, timer, and indirect caller. That gate remains open.

## Regression and verification evidence

| Gate | Exact-head result |
|---|---|
| Rustfmt | PASS on prior code HEAD `70c4e5fabcad73976502a587b6db5cdd477ab568`; rerun queued on `9cb29f4100eb4b032077d8c8e93f417a5bc5fc67` |
| Workspace build / tests / Clippy | Pending on exact code HEAD |
| Kernel library tests / Clippy | Pending |
| Rustdoc Debt Ratchet | Pending |
| SDK Build and Test | Pending |
| Repository Governance | Pending |
| Cargo Security Audit | FAIL on prior code HEAD: `RUSTSEC-2026-0724`, `zbus 5.19.0`, medium 5.5; patched in `zbus >=6.9.0`. Rerun queued on current HEAD. |
| BIOS + UEFI QEMU, six CPU profiles | Pending |
| Runtime self-test marker | Pending |
| Real hardware | Not tested |

An earlier intermediate commit `92c125baa7205ffc174df0ab9cf5cf0f8aaa90cb` failed Rustfmt; the exact formatting changes were applied afterward. That failed run is not used as final-head evidence.

Cargo Security Audit on the prior implementation HEAD found `RUSTSEC-2026-0724` in root `Cargo.lock`: `zbus 5.19.0`, severity 5.5 (medium), patched in `zbus >=6.9.0`. It also reported four allowed unmaintained-dependency warnings in the root lockfile (`ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`) and a separate allowed `bincode 1.3.3` warning in the boot lockfile. This branch does not modify any lockfile; dependency remediation is separate scope and remains a security residual.

## Acceptance criteria still open

- Exact-final-HEAD Rust CI, System CI, tests, and Clippy all pass.
- Six-profile BIOS and UEFI QEMU matrix passes with the integrated cleanup self-test reporting PASS.
- IPC cleanup tests cover both last-participant destruction and shared-channel participant release.
- Console reclaim is observed in QEMU when ownership is available; ownership-unavailable self-test output is not counted as console verification.
- Complete lock-order/caller graph includes IRQ, timer, syscall, exception, and indirect cleanup callers.
- ELF and boot-evidence artifacts are bound to the exact final commit/tree.
- No `E2E_VERIFIED` or `VERIFIED` label until the corresponding evidence exists.

## Governance

- `main` was observed at `249cf66ed273eae84991ebc7238068f2c0f04f87`; no write was made to it.
- PR #165 remains open and Draft; its head remains `7825ea49e4346ad8657357fb9fa19634e9c6be9b`.
- PR #175 is a separate Draft stacked PR. No merge was performed.
