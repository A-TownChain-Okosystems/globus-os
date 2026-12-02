# ATCLang – Standardbibliothek

> Status: SPEC-DRAFT / TRUST CLASSIFICATION OPEN  
> Referenz: specs/stdlib/SPEC.md / ATC-STDLIB-001 v0.1.0-DRAFT

## 1. Ziel
Die Standardbibliothek stellt portable, versionierte Sprachfunktionen bereit. Sie darf keine versteckte Blockchain-, OS- oder Host-Autorität besitzen.

## 2. Zielmodule
Core/primitives; collections; strings; numerics; serialization/encoding; hashing/cryptography; contract API; kontrollierte Storage-/Event-/Account-Schnittstellen. Ältere ATC-94-Dokumentation listet historische Module und Funktionen. Deren Gaswerte, Python-Implementierungen und Statusbehauptungen sind nicht automatisch auf die aktuelle Rust-Toolchain übertragbar.

## 3. Trust-Klassifikation
Jede exportierte Funktion ist als PURE, DETERMINISTIC, STATEFUL, HOST_BOUND, PRIVILEGED oder KERNEL_BOUND zu klassifizieren. Nicht klassifizierte Funktionen dürfen nicht als Contract-API exportiert werden.

## 4. Determinismus und Kompatibilität
Serialisierung, Hashing, Numerik und Collection-Iteration benötigen kanonische Regeln. Eine Bibliotheksversion ist an Sprachversion, ABI-Version, ATCB-Version und VM-Host-API zu binden.

## 5. Abnahme
Erforderlich sind Funktionsregistry, positive/negative Vektoren, deterministische Roundtrips, unauthorized-call-Rejection, Fehlerklassen und SHA-gebundene CI-Evidence. ATC-STDLIB-001 bleibt Draft.
