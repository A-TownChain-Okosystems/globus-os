# Initialisierungssequenz

Zielsequenz (kein aktueller Bootnachweis):
1. Firmware/Bootloader lädt und verifiziert Bootartefakte.
2. ShivaCore initialisiert CPU, Memory und Kernelmechanismen.
3. Definierter Init-Prozess übernimmt Service-Supervision.
4. Bootkritische Services starten in Dependency Order.
5. Device discovery und Storage/Network Services melden readiness.
6. Identity/Login erzeugt eine User Session.
7. Shell/Desktop und freigegebene Anwendungen starten.

Jeder Schritt benötigt Bootmarker, Timeout-/Failure-Verhalten, Logs und SHA-gebundene Evidence.