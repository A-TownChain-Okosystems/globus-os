# Dependency Graph

Graph-Knoten: Cargo packages, kernel modules, runtime services, IPC protocols, hardware backends, build tools und external crates. Kanten typisieren: compile, link, runtime, IPC, capability, boot-order und hardware dependency.

Root-Cargo.toml bildet Compile-/Feature-Abhängigkeiten ab. Runtime-Service- und IPC-Abhängigkeiten müssen separat inventarisiert werden. Zyklen, Feature-/Target-Konditionen und reverse dependencies ausweisen.