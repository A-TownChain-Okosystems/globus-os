# Memory-Architektur

`system/memory` ist vorhandener Package-Anker. Frame-Authority, page tables, address-space construction und mapping enforcement sind gegen ShivaCore abzugrenzen.

Verträge: frame ownership, alloc/free, mapping/unmapping, permissions, W^X, page faults, COW/shared memory, pinning/DMA, reclaim, zeroing, process teardown und recovery. Keine zweite AddressSpace-Implementierung anlegen.