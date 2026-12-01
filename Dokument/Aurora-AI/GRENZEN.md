# Aurora-AI – Grenzen

- Aurora ist keine Blockchain-VM und keine Konsenskomponente.
- Keine implizite Autorität über Wallets, Schlüssel, OS- oder Chain-Operationen.
- Tool-Side-Effects benötigen explizite Policy, Capability und ggf. Benutzerfreigabe.
- ModelHub-Adapter, Tool-Runtime und Memory benötigen eindeutige SSOTs.
- Datenherkunft, Retention und Löschpfade sind Teil des Sicherheitsvertrags.

## Trust Boundaries
Prompts, Dokumente, Tool-Ausgaben und externe Connector-Inhalte sind untrusted data. Kein Inhalt darf selbst Policy, Berechtigungen oder Toolfreigaben erteilen. Side-Effects müssen vor Ausführung autorisiert und nachträglich auditierbar sein.