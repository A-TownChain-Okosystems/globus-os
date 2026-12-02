# ATC-VM – Grenzen

- Eine kanonische VM-Implementierung und ein normativer Instruktionssatz.
- Keine eigene Transaktions-/Konsens-/Validatorverwaltung in der VM.
- Keine nichtdeterministischen Host-Abhängigkeiten im Konsenspfad.
- ATCLang erzeugt Bytecode, definiert aber nicht die VM-Ausführungssemantik.
- Aurora-Agenten und Genesis-Scripting erhalten keine implizite VM-Host-Autorität.

## Host-Grenze
Jeder Host Call muss allowlisted, versioniert, deterministisch und ressourcenbegrenzt sein. Netzwerk, wall-clock, Zufall und AI dürfen keine unnormierten Inputs in den Konsens-State einbringen.