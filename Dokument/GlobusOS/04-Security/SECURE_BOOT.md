# Secure Boot

Vertrauenskette: Firmware trust anchor → Bootloader signature → kernel image signature → init/system image integrity → key rotation/revocation/recovery.

Dokumentiere key custody, signature algorithms, manifest format, rollback protection, revocation, recovery media, measured boot/TPM integration und tamper tests. Eine BIOS-/UEFI-Bootsimulation ohne Signaturprüfung ist kein Secure-Boot-Nachweis.