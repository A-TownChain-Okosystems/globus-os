# Process-Architektur

`system/process` ist OS-Package-Anker. Kernelthreads, Address Spaces und Privilegübergänge bleiben ShivaCore-Mechanismen; Process Policy und User-Space-Lifecycle gehören in OS-Schicht.

Zu dokumentieren: process/thread model, creation, ELF loading, handle inheritance, capabilities, startup environment, exit/reap, events, resource limits, crash isolation, parent-child lifecycle und tests.