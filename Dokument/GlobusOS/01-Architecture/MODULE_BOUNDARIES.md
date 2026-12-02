# Modulgrenzen

- ShivaCore besitzt Kernelmechanismen und TCB-Enforcement.
- `system/shivacore-api` ist der kanonische ABI-Einstieg.
- Memory, Process, IPC und Security haben je eine fachliche SSOT; Kernel- und User-Space-Anteile sind als getrennte Verträge zu dokumentieren.
- `system/devices` und `modules/atc-drivers` sind vor Neuaufteilung symbolweise abzugleichen.
- `system/vfs`, `system/net`, `system/graphics`, `system/audio` und `system/services` sind bestehende Package-Anker.
- Editionen und Shell sind keine zweite Kernelbasis.

Jede Grenze benötigt Inputs/Outputs, Rechte, Fehler, Lifecycle, Synchronisation, Dependency Direction und Tests.