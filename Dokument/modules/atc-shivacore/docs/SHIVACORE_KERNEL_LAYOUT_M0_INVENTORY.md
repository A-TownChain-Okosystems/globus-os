# ShivaCore Kernel Layout – M0 Source and Dependency Inventory

> Status: M0_INVENTORY_PARTIAL – source registry and high-level consumer search completed; exhaustive symbol-level graph and executable baseline still open.
> Branch: `refactor/shivacore-kernel-architecture`
> Audit base: `main` @ `b4d506cbff0c0d370fe0ef5507114b66159f175f`
> Audit commit before this report: `f422362543f1f13bc8ed57ae003c6e339a8a200d`

## 1. Scope and method

Read-only review of the active kernel tree, `src/lib.rs`, `src/main.rs`, kernel `Cargo.toml`, root workspace manifest, HAL module facade, CI workflow definitions and GitHub code-search results for `shivacore::`.

No Rust source file was moved or edited. No build, test, image build or QEMU boot was executed by this audit.

## 2. Important structural finding: two compilation roots

The crate has both a library target (`src/lib.rs`) and a binary target (`src/main.rs`).

- `lib.rs` declares the reusable public module surface, including `addr_space`, `apic`, `capability`, `ipc`, `process`, `syscall`, `user_sched`, `userspace`, `vmm`, etc.
- `main.rs` is a separate `no_std`/ `no_main` compilation root and declares its own private modules: `allocator`, `framebuffer`, `gdt`, `hal`, `identity_gate`, `interrupts`, `memory`, `serial`, `services`, `spawn_build`.
- Some names are compiled independently in both roots (e.g. `hal`, `services`; allocator exists as a test-only library module and a binary-local module). They are not automatically one shared module instance.
- `main.rs` imports the library as `shivacore::...` while also compiling local implementation modules. A path migration must therefore update and validate both roots, not merely rearrange `lib.rs`.

**Consequence:** a mass move based only on the proposed directory tree risks breaking the boot binary while leaving library tests apparently intact, or vice versa. M1 must explicitly model both module graphs.

## 3. Source registry and module ownership observations

### Library root (`src/lib.rs`)

Public modules declared at the audited blob:

`addr_space`, `apic`, `atcfs`, `ats1000`, `cap_authority`, `capability`, `console_owner`, `cross_subsystem`, `diagnostics`, `dma_auth`, `elf_loader`, `entropy_gate`, `fault`, `hal`, `identity_check`, `identity_file`, `input_queue`, `ioapic`, `ipc`, `ipc_lifecycle`, `irq`, `irq_bridge`, `irq_routing`, `keccak`, `kernel_caps`, `kernel_init`, `key_events`, `keymap`, `memory_manager`, `process`, `reclaim`, `scheduler`, `security`, `syscall`, `syscall_gate`, `system`, `timer`, `user_sched`, `userspace`, `vfs`, `vmm`, `boot_devices`, `pci_scan`, `ramdisk`, `screen`, `services`, `spawn`. Test-only library modules include `allocator` and `lkm`.

The complete module registry blob is recorded below. This list must be reconciled against the full recursive tree and Cargo cfgs before any move.

### Binary root (`src/main.rs`)

Private binary modules: `allocator`, `framebuffer`, `gdt`, `hal`, `identity_gate`, `interrupts`, `memory`, `serial`, `services`, `spawn_build`.

Notable design point: the target architecture's `arch/x86_64/` grouping must preserve the binary's actual entry/interrupt/GDT path; the library's public modules alone do not describe the boot image.

## 4. Manifest and toolchain findings

Kernel `Cargo.toml`:
- package/crate: `shivacore`
- edition: 2024
- `rust-version = "1.100"`
- library path: `src/lib.rs`
- binary path defaults to `src/main.rs`, gated by `x86-boot`
- `x86-boot` feature activates bootloader_api, x86_64, UART, PIC, bitmap font and lazy_static.
- Local dependencies include `system/entropy-core`, `system/diagnostics`, `system/shivacore-api`, and `system/identity-core`.

Root workspace:
- `modules/atc-shivacore/kernel` is a workspace member.
- `modules/atc-shivacore/boot` is explicitly excluded because its bootloader dependency requires Nightly.
- Workspace package Rust version is also `1.100`; release kernel profile uses `panic = "abort"`.

The kernel boot workflow explicitly installs Rust `1.100.0` and target `x86_64-unknown-none`; the image builder is run with `cargo +nightly` in its excluded standalone workspace.

**Decision:** do not add a kernel-local `rust-toolchain.toml` in M1. Toolchain ownership already exists at workspace/CI level; adding a second pin could create drift. Revisit only if the normative toolchain policy explicitly requires a crate-local pin.

## 5. External references

GitHub code search for `shivacore::` returned 35 matches across the repository (search result is bounded, not a proof of zero further references). Material external consumers include:

