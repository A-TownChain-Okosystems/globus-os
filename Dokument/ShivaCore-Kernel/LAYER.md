# ShivaCore Kernel – Layer

Hardware-/Firmware-nahe privilegierte Mechanismusschicht unterhalb von GlobusOS; minimaler TCB, Mechanismen statt OS-Policy.

## Schichten
1. Hardware/Firmware und Boot-Übergabe
2. Architektur-Entry und HAL
3. Generische Kernelmechanismen (Memory, Thread, IPC, Syscall, Interrupt)
4. Kernel-ABI/Capability-Grenze
5. GlobusOS Init, Service-Space und Userland als externe Consumer

## Nachweis
Pro Schicht Owner, kanonischen Pfad, Vertrag, erlaubte Abhängigkeiten und Tests erfassen. Architekturrolle ist kein Implementierungsnachweis.