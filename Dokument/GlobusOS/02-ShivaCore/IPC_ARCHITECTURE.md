# IPC-Architektur

Kernelnahe IPC-Mechanismen und höhere GlobusOS-Protokolle sind getrennte Ebenen. Zu spezifizieren: endpoint ownership, send/receive, call/reply, notifications, message format, capability transfer/derivation/revocation, queue limits, backpressure, cancellation, timeout, sender identity und failure semantics.

`system/ipc` und Kernelcode symbolweise abgrenzen. Fehlende IPC-Funktionen nicht durch leere Stubs als implementiert deklarieren.