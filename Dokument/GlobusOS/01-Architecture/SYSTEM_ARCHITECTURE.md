# Systemarchitektur

GlobusOS ist das vollständige Betriebssystem oberhalb des ShivaCore-Microkernels. ShivaCore stellt minimale Kernelmechanismen und Enforcement bereit; GlobusOS stellt Systemdienste, Service-Supervision, Geräteintegration, Userland und Anwendungsumgebung bereit.

## Layer
1. Hardware/Firmware
2. ShivaCore Microkernel / minimale TCB
3. Kernel-ABI, Syscalls, IPC und Capabilities
4. GlobusOS Core und Service-Space
5. User-Space Runtime, Libraries und Systemwerkzeuge
6. Shell, Login, Desktop und Anwendungen

Layer beschreiben Verantwortlichkeiten, nicht zwingend Verzeichnisnamen oder bereits bewiesene Privileggrenzen. Diese sind aus ELF-, Prozess-, IPC- und Capability-Evidence abzuleiten.

A-TownChain ist kein Kernelmodul. ATC-VM, ATCLang, Aurora-AI und Genesis Engine bleiben separate Domänen. KAI-OS integriert sie ohne zweiten Kernel.