# Kernelarchitektur

ShivaCore ist Microkernel und zentrale Vertrauensbasis. Implementierungs-SSOT: `modules/atc-shivacore/kernel/`. Library- und Boot-Binary-Roots sowie cfg-spezifische Module sind getrennt zu auditieren. Das bestehende M0-Audit klassifiziert den Stand als PARTIAL; M1/M2 bleiben bis zur vollständigen Ownership- und Evidence-Prüfung blockiert.

Kernelminimalität bedeutet Mechanismen und notwendiges Enforcement im TCB. Dateisystem-Policy, Netzwerkprotokolle, Desktop, Package Management und allgemeine Systemdienste gehören nicht in den Kernel.