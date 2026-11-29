# Lieferbericht — P1-Softwarestand

| Feld | Inhalt |
|---|---|
| Stand | 2026-11-29 |
| Umfang | P1-Kern: Erfassung, Verschlüsselung, Archiv, Prüfung, Backup, Deployment |
| Anforderungen | 118 in `requirements.md` |
| Status | **38 erfüllt · 35 teilweise · 45 offen** |
| Blockiert durch Menschen | 14 Anforderungen (unten) |

**Kurzfassung:** Der vertikale Durchstich läuft und ist geprüft. Das ist ein
funktionsfähiger P1-Kern, nicht das vollständige klinische Produkt. Die Differenz ist
unten zeilenweise benannt — nicht als Fußnote.

---

## 1. Was läuft

| Fähigkeit | Nachweis |
|---|---|
| Formularversion, Validierung, Bereichsprüfung | `cargo test` (Schema-Tests) |
| Pseudonym-Erzeugung, Einschluss nur durch Admin | `studytech-cli enroll` / `POST /api/v1/subjects` |
| Ereignis-Erfassung mit Geräte- und Serverzeit | `POST /api/v1/events` |
| AES-256-GCM, abgeleitete Nonce, AAD-Bindung | `crypto`-Tests (AAD-Vertauschung schlägt fehl) |
| Crypto-Shredding | `studytech-cli shred`, Entschlüsselung danach verweigert |
| Archiv als tar + NDJSON + Manifest + Merkle | `studytech-cli export` |
| Unabhängiger Go-Verifier, stdlib-only | `verifier/`, stimmt mit Rust-Root überein |
| Manipulationserkennung | `deploy/restore-drill.sh` Schritt 6 |
| Verschlüsseltes Backup und Restore | `studytech-cli backup` / `restore` |
| PWA ohne npm, offline-Queue, CSP | `web/`, Screenshot, `node --check` |
| Docker/Compose, non-root, read-only, kein DB-Port | `docker compose up`, Health und CSP geprüft |

Gemessene Läufe:

```
seed: 20 Ereignisse, 31 Audit-Einträge
export: 20 Ereignisse, ok=true
verify: OK events=20
restore-drill: RESTORE-DRILL OK
docker: health ok, enroll 201, CSP gesetzt
```

---

## 2. Umsetzung

```
crates/core/     Schema, Kanonisierung, AES-256, Store (SQLite), Archiv, ODM, Backup
crates/server/   Axum: /api/v1/{form,subjects,events,export}, statische PWA
crates/cli/      init, enroll, add, seed, export, verify, odm, backup, restore, shred, demo
verifier/        Go, nur Standardbibliothek, prüft Hashes und Merkle
web/             PWA: Formular, Offline-Queue, Service Worker, kein Build
deploy/          Dockerfile, Compose, Caddy, backup.sh, restore-drill.sh
tests/e2e.sh     Server + Enroll + Erfassung + Validierung + Export + Verifier
```

**Teststand:** 15 Rust-Unit-Tests, 1 Go-Verifier, 1 E2E-Lauf, 1 Restore-Drill.
`cargo clippy -D warnings`, `cargo fmt --check`, `go vet` sauber.

---

## 3. Definition of Done — Abgleich

Legende: **E** erfüllt · **T** teilweise · **O** offen. Zahlen pro Domäne.

| Domäne | Anz. | E | T | O | Was fehlt für „erfüllt" |
|---|---:|---:|---:|---:|---|
| Scope | 4 | 3 | 1 | 0 | MDR-Memo als versioniertes Dokument |
| Zugriff | 8 | 3 | 4 | 1 | Zweck-Claim, RLS, Audit für Lesezugriffe, 404-Test |
| Einschluss | 6 | 2 | 2 | 2 | Recovery-Karte, Geräteschlüssel-Rotation |
| Einwilligung | 6 | 0 | 0 | 6 | kompletter Consent-Lifecycle |
| Patientenerfassung | 8 | 7 | 1 | 0 | Korrektur-UI (Feld existiert) |
| Zentrum/Visiten | 5 | 1 | 3 | 1 | Site-Konsole, Quellen-Vorrang, Visitenplan |
| Papier | 4 | 0 | 1 | 3 | Druck-CRF, QR, Doppelerfassung |
| Query/SDV | 5 | 0 | 0 | 5 | kompletter Workflow |
| Safety | 4 | 1 | 2 | 1 | Eskalationsrunbook, Testlauf |
| Datenmodell | 9 | 5 | 3 | 1 | Audit-Hashkette, `site_policy` |
| Schnittstellen | 5 | 1 | 2 | 2 | Idempotenz, ODM-Roundtrip, CSV |
| Sicherheit | 9 | 5 | 2 | 2 | externer Anker, CI/Secrets-Signatur |
| Datenschutz | 7 | 1 | 1 | 5 | DSFA, Löschkonzept, Art. 15–20 |
| Betrieb | 13 | 4 | 5 | 4 | Rotation, Monitoring, K8s, SBOM, Incident |
| NFR | 6 | 1 | 2 | 3 | Lasttest, Browser-Matrix, Barrierefreiheit |
| Regulatorik | 6 | 2 | 3 | 1 | Validierungsplan, Traceability-Matrix als Datei |
| Adoption | 13 | 2 | 2 | 9 | Support, Schulung, Referenzzentrum, Vertrag |
| **Summe** | **118** | **38** | **35** | **45** | |

