# NVMe Support

NVMe-Nachweis umfasst controller discovery, admin queue, I/O queues, DMA mapping, interrupts/polling, namespace enumeration, block I/O, flush/FUA semantics, reset/recovery und persistent filesystem integration.

QEMU NVMe und physische Geräte getrennt erfassen. Persistenz erst nach write/read/reboot/crash-recovery Tests als belegt einstufen.