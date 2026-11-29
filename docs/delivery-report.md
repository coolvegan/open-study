# Lieferbericht — P1-Softwarestand

| Feld | Inhalt |
|---|---|
| Stand | 2026-11-29 |
| Umfang | P1: Erfassung, Consent, Queries, SDV, Archiv, Prüfung, Backup, Betrieb |
| Anforderungen | 118 |
| Status | **56 erfüllt · 32 teilweise · 30 offen** |
| Menschlich blockiert | 14 |

**Kurzfassung:** Der P1-Kern ist funktional vollständig für den vertikalen Durchstich und
für einen Ein-Zentrum-Piloten technisch vorbereitet — mit einer Ausnahme: die
Gerätesignatur ist implementiert, aber es fehlen noch externe Zeitanker und
Bildsignaturen. Nicht enthalten sind alle Anforderungen, die Unterschriften, Verträge
oder Behörden brauchen.

---

## 1. Was läuft (mit Nachweis)

| Fähigkeit | Nachweis |
|---|---|
| Formular, Validierung, Bereiche | `cargo test` (Schema) |
| Pseudonym, Einschluss nur durch Admin | `POST /api/v1/subjects` |
| Recovery-Karte, Einmal-Code | `POST /api/v1/activate` (Code danach verbraucht) |
| Gerätesignatur (ECDSA P-256, WebCrypto) | `tests/pwa-e2e.mjs`: fremde Signatur → 401 |
| Einwilligung mit Scopes, Widerruf | Consent-Gate: ohne `core` kein Ereignis |
| Erfassung, Idempotenz | gleiche Request-ID → 200 mit derselben ID |
| AES-256-GCM, Nonce-Ableitung, AAD | Unit-Tests, Vertauschung schlägt fehl |
| Crypto-Shredding | `studytech-cli shred`, danach unlesbar |
| Queries, SDV, Monitor-Link | Konsole + `/api/v1/queries`, `/sdv`, `/monitor` |
| Audit-Hashkette | `/api/v1/audit` meldet `chain_valid` |
| Archiv, Merkle, Manipulationserkennung | Restore-Drill, Go-Verifier |
| Verschlüsseltes Backup, Restore | `backup` / `restore`, Drill |
| KEK-Rotation | `rotate` verpackt alle DEKs neu, Export bleibt gültig |
| Anker mit Hashkette | `anchor` / `verify-anchor` erkennt Rollback |
| 10.000 Ereignisse | `bench`: 841/s, 11,9 s |
| PWA ohne npm, offline, CSP | `web/`, Screenshot, `node --check` |
| Docker/Compose, non-root, kein DB-Port | Compose-Smoke, Health, CSP |
| K8s-Manifeste | `deploy/k8s/studytech.yaml` (nicht gegen Cluster getestet) |

`./tests/acceptance.sh` führt alles aus und endet mit `ACCEPTANCE OK`.

---

## 2. Umsetzung

```
crates/core/     Schema, Kanonisierung, AES-256, SQLite-Store, Identity, Archiv, ODM, Backup, Signatur
crates/server/   Axum: signierte API, Consent-Gate, Queries, SDV, Monitor, Export
crates/cli/      init, enroll, add, seed, export, verify, odm, backup, restore, rotate, bench, anchor, shred, demo
verifier/        Go, Standardbibliothek, Hash- und Merkle-Prüfung
web/             PWA (Aktivierung, Signatur, Consent, Historie) + Zentrums-Konsole
deploy/          Dockerfile, Compose, Caddy, k8s, Backup, Restore-Drill, SBOM
tests/           pwa-e2e.mjs (echte WebCrypto-Signatur), e2e.sh, acceptance.sh
```

**Tests:** 17 Rust-Unit, 1 Go-Verifier, 1 signierter E2E, 1 Restore-Drill, 1
Abnahme-Lauf. `fmt`, `clippy -D warnings`, `go vet` sauber.

---

## 3. Definition of Done

**E** erfüllt · **T** teilweise · **O** offen

