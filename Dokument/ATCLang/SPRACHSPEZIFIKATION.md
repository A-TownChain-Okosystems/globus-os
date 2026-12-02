# ATCLang – Sprachspezifikation und normative Autorität

> Status: ARCHITECTURE BASELINE / REVIEW REQUIRED. Kein Sprach-Freeze und keine Produktionsfreigabe durch dieses Dokument.

## 1. Zweck
ATCLang ist die native Anwendungssprache des A-TownChain-Ökosystems, insbesondere für Smart Contracts und on-chain Anwendungslogik. Der Compiler ist eine Rust-basierte Toolchain; die Contract-Ausführung erfolgt ausschließlich durch die kanonische ATC-VM.

## 2. Normative Quellen
| Gegenstand | Kanonische Quelle | Stand |
|---|---|---|
| Sprache/Grammatik | atclang/specs/language/SPEC.md | G1 PASSED laut Repo-Dokumentation |
| Maschinenlesbare Sprachregistry | atclang/specs/language/registry.json | vorhanden |
| Semantik | atclang/specs/semantics/SPEC.md | G2 accepted; Implementierungsabgleich offen |
| Bytecode | atclang/specs/bytecode/SPEC.md / ATC-BC-001 | ATCB v1 frozen |
| IR | atclang/specs/ir/SPEC.md / ATC-IR-001 | DRAFT |
| ABI | atclang/specs/abi/SPEC.md / ATC-ABI-001 | DRAFT |
| Standardbibliothek | atclang/specs/stdlib/SPEC.md | DRAFT |
| VM-Ausführungsvertrag | atclang/specs/execution/ATCB-1-ATC-VM-EXECUTION-CONTRACT.md | DRAFT |

Die normative Sprach-/Bytecode-SSOT liegt im eigenständigen Repository atclang; Governance-SSOT ist atc-standards. Dieses Dokument dupliziert keine normative Spezifikation.

## 3. Änderungsregel
Sprachregeln dürfen nicht allein durch Parser- oder Compilerverhalten entstehen. Jede Änderung benötigt Spec-Version, Registry-Update, Kompatibilitätsanalyse, positive/negative Conformance-Vektoren, Compiler-/VM-Nachweis und formale Freigabe.

## 4. Sprachumfang und Reifegrad
G1 ist laut Spezifikation bestanden. Das bedeutet nicht, dass die gesamte Sprache im aktuellen Rust-Core implementiert ist. Die aktuelle Repository-Statusdokumentation beschreibt eine eingeschränkte ausführbare Teilmenge. Contract-Quellen werden durch das E1-Gate fail-closed abgelehnt; produktive Contract-Unterstützung ist dort mit null ausgewiesen.

## 5. Sprachprofile
- CONTRACT: deterministisch, begrenzte Ressourcen, explizite Host-Capabilities.
- APPLICATION: kontrollierte Host-Schnittstellen außerhalb der Konsensausführung.
- SYSTEM: nur über gesonderte normative Freigabe und explizite Privilegien.
- UNRESTRICTED: niemals automatisch für L1-Contract-Ausführung zulässig.

Vollständige Profile bleiben bis zum Freeze der Profile-Spezifikation offen.

## 6. Abnahmekriterien
Jede Grammatikregel hat eine ID und positive/negative Tests. Parser, Semantik und Codegen müssen dieselbe Spec-Version implementieren. Nicht unterstützte Konstrukte werden abgelehnt und nicht stillschweigend entfernt. Parse-/Typecheck-Erfolg ist kein Nachweis eines ausführbaren Contracts.
