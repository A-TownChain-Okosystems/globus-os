# ATCLang – Frontend Contract

> Status: IMPLEMENTATION BASELINE PARTIAL / CONTRACT REVIEW REQUIRED

## 1. Responsibility

The frontend converts source text into a source-mapped syntax representation. It does not perform contract execution, bytecode validation or blockchain-state access.

Logical stages:
1. source decoding and file identity;
2. lexical analysis;
3. token classification;
4. parsing;
5. AST construction;
6. source-map and diagnostic production.

The current standalone repository contains Rust implementation files for lexer, parser and AST under `crates/atc-core/src`. This is a path-level inventory, not proof that the full language grammar is implemented.

## 2. Required contracts

### Lexer
- deterministic tokenization for the same source bytes and language version;
- explicit handling of invalid UTF-8, comments, literals, escapes and numeric boundaries;
- stable source spans for every token;
- no silent token dropping or normalization that changes program meaning.

### Parser
- consumes the versioned grammar and selected language profile;
- produces explicit syntax errors with source spans;
- rejects unsupported constructs instead of silently erasing or rewriting them;
- defines precedence, associativity, recovery and end-of-file behavior.

### AST
- represents every accepted syntax construct without losing semantic information;
- preserves source locations and stable node identity where required by diagnostics;
- distinguishes declarations, expressions, statements, types and contract constructs;
- does not embed runtime state or VM execution behavior.

### Diagnostics and source maps
- diagnostics carry stable code, severity, source span and actionable explanation;
- source maps remain valid across included or generated source units;
- diagnostic wording may evolve, but machine-consumed identifiers require compatibility policy.

## 3. Frontend invariants

For a fixed source byte sequence, language version, profile and compiler build, lexing and parsing must be deterministic. Malformed or unsupported input must not produce a successful executable artifact.

## 4. Test obligations

- token-level positive and negative tests;
- grammar production coverage;
- precedence and associativity tests;
- malformed literals, comments and delimiters;
- source-span boundary tests;
- parser recovery tests;
- differential corpus tests where an independent reference exists;
- fuzzing for lexer/parser crashes and resource exhaustion.

## 5. Current implementation boundary

The audited tree contains `lexer.rs`, `parser.rs` and `ast.rs`. Do not infer complete support for every construct listed in the language specification from the existence of these files. The implementation status must be tied to individual grammar IDs and exact source/test evidence.
