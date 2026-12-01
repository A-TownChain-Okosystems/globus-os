# PCIe Support

PCIe scope: configuration-space discovery, BAR sizing/mapping, bus topology, MSI/MSI-X, interrupt routing, bridge handling, hotplug und device-to-driver binding.

Kernel primitives und Service-Space device ownership trennen. DMA mapping und IOMMU enforcement separat belegen. Geräteerkennung allein beweist keinen funktionierenden Treiber.