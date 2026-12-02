# ATCLang – Gas- und Ressourcenmodell

> Status: DESIGN OPEN / NORMATIVE GAS SPECIFICATION REQUIRED

## 1. Ziel
Contract-Ausführung muss hinsichtlich Rechenzeit, Speicher, Stack, Calls, Storage und Host-Aufrufen begrenzt und deterministisch abrechenbar sein.

## 2. Zuständigkeit
ATCLang kann Ressourcenbedarf sichtbar machen und statische Fehler erkennen. Verbindliche Gas-Abrechnung und Enforcement liegen bei der kanonischen ATC-VM. Der Compiler darf keine konkurrierende Gas-Autorität implementieren.

## 3. Erforderliche Festlegungen
Kosten je Opcode und Version; Speicher-/Storage-/Event-Kosten; Host- und Kryptografiekosten; maximale Stackhöhe, Call-Tiefe und Ausführungsgrenzen; deterministisches Out-of-Gas; atomare Fehlerbehandlung; Kostenänderungen und Rückwärtskompatibilität.

## 4. Aktueller Befund
Der lokale Stack-Interpreter verwendet ein hartes Schrittlimit als Zwischenlösung bis zur Anbindung des kanonischen Gasmodells. Die Gas-Spezifikation liegt als Draft vor. Historische Gas-Tabellen aus ATC-92/93 sind keine ausreichende normative Grundlage für die aktuelle VM.

## 5. Abnahme
Gas-Vektoren vergleichen Compiler-Output und kanonische VM-Ausführung. Gleicher Bytecode, State und VM-Version müssen identische Kosten und denselben deterministischen Fehler ergeben.
