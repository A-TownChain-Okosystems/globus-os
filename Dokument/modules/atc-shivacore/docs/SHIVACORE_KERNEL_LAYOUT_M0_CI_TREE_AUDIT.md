# ShivaCore Kernel Layout – M0 Tree and CI Evidence Addendum

> Audit date: 2026-12-01
> PR branch: `refactor/shivacore-kernel-architecture`
> PR HEAD observed: `f5e71564883441f386379782ac8107dcb1a05ce4`
> Baseline/main: `b4d506cbff0c0d370fe0ef5507114b66159f175f`
> Scope: read-only recursive tree and GitHub Actions inspection; no Rust source modifications.

## 1. Recursive source-tree inventory

Git Trees API at baseline `b4d506cbff0c0d370fe0ef5507114b66159f175f` returned `truncated=false` and 59 Rust files under `modules/atc-shivacore/kernel/src/`.

The inventory below records each path and baseline blob SHA. This is a path inventory, not a symbol-level dependency graph.

| Source path | Blob SHA |
|---|---|
| `addr_space.rs` | `5361b7efd0fd0970d7f4792d3f8b05c86993aa73` |
| `allocator.rs` | `3ae4ed5d44bbe3bd391dc8db48a014d975016d08` |
| `apic.rs` | `a102516137114a9c9cf38d42843f05b4fd5543d7` |
| `atcfs.rs` | `19912cf4e606e3659659bada75afea9b918ac957` |
| `ats1000.rs` | `9dc015c125c6f9ebb52b1335146cf67244e2408c` |
| `boot_devices.rs` | `18373647caa7dd8f4910656350cf49ce05492e66` |
| `cap_authority.rs` | `3b026dafbc17beb9220430fe86626c27cfc36ea8` |
| `capability.rs` | `719cb0b10c7830898ba72459000f8756e88be2f7` |
| `console_owner.rs` | `58db5c853fbc7ad00ff8083a006a91a6c0d90be7` |
| `cross_subsystem.rs` | `76dfad43b2bd0e644aa958bec8e3ba09b778194a` |
| `diagnostics.rs` | `413ff1bbe7334b49a54481c4d5a14e7ca4e86618` |
| `dma_auth.rs` | `256a487021051a434013556a6f0b257a17149b42` |
| `elf_loader.rs` | `f0fe457b68b07a67fbd7859b7087fd5f4449bf15` |
| `entropy_gate.rs` | `2d2478319994b94ae2dc9930f40098cede0e885c` |
| `fault.rs` | `616ee37d6f0d2d9c94b464363190b28c4b648ed4` |
| `framebuffer.rs` | `b3328f8b57706afdecd46a74aaf50fbd900848a7` |
| `gdt.rs` | `14d791de86d61aeb22b31323b859f8470242b350` |
| `hal/cpu.rs` | `081d922ea0fd2d99f11f77646f959e5ef489d8cc` |
| `hal/mod.rs` | `babe7db64b8cb7c87c061deedeabf6365da6e8e8` |
| `identity_check.rs` | `07b4211d230ad7bfdf73d63bc361af0cccc77043` |
| `identity_file.rs` | `79786b821cbc5ac2d437353f81ff2b080e3b2bba` |
| `identity_gate.rs` | `fc83e30bdf008d7b83d8bbbd86ee3ceba4303f5c` |
| `input_queue.rs` | `19a5c8adf941178829c6fa80ad502d6d716ac6ac` |
| `interrupts.rs` | `8e7bf27b753203f43476ad1c6085da54b74abf1c` |
| `ioapic.rs` | `cba1b02d652537b0f8011dade66539dae5579e77` |
| `ipc.rs` | `98038518250a5ef22b34f773c7dc85cd22ec664d` |
| `ipc_lifecycle.rs` | `955564802e0475a70202ce9a171e2bde7342af71` |
| `irq.rs` | `565c7f168988be0f3f97f3f4fb616fec5f4a4983` |
| `irq_bridge.rs` | `fb3feaec809fa4e35c47a2dd0b889524a1dad0cd` |
| `irq_routing.rs` | `47808a856996499456a99c383647265474f6dae5` |
| `keccak.rs` | `2ea263c844d3dc460a977b161eecc34681fed206` |
| `kernel_caps.rs` | `09d45105160587ffaa454723226f0793b02784e3` |
| `kernel_init.rs` | `da06a205d8a5390ca25b5cbd8b8ba1e2cef1fdd7` |
| `key_events.rs` | `d138e199b11d90efbce686138de1ccd6429ba1ce` |
| `keymap.rs` | `1a538abee760faf37cb9a31a6db1e04964a4005c` |
| `lib.rs` | `4752af44d3552e49ba60b3cf7870642257124687` |
| `lkm.rs` | `c6c76e478269680030661f5a8233499942834837` |
| `main.rs` | `fef9004d22ae15da6c3905620185fe8547cae703` |
| `memory.rs` | `bfa945119cc10ebe809616bfb926f872518ba82f` |
| `memory_manager.rs` | `1035052332e5175a485388df1f9d9584fc3b4895` |
| `pci_scan.rs` | `6215457d62d468fb3b4eb41937201a591af0cb27` |
| `process.rs` | `85a2f3e6f59a8b3c23a0100b1a658bb86b494b71` |
| `ramdisk.rs` | `60d2ab784372540dd5d8336c4032d67e9c38c3be` |
| `reclaim.rs` | `4a8b3bfb2a3d402e60faccafb719e6e190d5a24f` |
| `scheduler.rs` | `b9607089e5c7bf7653677f4439d55f1975f0989a` |
| `screen.rs` | `87b1f9f4a4f755d41a4f1fbd8e2378c7e8d92292` |
| `security.rs` | `2d34e074fbef5957bae4eff7ac421d4d6cda7755` |
| `serial.rs` | `613d6e434b9d08e23994ef2722bc6474f090ad6e` |
| `services.rs` | `b6d9fa13da4b3dacfacc20e4df4eed78662303cb` |
| `spawn.rs` | `e7e22b94767ffca28f99dfb6cfd84721abbcbb52` |
| `spawn_build.rs` | `fa8981c6c26333f3361a515d7ddb72736a382043` |
| `syscall.rs` | `6c06df6d9eb7b2c3bb6fbad290d8fc3249ef0cb2` |
| `syscall_gate.rs` | `f161b3e081a4a80720a1cf9f420d6c899fcbebf6` |
| `system.rs` | `6dc23d6cfceb828a470362bb78a25277dbd933f4` |
| `timer.rs` | `ef693a645ac385bad2f9f3b3f3ff89e40d978c96` |
| `user_sched.rs` | `36f155e881af18d5cb379f9d930acd8513b5dd22` |
| `userspace.rs` | `9ed3c176cade90c265697d9696dd9af2bedfd827` |
| `vfs.rs` | `866e533e0dca9e94713ec384d7e38ed0c4b1f9c8` |
| `vmm.rs` | `a6f98b8dcaa988a140d58c65f17f699f6627cebf` |

