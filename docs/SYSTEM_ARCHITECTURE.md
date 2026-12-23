# GlobusOS System Architecture v1

**Status:** active architecture baseline  
**Updated:** 2026-09-15  
**Lifecycle:** development / NOT_READY

## 1. Authority model

GlobusOS is userspace above ShivaCore. ShivaCore remains the kernel/TCB and owns capabilities, address spaces, scheduling, IPC primitives, interrupts and low-level resource control. GlobusOS does not place AI, blockchain or desktop policy into the kernel.

```text
Applications
    |
Aurora AI / Desktop / Shell
    |
GlobusOS service layer
    |-- service manager
    |-- security / identity / settings
    |-- process / runtime
    |-- VFS / storage
    |-- network
    |-- device services
    |-- graphics / audio
    |-- package / update / recovery
    |-- wallet integration boundary
    |
IPC + capabilities
    |
ShivaCore
    |
HAL / firmware
    |
Hardware
```

## 2. Repository implementation

The `system/` workspace is the canonical GlobusOS userspace foundation. Each crate is intentionally narrow so services can be isolated behind IPC boundaries.

| Crate | Responsibility | Current boundary |
|---|---|---|
| `globus-system-core` | System lifecycle and kernel-facing identity | implemented foundation |
| `globus-ipc` | Message/endpoint model | implemented foundation |
| `globus-security` | Explicit capability authorization | implemented foundation |
| `globus-process` | Process/thread lifecycle | implemented foundation |
| `globus-memory` | Address-space and page policy | implemented foundation |
| `globus-vfs` | VFS namespace and mounts | implemented foundation |
| `globus-net` | Network policy/socket boundary | contract; hardware/network stack incomplete |
| `globus-devices` | Device/driver service registry | contract + hardware-facing device modules |
| `globus-services` | Service lifecycle/dependency order | implemented foundation |
| `globus-graphics` | Display/compositor/GPU boundary | Desktop Core implemented; hardware GPU backend incomplete |
| `globus-audio` | Audio service boundary | service boundary |
| `globus-package` | Signed package metadata verification | implemented boundary |
| `globus-update` | Atomic A/B update and rollback state | implemented state-machine boundary |
| `globus-runtime` | Integrated userspace runtime | integration foundation |
| `globus-identity` | Identity/authentication/recovery contract | implemented boundary |
| `globus-wallet-service` | Wallet integration boundary | implemented boundary; production key storage incomplete |
| `globus-settings` | Settings service/UI boundary | implemented foundation |

## 3. Boot contract

```text
UEFI/firmware
  -> bootloader
  -> ShivaCore
  -> capability/IPC initialization
  -> GlobusOS init/service manager
  -> security + devices + storage + network
  -> runtime + graphics + audio
  -> identity/login + wallet boundary
  -> Aurora / desktop / applications
```

A service is not trusted merely because it starts successfully. Its authority must be represented by explicit capabilities and policy.

## 4. Hardware dependency chain

Hardware-dependent work follows this order:

```text
UEFI / ACPI
  -> PCIe discovery
  -> IOMMU configuration
  -> DMA domains
  -> device MMIO
  -> interrupts / MSI-X
  -> driver service
  -> userspace API
```

Storage:

```text
NVMe controller
  -> submission/completion queues
  -> DMA buffers
  -> block layer
  -> filesystem
  -> VFS
  -> application
```

Networking:

```text
PCIe NIC
  -> IOMMU/DMA
  -> RX/TX rings
  -> Ethernet driver
  -> network stack
  -> socket API
  -> application
```

The repository currently contains hardware-facing contracts/modules for PCI, IOMMU, NVMe and Ethernet. These are not by themselves evidence of a working target-hardware driver.

## 5. Security invariants

1. No ambient authority.
2. Deny by default.
3. AI services are outside the ShivaCore TCB.
4. Blockchain services are outside the ShivaCore TCB.
5. Drivers are isolated services where the platform permits it.
6. Package installation requires metadata/integrity/signature evidence.
7. Updates must support verification and rollback.
8. A component test does not imply system-wide production readiness.
9. Private wallet/recovery material must remain behind protected identity/key boundaries.

## 6. Ecosystem boundaries

```text
ATCLang -> ATC-VM -> A-TownChain
                 ^
                 |
        explicit GlobusOS API

Aurora -> GlobusOS IPC/API -> ShivaCore

GlobusOS Identity -> wallet integration -> A-TownChain identity
```

The VM is the boundary between chain execution and the Rust system/network track. GlobusOS may host ATC tooling but does not make chain semantics a kernel responsibility.

## 7. Readiness and evidence

The canonical readiness progression is:

`NOT_PLANNED -> DESIGNED -> IMPLEMENTED -> TESTED -> AUDITED -> PRODUCTION_READY`

