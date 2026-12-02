# ATCLang – Spec Authority and Change Control

> Status: ARCHITECTURE BASELINE / REVIEW REQUIRED  
> Normative authority: `atc-standards` governance and the canonical `atclang` language/bytecode specification repository.

## 1. Purpose

This document defines how ATCLang language, compiler, IR, artifact, ABI, runtime and conformance contracts are governed. It is an architecture process document, not a replacement for a normative specification.

## 2. Authority boundaries

| Subject | Authority | Rule |
|---|---|---|
| Standards governance, ownership and repository policy | `atc-standards` | Normative governance SSOT |
| Language grammar and semantics | Canonical specs in `A-TownChain-Okosystems/atclang` | Compiler behavior must conform; it cannot invent language rules |
| ATCB bytecode | ATC-BC-001 / canonical bytecode spec | Frozen format contract; changes require formal versioning |
| IR, ABI, stdlib, gas and VM execution | Their respective versioned specifications | Draft status remains draft until approved |
| Compiler implementation | `A-TownChain-Okosystems/atclang` | One canonical implementation authority |
| Contract execution | `A-TownChain-Okosystems/atc-vm` | No second production VM in ATCLang |

A mirror is not an independent authority. Until synchronization direction and release authority are formally approved, mirror-only changes must not be promoted automatically.

## 3. Change-control record

Every language or compiler-contract change must record:
1. Stable requirement/specification identifier and version.
2. Motivation, compatibility impact and alternatives.
3. Affected grammar, semantic rules, IR invariants, bytecode instructions or host APIs.
4. Positive and negative conformance vectors.
5. Compiler and canonical-VM test evidence on exact source revisions.
6. Migration/deprecation plan and rollback implications.
7. Approval authority and effective version.

## 4. Status vocabulary

Use `PROPOSED`, `DRAFT`, `REVIEWED`, `APPROVED`, `FROZEN`, `SUPERSEDED`, and `REJECTED`. A document or implementation must not be called normative merely because it exists in the repository.

## 5. Required conflict handling

If source code, a mirror, compiler behavior and an approved standard disagree, stop promotion of the affected feature. Record the conflicting revisions and obtain a normative decision. Do not silently resolve conflicts by changing compiler behavior.

## 6. Current open controls

- Confirm canonical synchronization direction between the standalone `atclang` repository and the `a-townchain/ai/atclang` mirror.
- Keep ATC-IR, ABI, standard-library, gas and VM execution contracts visibly draft until formally approved.
- Resolve ATCA artifact versus ATCE/0x02 envelope ownership and version layering.
- Preserve the frozen ATCB v1 contract unless a separately approved format revision supersedes it.

## 7. Acceptance

This governance document is accepted only as a process baseline. It does not approve any open language, ABI, IR, runtime or execution draft.
