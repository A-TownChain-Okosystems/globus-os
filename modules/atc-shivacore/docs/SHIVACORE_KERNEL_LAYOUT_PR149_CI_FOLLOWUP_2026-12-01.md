# ShivaCore PR #149 – CI Follow-up (2026-12-01)

## Exact revision

- Repository: `A-TownChain-Okosystems/globus-os`
- PR: #149
- Branch: `refactor/shivacore-kernel-architecture`
- Inspected PR HEAD: `d4bad666f44e417cabd095e75844e9930fa2438d`
- Base/main: `b4d506cbff0c0d370fe0ef5507114b66159f175f`
- PR state: OPEN, DRAFT, mergeable=true (not merge authorization).

## Finalized checks at inspection time

| Workflow | Run ID | Conclusion |
|---|---:|---|
| Repository Governance | `46732509194` | SUCCESS |
| ATC Test Suite | `46732508744` | SUCCESS |
| CodeQL | `46732508680` | SUCCESS |
| SDK Build and Test | `46732508547` | SUCCESS |
| Dependency Review | `46732508283` | SUCCESS |
| Code Quality: PR #149 | `46732498265` | SUCCESS |
| Cargo Security Audit (RustSec) | `46732508441` | FAILURE |
| Rust CI | `46732508443` | IN_PROGRESS |
| GlobusOS System CI | `46732508904` | IN_PROGRESS |

Rust CI had completed format and workspace build successfully. Workspace tests were still running; Clippy and the dedicated ShivaCore library test/clippy steps had not started. GlobusOS System CI had completed format and check; tests were still running and Clippy had not started. These are intermediate states, not passing results.

## Cargo Audit – confirmed current failure

- Run: `46732508441`
- Job: `cargo-audit`
- Job ID: `142947437942`
- Root lockfile: `./Cargo.lock`, 522 dependencies
- Failing advisory: `RUSTSEC-2026-0620`
- Crate: `curve25519-dalek 4.1.3`
- Advisory date: 2026-11-29
- Patched version stated by advisory: `>=5.1.0`
- Four allowed unmaintained warnings in the root lockfile: `ttf-parser 0.25.1`, `zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`.
- Boot-builder lockfile: one allowed warning, `bincode 1.3.3`; greeter and init-program lockfiles had no reported finding in this log.

The workflow scans every discovered Cargo.lock. It first creates a lockfile where one is missing, then audits each lockfile. The failure is therefore a repository-wide lockfile security gate, not evidence that the kernel-layout documentation introduced a vulnerable dependency. No advisory suppression or lockfile change was made in this architecture PR. Remediation must be dependency-owner reviewed and validated across all lockfiles.

## Why this PR has no kernel boot workflow result

The current `.github/workflows/shivacore-kernel.yml` trigger is path-filtered for:
- `modules/atc-shivacore/kernel/**`
- `modules/atc-shivacore/boot/**`
- root `Cargo.toml`
- the workflow file itself

The PR changes only files under `modules/atc-shivacore/docs/`. Consequently, this documentation-only PR does not satisfy the kernel boot workflow's pull-request path filter. No boot run should be expected from this PR as currently scoped. This is not a boot pass and not a boot failure; it is **NOT_TRIGGERED_BY_SCOPE**.

When source migration starts, the PR must include changes under the kernel or boot paths and obtain a fresh boot workflow run. Acceptance requires every configured CPU matrix job, BIOS and UEFI smoke checks, SHA-bound manifest and artifact hashes. The workflow explicitly leaves Secure Boot and bare-metal hardware as residuals.

## Decision / gate

**M0 remains PARTIAL. Source moves remain BLOCKED.**

No Rust source changes are present in this PR. Do not mark the kernel boot-verified based on workflow YAML or on general workspace CI. Proceed only after:
1. symbol-level dependency closure for both `lib.rs` and `main.rs`;
2. exact module ownership and target classification;
3. baseline build/test/boot evidence when a source-path change triggers the boot workflow;
4. security remediation handled in its proper dependency workstream.

PR #148 remains out of scope and unchanged.
