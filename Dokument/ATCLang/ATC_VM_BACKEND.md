# ATCLang – ATC-VM-Backend und Ausführungsgrenze

> Status: ARCHITECTURE BOUNDARY BASELINED / E2E OPEN

## 1. Zuständigkeit
ATCLang übersetzt Quellprogramme in das normierte ATCB-Format. Die kanonische ATC-VM validiert und führt Artefakte aus. ATCLang darf keine konkurrierende produktive VM, Blockchain-State-Engine oder Konsensausführung bereitstellen.

## 2. Backend-Verantwortung
Lowering validierter IR-Konstrukte; Instruction Selection gemäß ATC-BC-001; kanonisches Operand-Encoding; Funktions-/Indexauflösung; Bytecode-Containererzeugung; Debug-Metadaten außerhalb des kanonischen Payloads; statische Output-Validierung.

## 3. ATC-VM-Verantwortung
Unabhängige Bytecode-Verifikation; Stack und Call-Frames; deterministische Instruktionsausführung; Gas-/Ressourcenabrechnung; Contract-State-Zugriff; Capability-/Host-API-Enforcement; deterministische Fehler und State Transitions.

## 4. Lokaler Interpreter in atclang
crates/atc-core/src/vm.rs enthält einen lokalen deterministischen Stack-Interpreter für die implementierte Teilmenge. README und Release-Gate benennen die kanonische ATC-VM unter a-townchain/components/vm und halten die vollständige Integration OPEN. Der lokale Interpreter darf deshalb nicht ohne gesonderte Freigabe als kanonische L1-Ausführungsautorität behandelt werden. Seine Rolle muss auf Test-, Entwicklungs- oder Differentialzwecke begrenzt und eindeutig benannt werden.

## 5. Integrationsvertrag
Compiler und ATC-VM verwenden dieselben ATCB-Golden-Vectors. Der VM-Verifier vertraut Compiler-Output nicht. Abweichende Ergebnisse, Fehlerklassen oder State Transitions sind Conformance-Fehler.

## 6. Freigabe
Kein Contract-Deploy-/Execute-GO ohne kanonische VM-Verifikation, ABI-Konformität, Ressourcen-/Gas-Vertrag, Host-Capability-Prüfung, State-Transition-Tests und SHA-gebundene E2E-Evidence.
