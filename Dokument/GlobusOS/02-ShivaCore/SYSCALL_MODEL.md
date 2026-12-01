# Syscall-Modell

Syscalls sind die kontrollierte User-to-Kernel-Übergabe. Der konkrete Vertrag muss aus der ABI-SSOT und Kernelimplementierung extrahiert werden.

Pflichtinventar: ID, ABI-Version, Argumentlayout, Pointervalidierung, Authority Check, Return-/Error-Semantik, Blocking/Cancellation, Concurrency, Audit Event und Tests. Keine zweite normative Syscall-Tabelle pflegen.