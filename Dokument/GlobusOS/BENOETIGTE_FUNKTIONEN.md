# GlobusOS – Benötigte Funktionen

- Init-/Service-Manager mit Dependency-Order und Restart-Policy.
- Device Discovery, Treiber-Services und Geräte-Lifecycle.
- VFS, Filesysteme, persistenter Storage und Recovery.
- Netzwerkstack, Socket-Services und Firewall-/Policy-Grenzen.
- Identity, Authentication, Sessions und Login.
- Grafik, Compositor, GPU, Audio und Input.
- Package Manager, signierte Updates, Rollback und Recovery.
- SDK, Diagnostik, Telemetrie und Anwendungsplattform.

## Abnahme
Jede Funktion erhält Service-Owner, kanonischen Pfad, API/IPC-Vertrag, Capability-Set, Fehler-/Recovery-Vertrag, Hardwaretargets, Tests und Artefakt-SHA. Interface-Stub oder Treiberregistrierung beweist keine funktionsfähige Hardwareunterstützung. Status: SPEC_ONLY bis VERIFIED getrennt führen.