# Boot Validation

Boot validation unterscheidet kernel build, ELF/image validation, BIOS boot, UEFI boot, init startup, service readiness und Boot-to-Login. Jeder Schritt besitzt eigene Marker und Failure Conditions.

Evidence: exact commit SHA, toolchain, target, firmware, QEMU version/arguments or physical device profile, image SHA-256, serial logs, exit status and workflow run. Docs-only CI not triggering boot workflow is NOT_TRIGGERED_BY_SCOPE, not a pass.