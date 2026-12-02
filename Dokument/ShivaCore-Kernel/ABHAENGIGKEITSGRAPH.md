# ShivaCore Kernel – Abhängigkeitsgraph

> Status: INITIAL_BASELINE / REVIEW REQUIRED  
> Domäne: `ShivaCore-Kernel`  
> Keine Implementierungs- oder Releasefreigabe.

## Domänenkanten
1. system/shivacore-api bleibt einzige ABI-SSOT
2. GlobusOS konsumiert Kernelmechanismen über definierte ABI-/IPC-Grenzen
3. Konkrete Gerätetreiber verbleiben im GlobusOS-Service-Space
4. DA-HEFT-/Accelerator-Planung und Ring-3-Scheduling bleiben getrennt

## Layer-Regeln
- Architekturspezifischer Entry/HAL → generische Kernelmechanismen → explizite ABI-/IPC-Verträge.
- Keine zyklischen Layer-Abhängigkeiten ohne genehmigte ADR.
- Test-only, cfg-/target-spezifische, build-time und runtime edges getrennt erfassen.
- Öffentliche Symbole, Makros, FFI und externe Consumer gehören in den Graph.

## Status
DOMAIN_GRAPH_BASELINED / SYMBOL_GRAPH_OPEN. Dies ist kein maschinell erzeugter vollständiger Codegraph.

## Nachweis
Vollständige Tree-Inventur, beide Compile Roots, Imports/Exports, cfgs, Makros, Build-Skripte, Consumer-Matrix, Zyklus-/Visibility-Analyse, Toolversion, exakter SHA und SHA-256 des Graphartefakts erforderlich.

---
Governance: Änderungen mit Owner, Datum, Grund, betroffenen Standards und Evidence nachführen.