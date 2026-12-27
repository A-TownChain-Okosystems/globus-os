# SHIVACORE-BOOT-001 — Boot diagnostics and build contract

Date: 2026-12-25
Repository: A-TownChain-Okosystems/globus-os
Base: main @ 249cf66ed273eae84991ebc7238068f2c0f04f87

## Scope

This implementation PR owns the runtime and acceptance-gate changes:

1. Early visual diagnostics: initialize the bootloader-provided framebuffer immediately after CPU compatibility validation, before ACPI table validation. This allows later ACPI and memory-stage failures to be visible on screen as well as COM1.
2. Panic-path safety: remove heap formatting and audit-registry operations from the panic handler. Emergency output uses a direct COM1 writer with no allocator, spinlock, framebuffer lock, or unbounded UART wait.
3. Build/boot workflow contract: the kernel CI uses the root workspace's `kernel` profile and matching artifact path, consistent with `scripts/qemu_boot.sh`.
4. BIOS and UEFI acceptance gates require the early framebuffer marker to precede ACPI validation on every configured QEMU CPU profile.

## Corrected defects

- Framebuffer initialization previously occurred only after ACPI validation; early ACPI failures therefore had serial-only diagnostics.
- The panic handler used `alloc::format!`, audit recording, and audit-entry cloning. A heap failure or lock failure could trigger a secondary panic or prevent the diagnostic from being emitted.
- The kernel CI workflow used `--release` and the `release/shivacore` artifact path, while the actual boot script and root profile use `--profile kernel` and `kernel/shivacore`.
- The first CI attempt showed that the workflow acceptance check was on a separate documentation PR and therefore ran without the early-framebuffer implementation. The gate now lives with the implementation in PR #169; PR #170 is kept documentation-only.

## Verification boundary

- Source edits are committed to feature branches only.
- This audit does not claim a local bare-metal build, QEMU boot, or physical-hardware boot.
- Required gates: Rust formatting/checks, the kernel bare-metal build, BIOS and UEFI QEMU smoke jobs for all six configured CPU profiles, and inspection of serial/framebuffer boot markers on the exact PR HEAD.
- QEMU success is not physical-hardware verification.
- PR #165 remains the separate MMIO implementation track; this patch does not change its MMIO mapping lifecycle.

## Acceptance criteria

- The early framebuffer marker appears before ACPI validation begins in BIOS and UEFI logs.
- The panic handler contains no heap allocation, audit-registry call, or spinlock acquisition.
- Emergency UART polling is bounded.
- README command, CI kernel build command, and expected ELF paths match `scripts/qemu_boot.sh`.
- All six CPU-profile jobs complete BIOS and UEFI gates successfully on the exact PR HEAD.
- All required CI jobs pass on the exact feature-branch HEAD before acceptance.
