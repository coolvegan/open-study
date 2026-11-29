# Studytech

Software für dezentrale klinische Studien: Patientendaten per Smartphone, doppelblind,
getrennte Identitäten, papierkompatible CRFs, DSGVO-tauglich.

**Status:** Spezifikation v1.0, Anforderungsdokument, Entscheidungsregister — noch kein Code.

**Einstieg:** [docs/STATUS.md](docs/STATUS.md) (15 Minuten) · [docs/decisions.md](docs/decisions.md)

## Schnellstart

```bash
cargo run -p studytech-cli -- demo /tmp/st-demo   # Erfassung → Archiv → Manipulation → Shredding
cargo run -p studytech-server                    # PWA auf http://127.0.0.1:8080
./deploy/restore-drill.sh                        # Backup, Restore, Verifier, Tamper-Test
./tests/e2e.sh                                   # signierter HTTP-End-to-End
./tests/acceptance.sh                            # alles: Lint, Tests, Drill, Rotation, Anker, Last
ADMIN_TOKEN=dev docker compose -f deploy/compose.yml up --build
```

| Pfad | Inhalt |
|---|---|
| `crates/core` | Schema, Kanonisierung, AES-256-GCM, Store, Archiv, ODM, Backup |
| `crates/server` | Axum-API und statische PWA |
| `crates/cli` | init, enroll, seed, export, verify, odm, backup, restore, shred, demo |
| `verifier` | Unabhängige Prüfung in Go, nur Standardbibliothek |
| `web` | PWA (Signatur, Consent, Historie) und Zentrums-Konsole, ohne npm |
| `deploy` | Dockerfile, Compose, Caddy, Backup- und Restore-Skripte |

## Worum es geht

Studien laufen bis heute überwiegend auf Papier: Ein Prüfbogen (CRF) wird am Zentrum
ausgefüllt, jemand tippt ihn später in ein EDC-System, ein Monitor vergleicht beides,
und jede Änderung braucht einen Vermerk. Studytech abstrahiert genau diese Kette — nicht
mehr und nicht weniger:

| Papier | Studytech |
|---|---|
| Prüfbogen (CRF) | versionierte Formulardefinition |
| Handschnittliche Eintragung | signiertes Ereignis in einem Append-only-Log |
| Durchschlag / Kopie | unveränderlicher Event-Hash, Export |
| Korrektur mit Initialen | neues Ereignis mit Verweis auf das alte |
| Monitor-Abgleich (SDV) | Quellenangabe (`app`, `paper`, `site`) und Prüf-Workflow |
| Queries | Datenklärungs-Workflow am Ereignis |
| Blindbruch per Notfallkuvert | protokollierter Entblindungspfad außerhalb der Software |

## Dokumente

| Datei | Inhalt |
|---|---|
| [docs/STATUS.md](docs/STATUS.md) | **Einstieg:** Wo das Projekt steht und was nur du entscheiden kannst |
| [docs/delivery-report.md](docs/delivery-report.md) | Lieferbericht: 56/32/30, Nachweise, Abweichungen |
| [docs/decisions.md](docs/decisions.md) | Entscheidungsregister inkl. intern getroffener Entscheidungen |
| [docs/adoption.md](docs/adoption.md) | Was ein Zentrum braucht, um von Papier zu wechseln |
| [docs/deployment.md](docs/deployment.md) | Compose/K8s, Container-Regeln, Backup-Matrix, Restore-Szenarien |
| [docs/requirements.md](docs/requirements.md) | **Normativ:** Anforderungs-IDs, Abnahmekriterien, Prüfmethoden, Phasen |
| [docs/spec.md](docs/spec.md) | Design und Begründung: Architektur, Datenmodell, Blinding, DSGVO, Papier-Brücke |
| [docs/synthesis.md](docs/synthesis.md) | These / Antithese / Synthese pro Designentscheidung |
| [docs/key-management.md](docs/key-management.md) | Schlüsselrituale: Zeremonie, Rotation, Freigabe, Notfall — kinderleicht bedienbar |
| [docs/runbooks/ceremony.md](docs/runbooks/ceremony.md) | Druckbare Checkliste für die Schlüsselzeremonie |
| [docs/runbooks/release.md](docs/runbooks/release.md) | Druckbares Runbook für die Freigabe am Studienende |
| [docs/glossary.md](docs/glossary.md) | Begriffe (CRF, SDV, IWRS, TTP, Crypto-Shredding …) |
| [docs/project-assessment.md](docs/project-assessment.md) | Zuschnitt, Mindestbedingungen, Gates, korrigierte Behauptungen |
| [docs/stakeholders.md](docs/stakeholders.md) | Stakeholder-Map, Portal-Rollen, Notar vs. Krypto, Datenliefer-Matrix, Metronom |
| [docs/access-matrix.md](docs/access-matrix.md) | Zugriffsmatrix Phase 1: Rollen × Datenklassen, Zweckbindung, RLS, Tests |
| [docs/storage-model.md](docs/storage-model.md) | Datenbank vs. Tresor-Datei: Format, Nonce-Regeln, Integrität, Vektoren |
| [docs/adr/0001-speicher-container.md](docs/adr/0001-speicher-container.md) | Entscheidung: Hybrid aus tar-Container und eigenem Envelope |
| [docs/adr/0002-frontend-wasm.md](docs/adr/0002-frontend-wasm.md) | Frontend: erst Vanilla JS, später Rust/WASM-Kern ohne Bindings |
| [docs/supply-chain.md](docs/supply-chain.md) | Rust/Go: Bedrohungen, Kontrollen, Allowlist, Release-Kette |
| [docs/risk/2026-11-supply-chain.md](docs/risk/2026-11-supply-chain.md) | Risikoakzeptanz Phase 1: Baseline, Restrisiko, Auslöser für Neubewertung |
| [docs/iso-13485.md](docs/iso-13485.md) | ISO 13485: Klausel-Abbildung, Lücken, §7.4 Lieferantenkontrolle |
| [docs/spec-completeness.md](docs/spec-completeness.md) | Reifegrad: Scorecard 37/60 vs. 28/60, Drift D1–D12, minimaler Fix |
| [docs/dpia/README.md](docs/dpia/README.md) | DSFA-Gerüst (Entwurf, nicht freigegeben) |
| [docs/roles.md](docs/roles.md) | Rollenmodell: welche Sitze besetzt sein müssen, was der Gründer verantwortet |

