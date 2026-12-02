# Runtime-Architektur

Runtime beschreibt den Betrieb nach dem Kernelstart: init, service supervision, dependency ordering, readiness, user session, application launch, shutdown und recovery.

`system/runtime` ist bestehender Package-Anker. Die Zuordnung von init, process launch, service manager und user runtime muss aus Source und Tests belegt werden; dieses Dokument definiert keine neue Runtime-SSOT.