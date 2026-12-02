# Systemkomponenten

| Domäne | Package-Anker | Zu klären |
|---|---|---|
| Core services | system/core, system/services | init authority, lifecycle |
| Memory | system/memory + Kernel | frame-/mapping authority |
| Process | system/process + Kernel | process/thread/address space |
| IPC | system/ipc + Kernel | endpoint/call/reply contracts |
| Security | system/security + Kernel | policy/enforcement/revocation |
| Devices | system/devices, modules/atc-drivers | bus/device/driver ownership |
| Storage/FS | system/vfs | persistent backend/recovery |
| Networking | system/net | NIC/TCP/IP/socket/policy |
| Graphics/Audio | system/graphics/audio/media | backends and APIs |
| Runtime | system/runtime | init/service/user lifecycle |
| Diagnostics | system/diagnostics | logs/crash/audit |

Einträge sind Mapping-Aufträge, keine Implementierungsbestätigung.