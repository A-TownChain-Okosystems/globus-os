# ATCLang – Source Ownership and Repository Drift

> Audit type: READ-ONLY BASELINE  
> Compiler main: `516482abbfa93196ed44ed4c718d63ca43654d5f`  
> Standards main: `5ef28537b8d076dd9548b86ca53819d869a34d1a`  
> VM main: `21132a49355eb5fd6ea4b8a7b4e4deb5d9be60f0`

## 1. Canonical repositories

- Compiler: `A-TownChain-Okosystems/atclang`, default branch `main`.
- Standards: `A-TownChain-Okosystems/atc-standards`, default branch `main`.
- VM: `A-TownChain-Okosystems/atc-vm`, default branch `main`.
- Architecture evidence copy: `globus-os/Dokument/ATCLang/`; this is not the implementation SSOT.

## 2. Compiler source inventory

The audited standalone tree contains 141 files. Core Rust paths include:
- `crates/atc-core/src/lexer.rs`
- `crates/atc-core/src/parser.rs`
- `crates/atc-core/src/ast.rs`
- `crates/atc-core/src/ir.rs`
- `crates/atc-core/src/lower.rs`
- `crates/atc-core/src/bytecode.rs`
- `crates/atc-core/src/artifact.rs`
- `crates/atc-core/src/vm.rs`
- `crates/atc-core/src/main.rs`

The tree has no separate optimizer crate. Do not create a second implementation simply to match the conceptual architecture tree. Determine whether optimization is absent, integrated into an existing pass, or planned by inspecting symbols and tests.

## 3. Mirror drift

The prior tree comparison recorded:
- 141 files in standalone compiler;
- 151 files in the monorepo mirror;
- 14 shared paths with different blob SHAs;
- 10 mirror-only files.

This is a material governance risk. No mirror-only implementation should be copied into the canonical repository until ownership, provenance, tests and synchronization direction are approved.

## 4. Evidence requirements

For every module and public symbol, maintain:
- canonical repository, branch and full commit SHA;
- source path, symbol and blob SHA;
- owning specification ID/version/clause;
- direct callers/consumers and dependency edges;
- tests and test result on the same revision;
- workflow run, job and relevant log/step;
- generated artifact SHA-256;
- status and residuals.

## 5. Current limitations

This document records the prior audited baseline and repository heads. It is not a fresh symbol-level audit. Re-run the inventory before implementation changes or release decisions. A file's presence is not proof of feature completeness, and a documentation path is not a source owner.
