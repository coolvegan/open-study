# Deployment und Backup

Status: entschieden (I-13, I-14). Grundlage: `spec.md` §5/§14, `storage-model.md`,
`key-management.md`, `requirements.md` §14.

---

## 1. Entscheidung

> **Das Artefakt ist ein Container. Compose und Kubernetes sind Laufzeiten, nicht
> Architekturen.**

| Phase | Laufzeit | Begründung |
|---|---|---|
| **P1** | Docker Compose auf einem Host (plus Backup-Ziel) | ein Zentrum, wenige hundert bis tausend Datensätze; K8s wäre Betrieb ohne Nutzen |
| **P2** | Kubernetes (oder Compose auf zwei Hosts) | mehrere Zentren, Rolling Updates, Self-Healing |
| **P3** | Kubernetes | Enklave, CronJobs, getrennte Namespaces |

**Nicht verhandelbar:** Dasselbe Image, dieselbe Konfiguration, dieselben Health-Endpunkte.
Ein Wechsel der Laufzeit darf keine Code-Änderung erfordern.

### Dialektik

**These (PL):** Compose ist in einem Tag deployt, jeder versteht es, kein Control Plane.

**Antithese (RR/TB):** Compose hat kein Scheduling, kein Self-Healing, keine
NetworkPolicies; bei mehreren Zentren wird Deployen zur Handarbeit. K8s liefert genau das
— aber es bringt etcd, Ingress, Storage Classes und ein eigenes Backup-Problem mit.

**Synthese (TB):** P1 Compose, P2 K8s, gemeinsames Image. Die Migration ist ein
Manifest-Wechsel, kein Umbau. Postgres bleibt in beiden Phasen **außerhalb** des
Orchestriersystems oder als eigenständiger Stateful-Dienst mit eigener Backup-Kette —
niemals als „Pod mit PVC und Hoffnung".

---

## 2. Topologie Phase 1

```
                    Internet
                       │
                 ┌─────▼─────┐
                 │  Caddy    │  TLS, Rate-Limit, CSP-Header
                 └─────┬─────┘
        ┌──────────────┼───────────────┐
        │              │               │
   ┌────▼────┐   ┌─────▼──────┐   ┌────▼─────┐
   │  pwa    │   │ ingestion  │   │ identiy  │
   │ (static)│   │  (Rust)    │   │ (Rust)   │
   └─────────┘   └─────┬──────┘   └────┬─────┘
                       │               │
                 ┌─────▼─────┐   ┌─────▼─────┐
                 │ research  │   │ identity  │
                 │  core     │   │    db     │
                 └─────┬─────┘   └─────┬─────┘
                       │               │
        ┌──────────────┴───────┐       │
        │  Backup-Volume       │◄──────┘
        │  (verschlüsselt)     │
        └──────────┬───────────┘
                   │
          ┌────────▼────────┐
          │  Offsite/WORM   │
          └─────────────────┘
```

**Netzregel:** Die Datenbanken veröffentlichen **keinen** Port. In Compose teilen
App und DB den Netzwerk-Namespace (`network_mode: service:db`) oder nutzen einen
Unix-Socket über ein gemeinsames Volume. In K8s gibt es **keinen Service** für die DB,
nur eine `NetworkPolicy`, die ausschließlich App-Pods zulässt.

---

## 3. Container-Regeln

| Regel | Warum |
|---|---|
| Image mit Digest pinnen, nie `latest` | Reproduzierbarkeit, kein stiller Wechsel |
| Non-root-User, read-only Rootfs | Blast Radius |
| Keine Secrets im Image oder in Compose-Dateien | Secrets kommen aus dem Secret Store |
| Health- und Readiness-Endpunkt | Restart-Logik ohne Rätselraten |
| SBOM je Image | Inventar für Reaktion |
| Signatur (`cosign`) | Herkunft prüfbar |
| Migration als eigener Job, nicht im App-Start | kein halb migrierter Zustand bei Neustart |
| Ein Prozess pro Container | Logs, Restarts, Ressourcen |

**Verboten:** `--privileged`, Host-Netzwerk außer für den Reverse Proxy,
Docker-Socket im Container, Datenbank-Port nach außen.

---

## 4. Compose (P1)

```yaml
services:
  db:
    image: postgres:16@sha256:…
    volumes: [db-data:/var/lib/postgresql/data]
    # kein ports:
  app:
    image: registry.example/studytech-ingestion@sha256:…
    network_mode: "service:db"   # DB nur über loopback erreichbar
    env_file: /etc/studytech/app.env
    read_only: true
    tmpfs: [/tmp]
  identity:
    image: registry.example/studytech-identity@sha256:…
    network_mode: "service:identity-db"
  proxy:
    image: caddy:2@sha256:…
    ports: ["443:443"]
```

- Backups laufen als **CronJob-Container** mit derselben Backup-Logik wie später in K8s.
- Restore wird auf einem **separaten Host** geübt, nie auf dem Produktionshost.
- Updates: `docker compose pull && up -d` mit vorherigem Backup und Health-Check.

---

## 5. Kubernetes (P2/P3)

Was sich ändert:

| Thema | Compose | K8s |
|---|---|---|
| Secrets | Datei/Env | External Secrets oder CSI-Treiber, nie `Secret` in Git |
| Netz | Netzwerk-Namespace | `NetworkPolicy` + kein DB-Service |
| Storage | Named Volume | PVC mit StorageClass, Snapshots **plus** logisches Backup |
| Jobs | Cron-Container | `CronJob` für Backup, `Job` für Verifier |
| Updates | `compose up` | RollingUpdate, `PodDisruptionBudget` |
| Rechte | Rootfs read-only | `securityContext`, `PodSecurity: restricted` |

