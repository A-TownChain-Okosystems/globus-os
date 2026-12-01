# GlobusOS – Grenzen

- Keine zweite Kernel- oder ABI-Implementierung.
- Keine Duplikation von ATC-VM, Blockchain-Konsens, Aurora-Runtime oder Genesis-Engine.
- Treiber und komplexe Geräteprotokolle gehören in Service-Space.
- Kernel-Änderungen nur über ShivaCore-SSOT und freigegebene Schnittstellen.
- Hardware-Kompatibilität nur für konkret getestete Profile und Geräte behaupten.

## Change Control
Neue Kernelabhängigkeit, privilegierter Service oder API-Bruch erfordert Architekturentscheidung, Security-/Dependency-Review, Migration, Kompatibilitätstests und SHA-gebundene Evidence.