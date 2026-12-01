# Genesis Engine – Grenzen

- Genesis ist weder GlobusOS noch Kernel und besitzt keine OS- oder Treiber-SSOT.
- Keine Blockchain-/VM-Ausführungslogik duplizieren.
- Aurora wird über versionierte und autorisierte APIs integriert; Projektzustand bleibt Genesis-Ownership.
- Plugins, Assets und Skripte sind untrusted inputs.
- Plattform- und Hardwarefunktionen laufen über GlobusOS-/SDK-Verträge.

## Import- und Plugin-Grenze
Importierte Assets, Szenen, Shader, Scripts und Plugins sind untrusted. Plugins erhalten minimale explizite Rechte; AI-generierte Änderungen sind workspace-scoped und approval-gated.