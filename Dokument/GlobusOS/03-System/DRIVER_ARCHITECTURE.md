# Driver-Architektur

Treiber und komplexe Geräteprotokolle gehören grundsätzlich in isolierten Service-Space. ShivaCore kann PCI/PCIe discovery, IRQ routing und DMA primitives bereitstellen, soweit die Kernelarchitektur dies definiert.

Zu erfassen: bus enumeration, device identity, driver binding, DMA/IOMMU authority, interrupts, reset/recovery, hotplug, power states, service restart, firmware loading, user-space API und hardware evidence. Geräteerkennung allein beweist keinen funktionierenden Treiber.