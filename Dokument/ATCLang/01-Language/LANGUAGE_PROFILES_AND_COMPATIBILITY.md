# ATCLang – Language Profiles and Compatibility

> Status: TARGET CONTRACT / PROFILE SPECIFICATION OPEN

## 1. Purpose

ATCLang may serve more than one deployment environment. Profiles constrain which language features and host effects are legal in each environment. A profile is a normative capability boundary, not a compiler convenience flag.

## 2. Proposed profile separation

| Profile | Intended use | Permitted effects | Status |
|---|---|---|---|
| `CONTRACT` | Smart contracts executed by ATC-VM | Explicit, deterministic VM host capabilities only | Design target; complete profile contract open |
| `APPLICATION` | Off-chain applications and tools | Explicit host APIs under the host application's policy | Design target |
| `SYSTEM` | Privileged system software | Only under separate standards approval and a defined trust boundary | Not authorized by this document |
| `UNRESTRICTED` | General-purpose experimentation | Not eligible for consensus-critical execution | Must never be implicitly accepted as CONTRACT |

The compiler must require an explicit profile or a documented default. It must not infer CONTRACT eligibility from a file extension or successful parsing.

## 3. Compatibility dimensions

Compatibility must be tracked independently across:
- language specification version;
- compiler version and build identity;
- profile version;
- IR contract version;
- ATCB bytecode format version;
- artifact/container version;
- ABI and host-interface version;
- canonical ATC-VM execution-contract version.

A single compiler semver value cannot substitute for these independent compatibility dimensions.

## 4. Required compatibility policy

For every release, publish a machine-readable compatibility tuple and define:
- accepted source-language versions;
- emitted bytecode versions;
- supported VM versions;
- profile-specific feature availability;
- deprecated and removed features;
- deterministic diagnostic identifiers for rejected constructs.

Unknown major versions and unsupported profile features must fail closed.

## 5. Source-level compatibility

A source change is breaking if it changes parsing, name resolution, typing, ownership/effect rules, observable diagnostics relied upon by tooling, or the meaning of a valid program. Any compatibility promise must be tied to a versioned specification and conformance suite.

## 6. Open decisions

The exact profile grammar, feature matrix, default profile, module visibility rules and version negotiation are not frozen here. They require a normative specification and positive/negative vectors before implementation is considered conformant.
