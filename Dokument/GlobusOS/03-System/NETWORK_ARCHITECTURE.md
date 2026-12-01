# Netzwerkarchitektur

`system/net` ist vorhandener Netzwerk-Package-Anker. NIC-Treiber, Link Layer, IP/TCP/UDP, Socket API und Firewall-/Security-Policy sind separat zuzuordnen.

Pflichtfelder: device/driver boundary, packet ownership, DMA, protocol state machines, sockets, routing, DNS, firewall policy, capability model, resource limits, DoS controls, telemetry und interoperability tests. Ethernet/TCP/IP erst nach reproduzierbaren E2E-Nachweisen als vollständig deklarieren.