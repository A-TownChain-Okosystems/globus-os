# 02 – ShivaCore Boundary

ShivaCore ist Microkernel und zentrale TCB. Dieser Bereich dokumentiert die Verträge, über die GlobusOS Kernelmechanismen konsumiert.

## Dokumente
- [Kernelarchitektur](KERNEL_ARCHITECTURE.md)
- [Kernel-ABI](KERNEL_ABI.md)
- [Syscall-Modell](SYSCALL_MODEL.md)
- [IPC-Architektur](IPC_ARCHITECTURE.md)
- [Capability-Modell](CAPABILITY_MODEL.md)

## SSOT
Kernel: `modules/atc-shivacore/kernel/`; ABI: `system/shivacore-api/`. Keine zweite ABI-, Syscall-, IPC-, AddressSpace- oder Capability-Implementierung anlegen.