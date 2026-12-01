# ATCLang – Runtime

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ATCLang`  
> Keine Sprach-/Compilerfreigabe.

## Compiler-Lifecycle
1. Quelltext/Module einlesen und Paketabhängigkeiten auflösen
2. Lexing/Parsing und semantische Analyse durchführen
3. Typ-/Effektprüfung und Diagnostics ausgeben
4. IR validieren und deterministische Optimierung ausführen
5. ATC-VM-Bytecode erzeugen und Metadaten/Debug-Informationen anhängen
6. Output gegen VM-Verifier-/Golden-Vector-Suite prüfen

## Runtime-Abgrenzung
ATCLang beschreibt Quell- und Compile-Time-Semantik. Ausführung erfolgt durch die kanonische ATC-VM oder explizit spezifizierte Host-Interfaces; der Compiler ist nicht die Contract-Runtime.

## Build-/Execution Evidence
Compiler-Version, spec-version, target VM format, flags, dependency lock, source SHA, output bytecode hash, verifier result und golden-vector set version müssen zusammen aufgezeichnet werden.

Status: COMPILER_RUNTIME_CONTRACT_BASELINE / CONFORMANCE_EVIDENCE_OPEN.

---
Governance: Änderungen mit Owner, Spec-Version, Standardsreferenz und Evidence dokumentieren.