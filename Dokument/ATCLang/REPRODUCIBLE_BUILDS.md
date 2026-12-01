# ATCLang – Reproduzierbare Builds und Artefakt-Provenienz

> Status: REQUIREMENTS BASELINED / RELEASE EVIDENCE OPEN

## 1. Ziel
Gleicher Source-Commit, gleiche Toolchain, Dependencies, Features und Build-Parameter müssen unabhängig reproduzierbare kanonische Artefakte erzeugen.

## 2. Pflichtmanifest
Repository und vollständiger Source-SHA; Rust-Toolchain und Target; Cargo.lock und Dependency-Hashes; Build-Features und Compilerflags; Sprach-/Semantikversion; ATCB-Formatversion; ABI-, Artefakt- und VM-Version; Golden-Vector-Suite; Artefakt-Hashes; Workflow-/Run-/Job-IDs und Logs.

## 3. Deterministische Artefakte
Build-Zeit, lokale Pfade, Benutzername, Hostname, Hash-Map-Reihenfolge und andere Hostdaten dürfen nicht in kanonische Compilerartefakte einfließen. Debug-Metadaten sind vom kanonischen Bytecode zu trennen.

## 4. Release-Gate
Zwei unabhängige Clean Builds müssen denselben kanonischen Bytecode- und Artefakt-Hash erzeugen. Signaturen, Provenance und SBOM sind an Source- und Artifact-SHA zu binden.

## 5. Status
Das aktuelle Release-Gate führt reproduzierbare Builds als OPEN. Einzelruns für Security und Code Quality sind keine Reproducible-Build-Evidence.
