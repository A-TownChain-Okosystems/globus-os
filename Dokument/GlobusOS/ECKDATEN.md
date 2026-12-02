# GlobusOS – Eckdaten

- Rolle: vollständiges OS auf ShivaCore.
- Service-Space und Userland sind getrennte Trust Domains.
- Boot-to-Login ist ein E2E-Ziel, kein einzelner Kernel-Smoke-Test.
- Secure Boot, IOMMU, NVMe-Persistenz, Ethernet/TCP/IP, Desktop und Hardware-Key-Custody sind gesonderte Nachweisbereiche.

## Plattformmatrix
CPU (Intel/AMD), Firmware (BIOS/UEFI), QEMU-Profile, SMP, PCIe, NVMe, USB, Ethernet, TPM/Secure Boot, Grafik und Login jeweils mit Geräte-/Firmwareversion, Build-SHA, Logs und reproduzierbarem Teststatus führen. Ein QEMU-Erfolg beweist keine universelle PC-Kompatibilität.