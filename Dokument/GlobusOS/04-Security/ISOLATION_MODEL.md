# Isolation-Modell

Zu unterscheiden: CPU privilege levels, address-space isolation, process/service boundaries, capability authority, IPC access control, device/DMA isolation und filesystem namespaces.

Für jede Grenze festlegen: trusted/untrusted side, mechanism owner, policy owner, entry points, shared memory, object transfer, revocation, fault containment, side channels, restart semantics und tests. IOMMU enforcement und vollständige User-Space-Service-Isolation nicht ohne Hardware-/E2E-Evidence bestätigen.