Source code presence means `IMPLEMENTED` only where the implementation is actually present. Hardware-dependent features require reproducible hardware/emulator evidence. Security-sensitive components require review/audit evidence before `PRODUCTION_READY`.

See [`../STATUS.md`](../STATUS.md) and [`OS_STANDARD_COMPONENTS.md`](OS_STANDARD_COMPONENTS.md) for the current project state and complete component coverage.


## 8. KAI-OS architecture benchmark (2027)

**Document key:** KAI-ARCH-2027  
**Status:** benchmark baseline / implementation-neutral  
**Baseline:** GlobusOS main at `249cf66ed273eae84991ebc7238068f2c0f04f87` (2026-12-23)  
**Authority:** This benchmark informs GlobusOS design; it does not supersede ATC-ARCH-001/002 or create a second OS/kernel.

### 8.1 Comparison dimensions and reference systems

| Reference | Practice to evaluate | Adoptable principle | Explicit non-goal |
|---|---|---|---|
| Linux | Hardware enablement, driver model, PCI/ACPI breadth, operational tooling | Mature hardware discovery, driver lifecycle, observability and compatibility discipline | Do not import Linux kernel architecture or duplicate its driver stack |
| seL4 | Capability security, authority minimization, formal assurance | Explicit capability transfer, least authority, auditable TCB boundaries | Do not claim formal verification or seL4-equivalent assurance without proof |
| Asterinas | Rust kernel engineering and unsafe-code containment | Small audited unsafe boundary, safe abstractions, explicit invariants | Do not replace ShivaCore or create a parallel kernel |
| Redox OS | Rust services and userspace-oriented OS decomposition | Service boundaries, message passing and driver isolation where feasible | Do not clone Redox service APIs or split canonical GlobusOS crates |
| FreeBSD | Storage, networking, stable interfaces and system integration | Layered block/network interfaces, lifecycle and recovery discipline | Do not introduce a second VFS, network stack or storage implementation |

### 8.2 Architecture decisions

1. **Kernel/TCB:** ShivaCore remains the only kernel and trusted computing base. GlobusOS remains the system/service environment above it.
2. **Hardware ownership:** GlobusOS owns platform inventory, device registry and driver-service lifecycle; ShivaCore owns low-level primitives and enforcement. No driver may bypass capability policy.
3. **Memory and I/O:** PCI BAR/MMIO, DMA and interrupt resources must have explicit ownership, validated ranges, revocation semantics and teardown ordering.
4. **Drivers:** Prefer isolated services and narrow interfaces, but do not claim isolation until the runtime and enforcement path exist and are tested.
5. **Storage/network:** Preserve one canonical block/VFS/network implementation. Define contracts before adding backends.
6. **Rust safety:** Unsafe code must be localized, justified with invariants, reviewed and covered by positive and negative tests. A zero-unsafe target is not imposed where hardware interfaces require audited unsafe operations.
7. **Evidence:** Distinguish source implementation, test execution, exact-SHA CI, emulator qualification, physical hardware qualification and independent verification.

### 8.3 2027 engineering priorities

| Priority | Scope | Exit evidence |
|---|---|---|
| P0 / Q1 | MMIO window lifecycle; LAPIC/IOAPIC registry ownership; PCI BAR sizing/conflict checks; SMP TLB shootdown; QEMU map/unmap regressions | Exact-SHA tests, negative tests, teardown/race tests, QEMU logs |
| P1 / Q2 | DMA ownership, IOMMU domains (Intel VT-d / AMD-Vi), interrupt remapping, bounded waits/timeouts | Unauthorized-DMA and stale-domain rejection, reset/timeout tests |
| P2 / Q2–Q3 | Block interface, NVMe queues, ATCFS integration, mount/unmount and recovery | I/O fault injection, recovery and consistency tests |
| P3 / Q3 | Process lifecycle, versioned syscalls, capabilities, Ethernet/IP/TCP/sockets/IPC | ABI compatibility, authorization, protocol and E2E tests |
| P4 / Q4 | Display/GPU, compositor, input, package/update, installer, Secure Boot/TPM | Device-specific qualification, signed boot/update and rollback evidence |

### 8.4 Benchmark governance

- Linux, seL4, Asterinas, Redox and FreeBSD are reference systems, not implementation dependencies.
- Every adopted practice must map to an existing GlobusOS/GlobusOS-system or ShivaCore owner and a testable requirement.
- No second kernel, driver registry, VFS, network stack, block layer, capability system or runtime may be introduced.
- A benchmark comparison is design evidence only; it does not imply implementation, CI verification or production readiness.
- Revisit this benchmark when the canonical architecture or threat model changes.