Was **nicht** mitwandert: Die Backup-Logik bleibt dieselbe (logischer Dump plus
WAL-Archiv), weil ein PVC-Snapshot allein keinen konsistenten logischen Stand garantiert.

**Warnung:** Ein K8s-Cluster ist selbst ein backup-pflichtiges System (etcd, Zertifikate,
Secrets). Wer die Anwendung sichert, aber nicht das Cluster, hat ein halbes Backup.

---

## 6. Backup-Matrix

Regel: **3-2-1-1-0** — drei Kopien, zwei Medien, eine offsite, eine offline/immutable,
null unentdeckte Fehler.

| Objekt | Methode | Frequenz | Aufbewahrung | Restore-Ziel |
|---|---|---|---|---|
| Forschungs-DB | `pg_dump` + WAL-Archiv | täglich + kontinuierlich | 30 Tage täglich, 12 Monate monatlich | RPO ≤ 24 h (Ziel: ≤ 15 min mit WAL) |
| Identitäts-DB | eigener `pg_dump`, eigener Schlüssel | täglich | 30 Tage | unabhängig von Forschungsdaten |
| Archiv (tar + NDJSON) | Kopie plus Verifier-Prüfung | bei Erstellung und monatlich | Studienlaufzeit | byte-identisch |
| Keydir (Wraps) | Kopie, getrennter Custodian | bei Änderung, täglich | Studienlaufzeit | ohne Keydir keine Lesbarkeit |
| Revocation-List | append-only, WORM | bei Änderung | Studienlaufzeit | vor jedem Restore anwenden |
| KMS-Konfiguration | HSM-Backup bzw. Schlüssel-Escrow | bei Änderung | Studienlaufzeit | ohne KEK keine Entschlüsselung |
| Audit-Log | Shiping nach WORM/SIEM | kontinuierlich | gesetzlich | unveränderlich |
| Container-Images | Registry mit Retention | je Release | 12 Monate | Image + SBOM |
| Dokumente | Git-Remote | je Commit | dauerhaft | jederzeit |

**Verschlüsselung der Backups:** AES-256-GCM mit einem **eigenen** Backup-Schlüssel, der
nicht derselbe ist wie der Operations-KEK. Der Schlüssel liegt im KMS **und** als
versiegelter Recovery-Code bei der Geschäftsführung — sonst ist ein KMS-Verlust ein
Datenverlust.

**Was nicht ins Backup gehört:** Secrets (aus dem Secret Store wiederherstellbar),
Ciphertext ohne Keydir (nutzlos), Rohlogs mit Personenbezug (nur aggregiert).

---

## 7. Restore-Szenarien

| Szenario | Vorgehen | Ziel |
|---|---|---|
| Datenbank korrupt | letzter Dump + WAL bis zum Zeitpunkt | RTO ≤ 8 h |
| Volume verloren | Dump + Keydir + Revocation-List | RTO ≤ 8 h |
| Host verloren | Neuaufbau aus IaC, Dump einspielen | RTO ≤ 8 h |
| Archiv beschädigt | Neu-Export aus DB, Verifier-Vergleich | RTO ≤ 1 Tag |
| Ransomware | Offline-Kopie, sauberer Host, kein Lösegeld | RTO ≤ 1 Tag |
| Keydir verloren | ohne Wraps keine Entschlüsselung → **Datenverlust** | nicht behebbar |
| Falsche Löschung | Dump + Revocation-List prüfen, Shredding rückgängig nicht möglich | Einzelfall |

**Der Keydir ist der kritische Pfad.** Er wird getrennt vom Datenbackup verwahrt und
monatlich mit einem Canary geprüft.

---

## 8. Testplan

| Test | Rhythmus | Nachweis |
|---|---|---|
| Automatischer Restore in isolierte Umgebung | monatlich | Canary lesbar, Hash stimmt |
| Canary-Entschlüsselung über echten Pfad | monatlich | „grün" im Dashboard |
| Menschliche Übung mit Papier-Runbook | jährlich | Protokoll, Dauer gemessen |
| Absichtlich fehlschlagender Test | jährlich | Alarm wird ausgelöst |
| Verifier gegen Archiv | bei Erstellung und monatlich | fail-closed bei Manipulation |
| Image-Rebuild aus Quelltext | je Release | Hash-Vergleich |

**Regel:** Ein Backup ohne Restore-Test ist eine Behauptung. Ein Restore ohne
Verifier-Prüfung ist ein halber Restore.

---

## 9. Anti-Patterns

| Anti-Pattern | Warum es scheitert |
|---|---|
| Postgres im K8s-Pod mit PVC, kein logisches Backup | Snapshot ist nicht konsistent, Restore unklar |
| `latest`-Tags | stiller Wechsel, kein Rollback |
| Secrets in Compose/Git | jeder mit Repo-Zugriff hat sie |
| DB-Port veröffentlicht „nur intern" | wird zur offenen Tür |
| Backup auf dasselbe Volume | Volume weg, Backup weg |
| Backup-Schlüssel im selben KMS | KMS weg, alles weg |
| Restore nie geübt | RTO ist Fantasie |
| K8s-Cluster ohne etcd-Backup | Anwendung sicher, Plattform verloren |

---

## 10. Offene Punkte (O)

| Frage | Warum nicht intern |
|---|---|
| Hosting-Anbieter und Vertrag | Geld, AVV, Datenresidenz |
| Ob K8s in P2 wirklich nötig ist | Kosten, Personal |
| Backup-Ziel (Cloud/WORM-Anbieter) | Vertrag, Kosten |
| Wer den zweiten Operateur stellt | Besetzung |

---

## 11. Anforderungen

Siehe `requirements.md` §14: REQ-OPS-09 bis REQ-OPS-13 (Images, Netz, Backup-Matrix,
Restore-Test, K8s-Pfad).
