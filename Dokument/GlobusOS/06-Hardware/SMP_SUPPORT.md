# SMP Support

SMP-Abnahme benötigt AP startup, per-CPU state, interrupt routing, scheduler integration, TLB shootdown, lock correctness, memory ordering, CPU hotplug policy und stress tests.

BSP boot success ist kein SMP-Nachweis. Intel/AMD QEMU-Matrix und physische Referenzhardware benötigen exakte CPU-Konfiguration, Firmware, Build-SHA, Logs und Testresultate.