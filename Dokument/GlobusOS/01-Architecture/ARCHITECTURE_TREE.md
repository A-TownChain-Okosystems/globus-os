# Architekturbaum

```text
GlobusOS
├── ShivaCore Boundary: Kernel mechanisms / minimal TCB
├── Kernel Interfaces: ABI / syscalls / IPC / capabilities
├── Hardware & Platform: CPU / HAL / IRQ / bus / DMA primitives
├── System Subsystems: memory / process / scheduler / devices
│   └── VFS / storage / networking / graphics / audio / input
├── System Services: init / supervision / device / storage / network
│   └── security / update / logging / session
├── User Space: runtime / libraries / shell / login / applications
└── Cross-cutting: diagnostics / build / boot / security / tests
```

Dieser Baum bildet Verantwortlichkeiten ab, nicht die Ordnerstruktur. Source-Owner sind im Modulkatalog zu erfassen. Nicht nachgewiesene Komponenten bleiben Ziel-/Prüfpunkte.