**Was das heißt:** Die technisch prüfbaren Kernversprechen (Verschlüsselung, Integrität,
Archiv, Prüfung, Backup) sind belegt. Die organisatorischen und klinischen Anforderungen
sind es nicht — und können es durch Code allein nicht werden.

---

## 4. Blockiert durch Menschen (14)

Diese Anforderungen sind **nicht** durch Programmierung erfüllbar:

| Anforderung | Blockiert durch |
|---|---|
| REQ-SCOPE-04 | MDR-Memo braucht Zweckbestimmung und Gegenzeichnung |
| REQ-PRIV-01, -02, -04, -06 | DSFA, Löschkonzept, Rechtsgrundlage, AVV |
| REQ-CON-01…06 | geprüfte Einwilligungstexte, Ethikvotum |
| REQ-SAF-03 | ärztliche Eskalation, 24/7-Prozess |
| REQ-ADP-05…11 | Support-Vertrag, Schulung, Referenzzentrum, Vertragsklauseln |
| REQ-OPS-05 | Incident-Prozess mit benannten Personen |
| O-01…O-05 | Scope, Rollen, Budget, Rechtsgrundlage, Go/No-Go |

**Ohne O-01 und O-02 bleibt der Rest Theorie.** Das steht so im Entscheidungsregister.

---

## 5. Bewusste Abweichungen

| Abweichung | Grund | Konsequenz |
|---|---|---|
| **SQLite eingebettet statt Postgres** (I-15) | kein Listener, kein DB-Betrieb, P1-Größe; Backup als Datei | Postgres-Adapter ist P2; REQ-OPS-01 dadurch sogar leichter erfüllt |
| **Auth-Stub** (I-16): Admin-Token, Subjekt-Token ohne Gerätesignatur | Durchstich vor Geräte-Krypto | Geräteschlüssel und MFA sind offen (REQ-ENR-04/05) |
| **Zeitstempel als Unix-Sekunden** | kein Datumsformat im Kern nötig | RFC-3339 in Anzeige/Export nachziehen |
| **Kein externer Anker** | TSA/WORM brauchen Vertrag | Rollback-Erkennung ist derzeit nur innerhalb eines Archivs |
| **Kein SBOM/Signatur** | CI-Signatur braucht Infrastruktur | REQ-OPS-07/09 teilweise |
| **Ein Prozess, ein Host** | P1 | K8s-Pfad dokumentiert, nicht getestet |

---

## 6. Wie man es startet

```bash
# kompletter Durchstich in 10 Sekunden
cargo run -p studytech-cli -- demo /tmp/st-demo

# Server + PWA
cargo run -p studytech-server
# http://127.0.0.1:8080  (ADMIN_TOKEN default: dev-admin)

# Seed + Export + Verifier
cargo run -p studytech-cli -- seed /tmp/st
cargo run -p studytech-cli -- export /tmp/st /tmp/st/archive.tar
(cd verifier && go build -o /tmp/verifier .) && /tmp/verifier /tmp/st/archive.tar

# Backup und Restore-Übung
./deploy/restore-drill.sh

# E2E über HTTP
./tests/e2e.sh

# Container
ADMIN_TOKEN=dev docker compose -f deploy/compose.yml up --build
```

---

## 7. Nächste Schritte (intern entschieden)

1. Site-Konsole und Query/SDV-Workflow — die größte funktionale Lücke.
2. Consent-Lifecycle mit versionierten Texten.
3. Externer Anker und SBOM/Signatur.
4. Postgres-Adapter, sobald mehrere Zentren kommen.
5. Erst dann: Papier-CRF und Adoption (Schulung, Support, Referenzzentrum).

Der Reihenfolge liegt die Annahme zugrunde, dass ein Zentrum zuerst **erfassen und
exportieren** können muss, bevor es Queries und Papier braucht.