- `modules/atc-shivacore/boot/src/main.rs` – image builder depends on the kernel crate.
- `modules/atc-shivacore/greeter/src/main.rs` – external crate reference.
- `modules/atc-shivacore/init_program/src/main.rs` and its binaries – external crate references.
- `modules/atc-shivacore/service_space/src/*` – service-space integration references.
- `system/runtime/src/core_api.rs` and `system/runtime/src/lib.rs` – runtime integration references.
- `modules/atc-shivacore/kernel/src/main.rs`, `spawn_build.rs`, `identity_gate.rs`, `syscall.rs`, `syscall_gate.rs`, `interrupts.rs`, `framebuffer.rs`, `input_queue.rs` – internal or binary/library path usage.

**Constraint:** keep existing public `shivacore::...` paths stable through re-exports during the migration. The exact symbol-to-file and `crate::` reference graph remains a required M0 follow-up; GitHub search for one token is not sufficient for a safe bulk move.

## 6. CI and baseline evidence

Relevant workflow files discovered:
- `.github/workflows/shivacore-kernel.yml` (boot build + BIOS/UEFI QEMU smoke tests; matrix CPU targets; evidence manifest).
- `.github/workflows/rust-ci.yml`
- `.github/workflows/test-suite.yml`

At audit time, main still points to baseline SHA `b4d506cbff0c0d370fe0ef5507114b66159f175f`.

Actions runs associated with that SHA included:
- SDK Build and Test run `46731475162`: success.
- Repository Governance run `46731475137`: success.
- GlobusOS System CI run `46731475230`: in progress at query time.
- Earlier System CI run `46676480242`: success.
- Earlier Rust CI run `46658526933`: success.
- Cargo Security Audit run `46658526556`: failure.
- Earlier CodeQL `46658526954`: success.
- Earlier ATC Test Suite `46658527071`: success.

These are repository-level runs at the baseline SHA, not a fresh local execution and not proof that the proposed layout migration passes. The Cargo Security Audit failure and the in-progress System CI must remain visible as baseline residuals until their exact job/step causes are inspected. The dedicated kernel boot workflow was not listed among the queried latest run set; its status must be queried directly before claiming a fresh boot baseline.

## 7. M0 issues to resolve before file moves

1. Produce a complete symbol/path dependency graph for both `lib.rs` and `main.rs`.
2. Enumerate all `crate::`, `shivacore::`, `include!`, `#[path]`, macro, build-script and generated-file references.
3. Identify all test modules, integration tests, examples, benches and boot builder assumptions.
4. Fetch exact kernel boot workflow run IDs and inspect every required step/log/artifact for the baseline SHA.
5. Establish a reproducible baseline command set for library tests, binary build, BIOS/UEFI image build and QEMU smoke test.
6. Reconcile all files under `kernel/src/` against the module registry. Unreferenced files must be classified, not silently deleted.
7. Only then author additive module facades and test both compilation roots.

## 8. File SHA evidence at baseline

- `kernel/src/lib.rs`: `4752af44d3552e49ba60b3cf7870642257124687`
- `kernel/src/main.rs`: `fef9004d22ae15da6c3905620185fe8547cae703`
- `kernel/Cargo.toml`: `9043f13a948d55e9e039524b6cdb97b7801d69c7`
- `kernel/src/hal/mod.rs`: `babe7db64b8cb7c87c061deedeabf6365da6e8e8`
- `Cargo.toml` root workspace: fetched at baseline SHA `b4d506cbff0c0d370fe0ef5507114b66159f175f`
- `.github/workflows/shivacore-kernel.yml`: `946bfdc76e732f7a4d2e16e39bb0d1855b709b4c`
- `.github/workflows/rust-ci.yml`: `6569e1bb107aa4c64bc8e0be3351723a7d5adfa0`
- `.github/workflows/test-suite.yml`: `0e97dbd584c08bd370425a0e1c9b2b7e5dcf3930`

## 9. Status

M0 is **PARTIAL**, not complete. The high-level module roots, manifests, CI workflow definitions and bounded external symbol search are inventoried. No source relocation is authorized by this report. Next action is exact workflow evidence retrieval and full symbol-level dependency closure.


## 10. Symbol-reference search refinement (bounded GitHub code search)

Additional repository code-search queries at the same baseline returned:
- `crate::` under `modules/atc-shivacore/kernel`: 34 matches; returned paths include `kernel_init.rs`, `syscall_gate.rs`, `irq_bridge.rs`, `cap_authority.rs`, `kernel_caps.rs`, `syscall.rs`, `addr_space.rs`, `process.rs`, `user_sched.rs`, `ipc.rs`, `ipc_lifecycle.rs`, `services.rs`, `scheduler.rs`, `system.rs`, `main.rs`, and binary-only support files.
- `shivacore::` under the kernel path: 9 matches; includes the library root and boot-binary-local source files `main.rs`, `spawn_build.rs`, `identity_gate.rs`, `framebuffer.rs`, `syscall.rs`, `syscall_gate.rs`, `interrupts.rs`, `input_queue.rs`.
- `macro_rules!` under the kernel path: 2 files, `serial.rs` and `framebuffer.rs`. Macro export/import scope must be preserved during moves.
- `include!` and `#[path]` searches returned zero matches. This is a bounded GitHub code-search result, not a local compiler-expanded proof.

The search confirms a non-trivial intra-crate graph and macro-bearing binary modules. It does not expose every symbol edge or generated dependency; compiler-driven validation remains mandatory.
