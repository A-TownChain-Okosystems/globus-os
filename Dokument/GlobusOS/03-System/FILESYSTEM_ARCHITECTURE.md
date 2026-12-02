# Filesystem-Architektur

`system/vfs` ist bestehender Package-Anker. VFS contracts, filesystem implementations und storage drivers sind getrennte Verantwortlichkeiten.

Dokumentiere path/name semantics, mount namespace, inode/file handles, permissions, symlink policy, caching, locking, async I/O, durability, quotas, errors, recovery und tests. Kein Filesystem-Code in ShivaCore verlagern.