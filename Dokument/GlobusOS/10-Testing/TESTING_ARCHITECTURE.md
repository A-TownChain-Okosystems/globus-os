# Testing Architecture

Testebenen: unit, package integration, kernel, boot, service IPC, security negative tests, virtualization, hardware, crash/recovery und end-to-end. Tests sind dem verantwortlichen Modul und Vertrag zuzuordnen.

Jeder Nachweis enthält source HEAD, workflow/run/job, command, target/profile, result, logs/artifact SHA-256 und timestamp. CI green alone does not establish E2E_VERIFIED or VERIFIED.