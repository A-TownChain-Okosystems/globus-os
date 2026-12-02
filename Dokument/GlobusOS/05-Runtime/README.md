# 05 – Runtime

Runtime dokumentiert Init, Service-Supervision, Process-Lifecycle, Login, Session, Shutdown und Recovery. `system/runtime` ist der vorhandene Package-Anker; tatsächliche Funktions-Owner müssen aus Source und Tests zugeordnet werden.

## Dokumente
- [Runtimearchitektur](RUNTIME_ARCHITECTURE.md)
- [Service Lifecycle](SERVICE_LIFECYCLE.md)
- [Process Lifecycle](PROCESS_LIFECYCLE.md)
- [Initialisierungssequenz](INITIALIZATION_SEQUENCE.md)

Boot-to-Login ist ein End-to-End-Ziel und kein Synonym für einen erfolgreichen Kernel-Smoke-Test.