## 2. Compilation-root reconciliation

The current library root declares public modules in `lib.rs`; test-only declarations include `allocator` and `lkm`. The binary root independently declares `allocator`, `framebuffer`, `gdt`, `hal`, `identity_gate`, `interrupts`, `memory`, `serial`, `services`, and `spawn_build`.

The following constraints are confirmed directly by the source:
- `main.rs` uses both local binary modules and the `shivacore::...` library namespace.
- The binary-local `hal` and `services` are not the library modules merely because their names match.
- `allocator.rs` is test-only in the library but compiled in the boot binary.
- `hal/mod.rs` declares the nested `hal/cpu.rs` module.
- `main.rs` directly references `crate::interrupts` and `crate::memory`; those paths must be preserved or updated with the binary root.

Classification is not complete for every source file: conditional compilation, symbol reachability, test-only reachability, and ownership boundaries still need a compiler-backed graph. Do not infer that a file is dead or safe to move from its absence in a simple public module list.

## 3. Current PR-head CI snapshot

GitHub Actions runs observed for PR HEAD `f5e71564883441f386379782ac8107dcb1a05ce4` on 2026-12-01:

| Workflow | Run ID | Observed result |
|---|---:|---|
| SDK Build and Test | `46732044268` | SUCCESS |
| Repository Governance | `46732043985` | SUCCESS |
| Dependency Review | `46732043658` | SUCCESS |
| Code Quality: PR #149 | `46732034917` | SUCCESS |
| ATC Test Suite | `46732043845` | IN_PROGRESS at inspection |
| CodeQL | `46732043697` | IN_PROGRESS at inspection |
| Rust CI | `46732043661` | IN_PROGRESS at inspection |
| GlobusOS System CI | `46732043635` | IN_PROGRESS at inspection |
| Cargo Security Audit | `46732043800` | FAILURE |

