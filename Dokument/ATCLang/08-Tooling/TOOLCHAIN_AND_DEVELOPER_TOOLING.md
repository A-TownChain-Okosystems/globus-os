# ATCLang – Toolchain and Developer Tooling

> Status: TARGET ARCHITECTURE / TOOL COMPLETENESS NOT VERIFIED

## 1. Shared implementation authority

CLI, formatter, linter, language server, debugger and documentation generator must consume the same canonical language specification, parser/semantic services and compiler library. Tool-specific parsers or duplicate language rules are prohibited.

## 2. Tool responsibilities

| Tool | Responsibility | Required contract |
|---|---|---|
| `atc-lang` | Compile, inspect and validate source | Stable commands, exit codes, diagnostics and target/profile selection |
| `atc-fmt` | Canonical formatting | Idempotence and versioned formatting rules |
| `atc-lint` | Static diagnostics | Rule IDs, severity, suppression policy and deterministic results |
| `atc-lsp` | IDE integration | Versioned protocol, incremental updates and source-span consistency |
| `atc-debug` | Debug metadata and VM debugging integration | Must not implement a second execution engine |
| `atc-doc` | API/spec documentation | Extract from canonical declarations/specs, avoid divergent hand-maintained API copies |
| `atc-pkg` | Dependency/package workflows | Reproducible resolution, integrity and provenance |

These are logical product capabilities. They do not require one binary per tool or one crate per capability.

## 3. Compiler service API

Tooling should call a stable compiler service boundary for parsing, semantic analysis, diagnostics and artifact generation. The service API must define versioning, cancellation, concurrency, memory limits and error behavior.

## 4. Package management

Package resolution must be deterministic and integrity checked. Lockfiles pin exact versions and content hashes. Contract builds must not fetch mutable dependencies during compilation. Registry trust, signing, namespace ownership and yanked/revoked packages require explicit governance.

## 5. Current implementation discipline

The audited standalone repository has a Rust CLI entry point and CI/tooling scripts. This does not establish that formatter, linter, LSP, debugger or package manager are complete. Each capability requires a path/symbol inventory and acceptance evidence before it is marked implemented.
