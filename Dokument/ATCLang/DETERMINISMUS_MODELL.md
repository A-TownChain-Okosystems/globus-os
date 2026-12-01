# ATCLang – Determinismusmodell

> Status: REQUIREMENTS BASELINED / FULL CONFORMANCE OPEN

## 1. Invariante
Identische normative Spracheingabe, Compiler-Version, Konfiguration und Abhängigkeiten müssen identische kanonische Compilerartefakte erzeugen. Identischer verifizierter Bytecode, State und dieselbe VM-Version müssen identische Ergebnisse, Fehlerklassen und State Transitions erzeugen.

## 2. Compile-Time
Stabile Symbol-/Modulreihenfolge; kanonische IR-/Bytecode-Serialisierung; keine zufälligen IDs oder Zeitstempel im Payload; festgeschriebene Compilerflags und Dependency-Lockfiles; reproduzierbare Optimierungspässe; identische Diagnosen.

## 3. Contract-Determinismus
Im Contract-Profil verboten sind implizite Zeit, Zufall, Netzwerk, Dateisystem, Prozess-/Thread-Erzeugung, Hardwaremerkmale und nichtdeterministische Iterationsreihenfolgen. Externe Daten müssen als explizite transaktionsgebundene Eingaben normiert werden.

## 4. Fehlerdeterminismus
Overflow, Division durch Null, Stackfehler, ungültiger Bytecode, Capability-Verletzung und Ressourcenerschöpfung benötigen stabile Fehlerklassen. Fehler dürfen nicht von Hostplattform, Locale oder Runtime-Version abhängen.

## 5. Evidence
Golden Vectors, mehrfachen Clean Builds, unabhängige Runner, Bytecode-Hashvergleich und VM-Differentialtests sind erforderlich. Ein erfolgreicher Einzeltest ist kein vollständiger Determinismusnachweis.
