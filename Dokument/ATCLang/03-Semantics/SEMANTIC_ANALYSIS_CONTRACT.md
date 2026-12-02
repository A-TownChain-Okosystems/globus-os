# ATCLang – Semantic Analysis Contract

> Status: TARGET CONTRACT / IMPLEMENTATION COVERAGE MUST BE PROVEN

## 1. Responsibility

Semantic analysis establishes whether a parsed program is meaningful under the selected language version and profile. It consumes the AST and produces a validated, typed representation or deterministic diagnostics.

## 2. Logical passes

1. Module and import resolution.
2. Declaration collection and symbol-table construction.
3. Name and visibility resolution.
4. Type inference/checking under explicit rules.
5. Generic and trait resolution, if enabled by the normative language version.
6. Ownership, borrowing and lifetime checks, if part of the frozen semantics.
7. Control-flow and definite-initialization validation.
8. Effect and capability analysis.
9. Contract-profile restrictions and final semantic validation.

These are logical responsibilities. They do not mandate one Rust module per pass.

## 3. Type-system contract

Every accepted expression and declaration must have a well-defined type under the selected specification version. Numeric conversions, overflow behavior, signedness, address types, serialization types and generic instantiation must be explicit. Implicit conversions must be limited to those expressly specified.

## 4. Ownership and memory rules

The language specification must define value ownership, borrowing/aliasing, mutability, lifetime boundaries, aggregate layout and resource cleanup. The compiler must not claim memory safety from static typing alone. If a rule is not defined normatively, the corresponding feature remains unavailable in the relevant profile.

## 5. Effect and capability rules

Contract code may access host functionality only through declared, versioned capabilities. Semantic validation must identify effectful operations and reject capabilities unavailable in the selected profile. No implicit filesystem, network, wall-clock, ambient randomness or arbitrary system-call access is allowed in CONTRACT mode.

## 6. Failure behavior

Unknown names, ambiguous overloads, unresolved imports, unsupported traits/generics, invalid ownership, forbidden effects and profile violations must produce explicit errors. The compiler must not lower an invalid program into executable bytecode.

## 7. Current status discipline

A semantic specification being accepted does not prove complete implementation. Each rule requires a rule identifier, source owner, positive/negative test and exact-revision evidence. Do not infer complete ownership, trait or effect analysis from the presence of a semantics document or a partial implementation file.
