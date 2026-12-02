# Process Lifecycle

Sollablauf: create → image validation/load → address-space setup → capability/handle setup → initial thread → start → run → exit/fault → reap. Owner und Mechanismen sind zwischen `system/process` und ShivaCore zu trennen.

Dokumentiere ELF contract, argv/env, inherited handles, privilege transition, exit status, resource cleanup, orphan handling und negative tests.