| Domäne | Anz. | E | T | O | Rest |
|---|---:|---:|---:|---:|---|
| Scope | 4 | 3 | 1 | 0 | MDR-Memo |
| Zugriff | 8 | 3 | 4 | 1 | Zweck-Claim, Audit für Lesen |
| Einschluss | 6 | 6 | 0 | 0 | — |
| Einwilligung | 6 | 4 | 2 | 0 | geprüfte Texte, Safety-Grundlage |
| Patientenerfassung | 8 | 7 | 1 | 0 | Korrektur-UI |
| Zentrum/Visiten | 5 | 2 | 1 | 2 | Quellen-Vorrang, Amendment-Queue |
| Papier | 4 | 0 | 1 | 3 | Druck, QR, Doppelerfassung |
| Query/SDV | 5 | 4 | 1 | 0 | Vollständigkeitsbericht |
| Safety | 4 | 1 | 2 | 1 | Eskalationsrunbook, Testlauf |
| Datenmodell | 9 | 7 | 1 | 1 | `site_policy` |
| Schnittstellen | 5 | 3 | 1 | 1 | ODM-Roundtrip, CSV |
| Sicherheit | 9 | 5 | 2 | 2 | externer TSA, Signatur der Images |
| Datenschutz | 7 | 1 | 1 | 5 | DSFA, Löschkonzept, Art. 15–20 |
| Betrieb | 13 | 4 | 5 | 4 | Rotationstest im Betrieb, SLI |
| NFR | 6 | 2 | 3 | 1 | Browser-Matrix, Barrierefreiheit |
| Regulatorik | 6 | 2 | 3 | 1 | Validierungsplan, Traceability-Datei |
| Adoption | 13 | 2 | 3 | 8 | Support, Schulung, Referenz, Vertrag |
| **Summe** | **118** | **56** | **32** | **30** | |

---

## 4. Menschlich blockiert (14)

| Anforderung | Blockiert durch |
|---|---|
| REQ-SCOPE-04 | MDR-Memo, Gegenzeichnung |
| REQ-PRIV-01, -02, -04, -06 | DSFA, Löschkonzept, Rechtsgrundlage, AVV |
| REQ-CON-01, -05 (Texte) | geprüfte Einwilligung, Ethikvotum |
| REQ-SAF-03 | ärztliche Eskalation, 24/7 |
| REQ-ADP-05…11 | Support, Schulung, Referenzzentrum, Vertrag |
| REQ-OPS-05 | Incident-Prozess mit benannten Personen |
| O-01…O-05 | Scope, Rollen, Budget, Rechtsgrundlage, Go/No-Go |

---

## 5. Bewusste Abweichungen

| Abweichung | Grund | Konsequenz |
|---|---|---|
| SQLite eingebettet statt Postgres (I-15) | kein Listener, P1-Größe | Postgres-Adapter P2 |
| Anker lokal, kein TSA (I-17) | Vertrag/Anbieter fehlt | Rollback nur gegen eigenen Anker erkannt |
| K8s-Manifeste ungetestet | kein Cluster in der Umgebung | Compose ist der belegte Pfad |
| Keine Image-Signatur | Schlüssel/Infrastruktur fehlt | `cosign` bleibt offen |
| Kein ODM-Roundtrip gegen Fremdsystem | Zielsystem fehlt | eigener Export getestet |

---

## 6. Starten

```bash
cargo run -p studytech-cli -- demo /tmp/st-demo
cargo run -p studytech-server
# http://127.0.0.1:8080        PWA
# http://127.0.0.1:8080/console.html  Konsole
./tests/acceptance.sh
ADMIN_TOKEN=dev docker compose -f deploy/compose.yml up --build
```

Ablauf im Pilot: Admin legt Teilnehmer an (`POST /api/v1/subjects`) und druckt den
Recovery-Code. Patient aktiviert sein Gerät, willigt ein, erfasst. Zentrum sieht
Teilnehmer, Queries, SDV und exportiert.

---

## 7. Offene Engineering-Punkte

1. Site-Konsole um Visitenplan und Vollständigkeitsbericht erweitern.
2. Quellen-Vorrang und Amendment-Queue im Schema durchsetzen.
3. ODM-Roundtrip gegen ein echtes Zielsystem.
4. Externer Zeitanker (RFC-3161) und Image-Signatur.
5. K8s gegen einen echten Cluster testen.
6. Papier-CRF mit QR.

Der Rest ist Vertrag, Ethik und Geld — nicht Code.
