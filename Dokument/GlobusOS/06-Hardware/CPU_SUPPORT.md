# CPU Support

Aktueller Zielschwerpunkt: x86_64. CPU-Unterstützung ist pro Vendor/Family/Model/Feature zu dokumentieren; generisches x86_64 ist kein Kompatibilitätsnachweis.

Erfassen: CPUID requirements, paging mode, NX/W^X, APIC, XSAVE/SIMD, microcode assumptions, TSC/timers, virtualization profile, compiler target features und exact test SHA. Intel- und AMD-Profile getrennt validieren.