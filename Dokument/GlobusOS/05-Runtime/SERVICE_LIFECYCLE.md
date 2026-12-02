# Service Lifecycle

Jeder Service benötigt Manifest, identity, required capabilities, dependencies, startup order, readiness/liveness, restart policy, resource limits, health reporting, upgrade, rollback und shutdown contract.

Fehlerfälle: dependency unavailable, startup timeout, crash loop, malformed IPC, permission denial, partial initialization und persistent-state corruption. Recovery darf Privilegien nicht automatisch erweitern.