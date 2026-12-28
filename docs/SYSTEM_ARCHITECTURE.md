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


## 9. GlobusOS full PC platform target

**Requirement class:** strategic product requirement / implementation-neutral target  
**Authority:** subordinate to ATC-ARCH-001 and ATC-ARCH-002; no role or ownership change  
**Baseline:** GlobusOS main `7bf8edb0721d0238bbd1b99efb821b07186356da` (2026-12-27)  
**Status:** LONG-TERM TARGET — not a statement of current implementation or production readiness.

### 9.1 Product objective

GlobusOS SHALL be developed as a fully standalone, native PC operating system intended to serve as a daily desktop and productivity platform capable, after qualification, of replacing Windows and Linux for the declared supported hardware and workload profiles.

This objective extends beyond kernel boot: it includes installation and recovery, a complete desktop, networking and internet access, hardware enablement, application distribution, developer tooling, security lifecycle, and compatibility for selected third-party applications and games.

### 9.2 Immutable architecture boundaries

1. **KAI-OS** remains the overarching system-architecture identity; it is not a second operating system or kernel.
2. **GlobusOS** is the single native PC operating system and owns the OS service environment, desktop, platform services, device lifecycle, packages, updates and recovery.
3. **ShivaCore** is the sole native microkernel and kernel/TCB implementation.
4. **A-TownChain** provides native blockchain and ecosystem integration through explicit GlobusOS interfaces; chain policy and AI services remain outside the kernel TCB.
5. **ATC-VM** remains an independent virtual execution environment. Ordinary desktop applications MUST NOT require ATC-VM unless their application contract explicitly targets it.
6. No second kernel, HAL, driver registry, VFS, network stack, graphics stack, package authority, capability authority or runtime may be introduced where a canonical implementation already exists.

### 9.3 Seven product domains

| Domain | Required platform capability |
|---|---|
| Kernel | CPU/platform bring-up, SMP, memory management, scheduling, IPC, exceptions and syscall ABI |
| Hardware | PCIe, MMIO, DMA, IOMMU, NVMe/SATA, USB, GPU, audio, Ethernet, Wi-Fi, Bluetooth and power management |
| Desktop | Display server/compositor, window management, login, sessions, users, multi-monitor, input, accessibility and settings |
| Internet | Native network stack, sockets, DNS, TLS integration, browser platform, Ethernet and wireless connectivity |
| Gaming | GPU acceleration, Vulkan, graphics presentation, audio/input, game runtime and bounded compatibility support |
| Software | Native application ABI/SDK, package manager, developer tools, Win32/Win64 compatibility, selected Linux ABI compatibility |
| Security | Secure Boot, TPM/measured boot, storage encryption, capability-based sandboxing, signed updates, rollback and recovery |

### 9.4 Application and graphics compatibility strategy

- Native GlobusOS applications are the preferred execution path.
- Windows compatibility MUST be implemented as a user-space compatibility environment with explicit API/version coverage; it MUST NOT introduce a Windows-derived kernel.
- Linux compatibility is limited to selected user-space ABI and service contracts. It MUST NOT depend on booting or embedding the Linux kernel.
- Vulkan is the preferred cross-platform graphics API boundary where hardware and driver support permit.
- Direct3D-to-Vulkan translation MAY be provided as a user-space compatibility component. It is not a substitute for native GPU memory management, command submission, synchronization, reset and device-isolation contracts.
- Virtualization MAY be used for applications that cannot be safely or economically supported through native compatibility. It is an optional execution path, not a prerequisite for ordinary applications.
- DRM, kernel-mode anti-cheat, proprietary drivers and other applications requiring unsupported privileged host interfaces MUST be recorded as explicit compatibility limitations until individually qualified.

### 9.5 Platform and qualification rules

x86_64 and ARM64 are separate native platform targets. Each architecture MUST have its own boot, firmware, interrupt-controller, MMU/page-table, SMP, PCIe or platform-bus, DMA/IOMMU and driver qualification evidence. Shared interfaces are preferred; architecture-specific mechanisms remain isolated behind those interfaces.

QEMU evidence, compile evidence, source presence, CI success and physical-hardware qualification MUST remain distinct. A result on one architecture or device MUST NOT qualify another architecture, model or revision.

### 9.6 Replacement-readiness acceptance

GlobusOS MUST NOT be described as a Windows/Linux replacement for a declared profile until evidence demonstrates all applicable gates:

1. standalone installation, first boot, upgrade, rollback and recovery without another operating system;
2. stable desktop login, user/session lifecycle, multi-monitor and ordinary peripheral operation;
3. internet access through supported wired and wireless profiles, including secure browser operation;
4. model/revision-specific support for the published CPU, storage, graphics, audio and input hardware list;
5. reproducible installation and operation of the declared native application set;
6. reproducible operation of the declared Windows and Linux compatibility test suites and game set, with exclusions disclosed;
7. signed security updates, vulnerability response, storage protection and recovery tests;
8. independent physical-hardware qualification for x86_64 and ARM64 separately.

Passing these gates qualifies only the explicitly declared hardware and workload profiles. It does not imply universal PC, application or game compatibility.

### 9.7 Evidence and status discipline

Every capability is tracked as specified, implemented, tested, QEMU-qualified, physically qualified or verified at an exact source and artifact SHA. Missing or stale evidence remains NOT_TESTED, BLOCKED or RESIDUAL as appropriate. CI green is not VERIFIED. Strategic target statements MUST NOT be copied into implementation status as achieved capability.
