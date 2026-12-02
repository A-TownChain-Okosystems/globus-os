# ATC-VM – Eckdaten

- Container-, Opcode-, Stack-, Memory- und Gas-Verträge stammen aus normativer VM-Spec.
- Bekanntes Container-Schema ATCB mit u16-BE-Version und u32-BE-Instruktionsanzahl ist gegen aktuelle SSOT zu prüfen.
- Historisch genannte Limits: max. 65.536 Ops, Stack 4.096, Storage 65.536; normative Gültigkeit vor Nutzung bestätigen.
- Golden Vectors und Cross-Node-Determinismus sind Release-Gates.

## Parametervertrag
Opcode-IDs, Encoding, Stack Effects, Memory Bounds, Storage Layout, Gas-Kosten, Trap-Codes und Host-API-Signaturen müssen mit Spec-Version, Golden-Vector-Version und VM-Build-SHA verknüpft sein. Historische Zahlen nicht ungeprüft normativ behandeln.