## Kernentscheidungen in einem Satz

1. **Kein reines Self-Service-Enrollment.** Pseudonym-first, aber mit Recovery-Karte aus
   dem Prüfzentrum — sonst erzeugt der Browser-Speicher Datenverlust und Safety-Lücken.
2. **Ein Ingestion-Endpunkt, zwei Rechtsmodi.** Arztweg und Poolweg sind Metadaten,
   keine getrennten Pipelines.
3. **Keine durchgängige Client-E2E-Verschlüsselung.** Sicherheitskritische Werte müssen
   serverseitig prüfbar sein. Stattdessen: Envelope-Verschlüsselung at rest pro Patient
   plus Crypto-Shredding.
4. **Blinding ist Phase 3, nicht Phase 1.** Wenn es kommt, wird es eingekauft — das
   Erfassungssystem kennt dann nur Kit-Nummern, nie die Zuordnung.
5. **Schema ist das Produkt.** Ein kanonisches internes Schema mit verlustmeldenden
   Mappings nach ODM und FHIR; Version-Pinning pro Patient.
6. **Der Auswertungsschlüssel liegt ab Phase 3 beim Notar.** Phase 1 arbeitet ohne SEK.
   Daten liegen in der Datenbank ausschließlich AES-256-verschlüsselt.
7. **Der Container ist geliehen, das Envelope ist unseres.** Postgres als Live-Store,
   tar + NDJSON als Archivcontainer, eigenes Envelope für Schlüssel, Integrität und
   Anker (ADR 0001, Nachtrag).

## Technik

| Schicht | Sprache | Begründung |
|---|---|---|
| Anwendung, Betrieb, CLI | **Rust** | Speichersicherheit, ein Binary, gute Krypto-Bibliotheken |
| Verifier (zweite Implementierung) | **Go, nur Standardbibliothek** | andere Sprache, keine Fremd-Crates — eigene Lieferkette bleibt leer |
| PWA | **Vanilla JavaScript (ES-Module)** | kein npm, kein Build-Schritt; Rust/WASM-Kern ab Phase 1.5 (ADR 0002) |
| Skripte, Analysen, Einmal-Tools | **kein Python, kein npm** | Auswertung über Export, nicht über Ad-hoc-Skripte |

## Nächster Schritt

**Gate 1 vor Code:** zehn Gespräche mit Prüfärzten/KKS, ein Blank-CRF, eine schriftliche
Interessenbekundung. Erst danach der vertikale Durchstich (ein Formular, offline, Sync,
ODM-Export). Die vollständige Beurteilung steht in
[docs/project-assessment.md](docs/project-assessment.md).

> **Statuswarnung:** Die Spezifikation beschreibt den vollen Ausbau. Für Phase 1 gilt
> der reduzierte Zuschnitt aus der Projektbeurteilung: observativ, ein Zentrum, kein
> Blinding, kein Notar, keine TTP. Ohne benannten Fach-Mitverantwortlichen und
> juristisches Gutachten: keine Patientendaten.

## Rechtlicher Hinweis

Dieses Repository enthält Design-Dokumente, keine Rechtsauskunft. DSFA, Rechtsgrundlage,
MDR-Einordnung und Ethikvotum sind pro Land und pro Studie zu klären.
