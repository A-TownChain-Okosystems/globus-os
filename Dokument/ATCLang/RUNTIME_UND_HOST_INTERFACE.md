# ATCLang – Runtime- und Host-Interface

> Status: TARGET CONTRACT / IMPLEMENTATION OPEN

## 1. Grundsatz
ATCLang ist Sprache und Compiler. ATC-VM ist die einzige Contract-Ausführungsautorität. Host-Interfaces stellen explizit autorisierte Dienste bereit; sie sind keine versteckte zweite Runtime.

## 2. Host-Grenze
Jeder Host-Aufruf muss in der Sprach-/ABI-/Runtime-Spezifikation registriert sein, eine stabile Signatur und Fehlersemantik besitzen, Trust-Klasse und Capability ausweisen, deterministische Eingaben im Contract-Profil besitzen und vom VM-Host-Dispatcher autorisiert werden. Fehlende Berechtigung führt fail-closed zur Ablehnung.

## 3. Verbotene implizite Zugriffe
Im Contract-Profil keine direkte OS-Zeit, Zufallsquelle, Dateisystem-, Netzwerk-, Prozess-, Thread- oder Hardwareabfrage. Externe Daten fließen nur über normierte, transaktionsgebundene und deterministisch reproduzierbare Host-Inputs ein.

## 4. Runtime-Abgrenzung
ATCLang-Compiler-Runtime darf Build-, Diagnostics-, Package- und Debug-Funktionen unterstützen. Sie darf keine zweite Ledger-, Konsens-, Blockchain-State- oder Contract-VM-Implementierung bereitstellen.

## 5. Offene Schnittstellen
ATC-ABI-001 und ATCB-ATVM-EXECUTION-001 sind Drafts. Calling Convention, Typ-Encoding, Fehlerklassen, Storage-Hostcalls, Event-Ausgabe, Capability-IDs und Transaktionskontext benötigen Freeze und Conformance-Evidence.
