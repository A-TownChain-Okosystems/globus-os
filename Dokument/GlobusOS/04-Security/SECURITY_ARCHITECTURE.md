# Security-Architektur

Sicherheitsmodell über alle Layer: TCB minimieren, Service-Isolation, Least Privilege, Capability-Enforcement, sichere Updates, Secret Custody und auditierbare Lifecycle-Operationen.

`system/security` ist vorhandener OS-Package-Anker. Es darf keine zweite Capability- oder Kernel-Authority einführen. Security Policy, identity, keys, package trust und kernel enforcement sind unterschiedliche Rollen.