These workflow states are a time-bounded snapshot, not a final CI verdict. Rust CI had completed formatting and was in the workspace build step; its test, clippy, and kernel-library steps had not yet run at inspection.

## 4. Cargo Security Audit failure – exact finding

Failed run: `46732043800`, job `cargo-audit`, job ID `142945754416`.

The audit step scanned the repository root `Cargo.lock` (522 crate dependencies) and found:
- `curve25519-dalek 4.1.3`: vulnerability `RUSTSEC-2026-0620`, dated 2026-11-29; advisory states fixed version `>=5.1.0`.
- Four allowed unmaintained warnings: `ttf-parser 0.25.1`, `zbus_names 4.3.5`, `zvariant 5.15.1`, and `zvariant_derive 5.15.1`.
- The separate boot-builder lockfile had one allowed warning for `bincode 1.3.3`; the greeter and init-program lockfiles had no reported finding in this log.

The failing audit is repository-wide and is not introduced by the documentation-only PR #149 commits. It is nevertheless a current branch check failure and must remain visible as a security residual. Do not suppress the advisory or alter unrelated dependency ownership inside the kernel-layout migration. Route remediation through the existing dependency-security workstream/PR and revalidate the lockfile at the exact resulting SHA.

## 5. Boot evidence status

The workflow definition `.github/workflows/shivacore-kernel.yml` at baseline blob `946bfdc76e732f7a4d2e16e39bb0d1855b709b4c` defines:
- Kernel ELF build for `x86_64-unknown-none` with `x86-boot`.
- Init-program build and BIOS/UEFI image creation.
- QEMU CPU model validation.
- BIOS and UEFI smoke tests with single-entry, no-panic/no-reset, ACPI, Ring-3, syscall, scheduler, process-exit, reclamation and register-checkpoint markers.
- SHA-bound evidence manifests with source SHA, run/job identity, toolchain/QEMU metadata, image/log SHA-256 values, and explicit Secure Boot/bare-metal residuals.

However, this audit did not obtain a successful workflow run and artifact manifest bound to baseline `b4d506c...` or PR HEAD `f5e7156...`. Workflow-definition presence is not boot evidence. A boot workflow run must be located and inspected before marking either baseline or migration boot-verified.

## 6. M0 gate

**Status remains PARTIAL / BLOCKED_FOR_SOURCE_MOVES.**

Completed:
- Recursive source-tree enumeration: 59 Rust files, not truncated.
- Library and binary compilation roots inspected.
- Kernel manifest and toolchain ownership inspected.
- PR-head CI snapshot and Cargo Audit failure cause captured.
- Boot workflow acceptance contract inspected.

Still required:
1. Complete symbol-level dependency closure for both compilation roots, including macros, cfgs, build scripts, generated inputs, integration tests, examples and benches.
2. Locate a successful SHA-matched kernel boot run and inspect all matrix jobs, steps, logs, manifests and artifact hashes.
3. Establish baseline library, boot-binary, image-builder, BIOS-QEMU and UEFI-QEMU results.
4. Classify each source file by ownership and target group, including service/driver leakage and duplicate responsibilities.
5. Only after those gates pass, introduce additive facades/re-exports and migrate one bounded subsystem at a time.

No Rust source file was moved or edited by this addendum.
