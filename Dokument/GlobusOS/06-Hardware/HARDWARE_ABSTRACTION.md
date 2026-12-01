# Hardware Abstraction

HAL-Verantwortung und konkrete Treiber-Ownership trennen. Kernel-HAL stellt nur notwendige CPU-/Interrupt-/Memory-/DMA-Primitiven bereit; gerätespezifische Funktionalität liegt grundsätzlich in Service-Space.

Pro Backend erfassen: interface, privilege, target, device IDs, DMA model, interrupt model, reset, power, error handling, tests und evidence.