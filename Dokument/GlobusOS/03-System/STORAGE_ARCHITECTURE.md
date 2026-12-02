# Storage-Architektur

Storage trennt Gerätetreiber, Block-I/O, Cache/Queueing, VFS-Anbindung, Dateisysteme, Mount Policy und Recovery.

Zu spezifizieren: block device API, queue depth, ordering/flush, persistence guarantees, filesystem ownership, mount lifecycle, permissions, encryption/key custody, crash consistency und recovery. NVMe persistent backend bleibt bis zum Nachweis offen.