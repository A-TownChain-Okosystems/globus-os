# Ownership-Modell

| Verantwortung | Bestehender kanonischer Bereich | Offene Abgrenzung |
|---|---|---|
| ShivaCore Kernel | `modules/atc-shivacore/kernel/` | File-/Symbol-Owner |
| Kernel ABI | `system/shivacore-api/` | vollständige Consumer-Matrix |
| IPC | `system/ipc/` + Kernelmechanismen | Mechanismus vs. OS-Protokoll |
| Memory | `system/memory/` + Kernelmechanismen | Frame-/AddressSpace-Authority |
| Process | `system/process/` + Kernelthreads | Prozess-/Thread-Lifecycle |
| Security | `system/security/` + Kernel-Capabilities | Policy vs. Enforcement |
| Runtime | `system/runtime/` | Init-/Service-/User-Runtime |
| Devices | `system/devices/`, `modules/atc-drivers/` | Driver-Service-Ownership |
| VFS/Network | `system/vfs/`, `system/net/` | Service- und Backend-Grenzen |

Dies ist ein Startinventar aus dem Workspace, kein abschließendes Symbolregister. Jedes Package benötigt Owner, Public API, Consumer, Features, Targets, Tests und SHA.