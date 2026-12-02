# 08 – Dependencies

Abhängigkeiten sind als typisierte Kanten zu erfassen: Compile, Link, Runtime, IPC, Capability, Boot Order und Hardware.

## Dokumente
- [Dependency Graph](DEPENDENCY_GRAPH.md)
- [Build Dependencies](BUILD_DEPENDENCIES.md)
- [External Dependencies](EXTERNAL_DEPENDENCIES.md)

Cargo-Metadaten bilden nur Compile-/Feature-Abhängigkeiten ab. Runtime-Service- und IPC-Abhängigkeiten müssen separat inventarisiert werden.