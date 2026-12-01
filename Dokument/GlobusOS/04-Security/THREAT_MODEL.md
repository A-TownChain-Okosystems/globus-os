# Threat Model

Assets: Kernel integrity, process isolation, user data, filesystem integrity, network identity, update signing keys, session credentials und recovery state.

Threat actors: unprivileged applications, compromised services/drivers, malicious peripherals, malformed filesystem/network inputs, compromised update sources und je nach Plattform physische Angreifer.

Attack surfaces: syscalls, IPC, device discovery, DMA, filesystem parsers, network stack, package/update pipeline, boot chain, debug interfaces und service recovery.

Für jede Bedrohung dokumentieren: preconditions, attacker capability, impact, mitigation owner, residual risk, tests, logs und evidence. Security claims ohne Enforcement- und Negativtestnachweis bleiben OPEN.