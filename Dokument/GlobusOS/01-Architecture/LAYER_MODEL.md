# Layer-Modell

| Layer | Verantwortung | Grenze |
|---|---|---|
| L7 Applications | Apps, Desktop, Shell | keine Kernelmechanismen |
| L6 User Runtime | Libraries, Login, Process Environment | kein zweiter Kernel |
| L5 System Services | FS, Netzwerk, Device-/Session-/Update-Dienste | OS-Policy außerhalb Kernel |
| L4 HAL & Drivers | Hardwarezugriff, Treiber, Busdienste | Treiber grundsätzlich Service-Space |
| L3 Kernel Interfaces | ABI, Syscalls, IPC, Capabilities | kanonische SSOTs |
| L2 ShivaCore | Threads, Address Spaces, Scheduling, IPC-/IRQ-/Memory-Mechanismen | minimale TCB |
| L1 Hardware | CPU, RAM, MMU, APIC, PCIe, Storage, Peripherie | keine OS-Policy |

Die Zuordnung konkreter Funktionen erfolgt nach Source-/Symbol-Audit. L4/L5 sind nicht automatisch Kernelcode.