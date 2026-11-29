# Studytech — Spezifikation v0.1

Status: Entwurf. Kein Code. Alle rechtlichen Aussagen sind Designannahmen und müssen
durch Datenschutzbeauftragte, Ethikkommissionen und Juristen pro Land bestätigt werden.

> **Zuschnitt:** Dieses Dokument beschreibt den vollen Ausbau. Stakeholder, Portal-Rollen,
> Datenliefer-Matrix und Metronom-Modell stehen in [stakeholders.md](stakeholders.md).
> **Normativ:** [requirements.md](requirements.md) (IDs, Abnahme, Prüfmethode).
> Zugriffsrechte: [access-matrix.md](access-matrix.md). Speichermodell:
> [storage-model.md](storage-model.md).
> Für die erste Studie gilt der reduzierte Zuschnitt aus
> [project-assessment.md](project-assessment.md): observativ, ein Zentrum, kein Blinding,
> kein Notar, keine TTP.

---

## 1. Zweck und Scope

Studytech erfasst patientenberichtete und klinische Daten für interventionelle und
observative Studien — über Smartphone, Tablet oder Browser, mit Papier als gleichwertigem
Fallback.

**Im Scope**

- elektronische CRFs (eCRF) mit Versionierung, Validierung und Audit-Trail
- Patientenerfassung (ePRO/eDiary) über eine installierbare PWA
- zwei Rechtsmodi: Daten an das Prüfzentrum (`site`) oder an den Studien-Pool (`pool`)
- getrennte Identitäts- und Forschungsdaten
- Doppelblind-Unterstützung durch externe Randomisierung
- Export nach ODM (CDISC) und CSV, optional FHIR Questionnaire
- Papier-Brücke: druckbares CRF mit QR-Rückkanal und Transkriptions-Workflow
- Betriebsdokumentation: DSFA-Vorlage, Löschkonzept, Rollen- und Berechtigungsmatrix

**Nicht im Scope (bewusst)**

- eigene Randomisierungs-Engine (wird eingekauft, siehe §8)
- vollständige Ende-zu-Ende-Verschlüsselung der Kernmeldungen (siehe §7.2)
- Diagnose-, Therapie- oder Dosisempfehlungen (MDR-Grenze, siehe §10.6)
- native Apps (App-Store-Reviews pro Land, Versionsfragmentierung)
- Blockchain, verteiltes Ledger, KI-Auswertung
- Abrechnung, Probandenentschädigung, Logistik von Studienmedikation

---

## 2. Papier-Analogie als Abstraktionsraster

Die Spezifikation leitet jede digitale Struktur aus einer Papierpraxis ab. Was keine
Papierentsprechung hat (z. B. Offline-Sync-Konflikte), wird explizit neu geregelt.

| Papier | Digital | Invariante |
|---|---|---|
| Prüfbogen, Seite, Feld | `form_definition` → `item` mit stabiler `item_oid` | Ein Feld ändert nie seine Bedeutung; Änderungen erzeugen eine neue Version |
| Ausgefülltes Formular | `event` mit `form_version` + `item_oid` | Ereignisse werden nie überschrieben |
| Handkorrektur mit Initialen und Datum | neues `event` mit `revises_event_id` | Der alte Wert bleibt lesbar |
| Quellenangabe (Original im Prüfarztordner) | `source`: `app`, `paper`, `site`, `device` | Jeder Wert hat eine dokumentierte Herkunft |
| Monitor-Abgleich (SDV) | `sdv_status` pro Ereignis und Prüfmerkmal | SDV ist ein Status, keine Löschung |
| Query / Rückfrage | `query` mit Status, Antwort, Historie | Jede Query bleibt im Audit-Trail |
| Notfallkuvert | `unblinding_request` außerhalb des Erfassungssystems | Das System kann nicht entblinden |
| Einwilligung auf Papier | versionierte `consent` mit Scope-Bits | Widerruf ist granular und wirkt pro Zweck |
| Studienordner (TMF) | unveränderlicher Export je Studie | Export ist reproduzierbar und gehasht |

**ALCOA+-Bezug:** Attributable (Geräte-/Nutzer-Referenz), Legible (Rendering aus dem
Schema), Contemporaneous (Geräte- und Serverzeit getrennt), Original (Hash-Kette),
Accurate (Validierung + Query), Complete (keine destruktiven Edits), Consistent
(Schema-Version), Enduring (Export), Available (Rollenrechte).

---

## 3. Leitprinzipien

1. **Ein Endpunkt, zwei Rechtsmodi.** Routing ist serverseitig aufgelöste Metainformation,
   kein zweiter Datenpfad.
2. **Identität und Messung sind zwei Systeme.** Kein persistenter Join-Schlüssel außer
   bei der TTP.
3. **Safety schlägt Geheimhaltung.** Was klinisch alarmieren muss, muss der Server im
   Klartext sehen können.
4. **Verblindungsrelevanz ist eine Eigenschaft des Feldes**, nicht des Formulars.
5. **Das Schema ist das Produkt.** Jede neue Studie ist ein Upload, kein Projekt.
6. **Nichts wird gelöscht, alles wird widerrufen — außer per Crypto-Shredding.**
7. **Papier ist kein Legacy, sondern ein Betriebsmodus.**
8. **Governance ist versioniert und hat Eigentümer.**

---

## 4. Rollen und Rechtsverhältnisse

| Rolle | Systemzugriff | Verantwortlichkeit |
|---|---|---|
| Patient / Proband | eigene PWA-Sitzung, eigenes Pseudonym | Einwilligung, Dateneingabe |
| Prüfzentrum (Site) | Site-Konsole, eigene Studienteilnehmer | Art.-9-Verarbeitung im `site`-Modus |
| Sponsor / Studienleitung | Pool-Konsole, Auswertung | Verantwortlicher im `pool`-Modus |
| TTP (Treuhandstelle) | nur Pseudonym-Vermittlung | eigene Rechtsperson, eigener Admin |
| Monitor / CRA | SDV, Queries, keine Identität | Prüfauftrag |
| Statistiker | Exporte, entblindete Analyse | Auswertung |
| Betrieb / Admin | Infrastruktur, keine Fachdaten | Auftragsverarbeiter |

**Grundsatz:** Keine Rolle soll gleichzeitig Identität und Messwerte sehen. Am Zentrum
ist das klinisch nicht durchhaltbar (Papier-Transkription, Recovery-Karte); dort wird es
als Verantwortlichen-Zugriff deklariert und kompensiert (siehe `access-matrix.md` §9).
Ausgenommen bleibt der dokumentierte Notfall —
dokumentierten Notfall (Entblindung) oder mit ausdrücklicher, protokollierter
Freigabe durch zwei Personen.

---

## 5. Architektur

```
                    ┌──────────────────────────┐
   Patient (PWA) ──▶│  Ingestion Gateway       │
   Arzt/Study Nurse │  - Device-Proof prüfen   │
   (Site-Konsole) ─▶│  - Schema validieren     │
                    │  - Route auflösen        │
                    │  - Ereignis signieren    │
                    └───────────┬──────────────┘
                                │
                 ┌──────────────┴───────────────┐
                 │                              │
        ┌────────▼─────────┐          ┌─────────▼──────────┐
        │  Research Core   │          │  Identity Service  │
        │  (Pseudonyme,    │          │  (Name, Kontakt,   │
        │   Ereignisse,    │          │   Einwilligung,    │
        │   Formulare)     │          │   Widerruf)        │
        │  Postgres        │          │  eigene DB, eigener│
        │  Tenant-Scoping  │          │  Admin-Kreis       │
        └───┬───────┬──────┘          └─────────┬──────────┘
            │       │                           │
            │       │                    ┌──────▼───────┐
            │       │                    │  TTP-Broker  │
            │       │                    │  Token-Mapping│
            │       │                    └──────────────┘
            │       │
   ┌────────▼──┐  ┌─▼──────────────┐      ┌─────────────────┐
   │ Site-     │  │ Export/Enklave │      │ IWRS (extern)   │
   │ Inbox     │  │ ODM, CSV, SDTM │      │ Randomisierung, │
   │ Queries   │  │ read-only      │      │ Kit-Nummern     │
   └───────────┘  └────────────────┘      └─────────────────┘
```

### 5.1 Komponenten

| Komponente | Aufgabe | Technik (Vorschlag) |
|---|---|---|
| `ingestion` | ein HTTP-Eingang für App, Site und Papier-Transkription | Rust, Axum |
| `research-core` | Ereignis-Store, Schema-Registry, Queries, Export | Rust, SQLx, PostgreSQL (nur Unix-Socket, kein TCP-Port) |
| `identity` | Identitätsdaten, Einwilligungsversionen, Widerruf | separater Dienst, eigene DB |
| `ttp-broker` | Pseudonymisierung, Vermittlung nur auf berechtigte Anfrage | eigener Dienst, eigener Admin |
| `pwa` | Offline-Erfassung, Geräteschlüssel, Sync | Vanilla JS (ES-Module), Service Worker, WebCrypto — kein npm; WASM-Kern ab Phase 1.5 (ADR 0002) |
| `site-console` | Teilnehmerliste (pseudonym), Queries, SDV, Papier-Transkription | Web |
| `export` | ODM/CSV/SDTM, gehasht, reproduzierbar | Rust CLI + Dienst |
| `escrow` | verwaltet die Auswertungs-Wraps der Patientenschlüssel und den Freigabe-Workflow mit dem Notar | Rust CLI + HSM-Anbindung |

**Deployment:** eine Instanz pro Studie und Jurisdiktion; Tenant-Isolation über
`study_id` in jeder Tabelle plus Row-Level-Security. Kein Multi-Tenant-Shared-Table
ohne RLS.

### 5.2 Ein Ingestion-Endpunkt

```
POST /v1/events
Authorization: Subject-Token (Gerätesignatur) | Site-Token (mTLS/SSO)
Body: { subject_pseudonym, form_version, items[], device_time, client_signature, ... }
```

Der Server:

1. prüft Geräte- oder Sitzungsnachweis,
2. lädt die zum Zeitpunkt gültige `form_version` (Version-Pinning, §9),
3. validiert Typ, Pflichtfeld, Bereich, Skip-Logik,
4. löst das Routing aus `site_policy` auf (`site` | `pool`),
5. signiert den Datensatz mit dem Studien-Schlüssel und vergibt `server_time`,
6. verschlüsselt den Payload mit dem `subject_dek` (AES-256-GCM) und legt den
   `ops`-Wrap an; der `analysis`-Wrap ist in P1 optional und wird ab P3 Pflicht
   (REQ-DAT-07),
7. schreibt das Ereignis append-only,
8. antwortet mit `receipt_id`, `server_time` und ggf. Query-Liste.

**Invariante:** Der Client kennt weder Zielmandant noch Arm. Er kennt nur seinen
Pseudonym-Token und die Formularversion. Ein Routing-Fehler ist damit ein reiner
Serverfehler mit Audit-Eintrag — nicht ein Patient, der an die falsche Stelle schreibt.

---

## 6. Datenmodell (Kern)

Alle Tabellen tragen `study_id`; Zugriff über RLS.

```
form_definition(id, study_id, version, schema_hash, published_at, status)
item(form_definition_id, item_oid, type, label, unit, range, required, visibility_rule)
site(study_id, site_code, country, route_mode, policy_version)
subject(study_id, subject_pseudonym, site_code, enrolled_at, status, protocol_version)
device_key(subject_id, public_key, algorithm, created_at, last_seen_at, revoked_at)
event(id, subject_id, form_definition_id, visit_code, source, entered_by_role,
      revises_event_id, knowledge_time,
      device_time, server_time, receipt_hash, prev_hash, signature, payload_ciphertext)
item_value(event_id, item_oid, value_type, value_num, value_text, value_code,
           source_precedence, superseded_by)
query(id, event_id, item_oid, opened_by, status, message, resolution, closed_at)
sdv(event_id, item_oid, reviewer, reviewed_at, result)
consent_ref(subject_id, consent_version, scope_bits, granted_at, withdrawn_at)  -- nur Status
study_key(key_id, study_id, kind, created_at, status, commitment_sha256)
subject_dek_wrap(subject_id, wrap_type, key_id, ciphertext)  -- wrap_type: ops | analysis
escrow_share(ceremony_id, holder, share_index, threshold, deposited_at)
release_event(id, study_id, scope, requested_by, approved_by, occurred_at, export_sha256)
unblinding_request(id, subject_id, reason, requested_by, approved_by, occurred_at)
export_job(id, study_id, format, schema_version, created_at, sha256, created_by)
```

### 6.1 Invarianten

1. `event` ist unveränderlich; Korrekturen sind neue Ereignisse mit `revises_event_id`.
2. `item_oid` ist innerhalb einer Studie global eindeutig und bedeutungsstabil.
3. Ein `event` referenziert genau eine `form_definition.version`.
4. `server_time` wird ausschließlich serverseitig gesetzt; `device_time` ist Datenfeld.
5. Jede Änderung an `query`, `sdv` und `consent_ref` erzeugt einen Audit-Eintrag.
6. `payload_ciphertext` ist mit dem patientenspezifischen Datenschlüssel verschlüsselt
   (§7.3); Metadaten (Pseudonym, Zeit, Formularversion) bleiben lesbar.
7. Kein Feld enthält Klarnamen. Freitextfelder sind standardmäßig deaktiviert und
   müssen pro Item explizit freigeschaltet werden.
8. **Quellen-Vorrang ist explizit:** Jedes Item hat eine Vorrangregel (z. B. Waage vor
   Patientenangabe). Der Export weist Quelle und Präzedenz aus; `superseded_by` markiert
   überholte Werte, ohne sie zu löschen.
9. **Kenntnisnahme ist ein Ereignis:** Für Safety-Fristen zählt `knowledge_time`
   (menschlich bestätigt), nicht `server_time` oder `device_time`.
10. In der Datenbank existiert kein unverschlüsselter Schlüssel. Schlüssel liegen nur
   als `subject_dek_wrap` vor — und ein Patient hat immer beide Wraps (`ops` und
   `analysis`), sonst ist der Datensatz unbrauchbar und der Insert schlägt fehl.

### 6.2 Identität vs. Forschung

Die Identitätsseite speichert:

- Name, Geburtsjahr, Kontakt (optional), Zentrum
- Einwilligungsdokument, Version, Unterschrift/Zeitstempel
- Widerrufsstatus und -zeitpunkt
- Recovery-Code-Hash (siehe §7.4)

Die Forschungsseite speichert **kein** Feld, das allein oder in Kombination eine
Identifikation erlaubt — außer dem Pseudonym. Die Verknüpfung entsteht ausschließlich
über den TTP-Broker auf berechtigte Anfrage.

---

## 7. Sicherheit und Schlüssel

### 7.1 Bedrohungsmodell (Auszug)

| Angreifer | Ziel | Gegenmaßnahme |
|---|---|---|
| Server-Admin | Messwerte lesen | Verschlüsselung at rest pro Patient, getrennte Rollen, Audit |
| gestohlenes Gerät | Daten und Schlüssel | Geräteschlüssel nicht extrahierbar (`extractable: false`), Bildschirmsperre, Remote-Revoke |
| bösartiges Skript im Bundle | Schlüssel exfiltrieren | strenge CSP, kein Drittanbieter-JS, Subresource Integrity, kein CDN |
| neugieriges Zentrum | Identität + Messwerte | organisatorische Trennung, Exportverbote, Wasserzeichen in Exporten |
| TTP-Insider | Re-Identifikation | Zwei-Personen-Regel, Anfrage-Log, externe Prüfung |
| Papierdiebstahl | Klardaten | QR enthält nur Pseudonym + Hash, keine Diagnosen |

### 7.2 Warum keine durchgängige Client-E2E-Verschlüsselung

Der Fürsprecher hatte recht, dass E2E den stärksten Schutz bietet. Das Red-Team hatte
recht, dass sie die klinische Sicherheit blind macht: Ein diastolischer Wert von 180
oder ein Suizidhinweis im Freitext muss vor dem Batch sichtbar sein.

**Synthese:** Kein E2E für Kernmeldungen. Stattdessen:

- Transport: TLS 1.3, HSTS, strenge CSP, Subresource Integrity, kurze Zertifikatslebensdauer
  (Zertifikats-Pinning ist im Browser nicht implementierbar)
- at rest: Envelope-Verschlüsselung pro Patient (§7.3)
- Zugriff: Rollen + RLS + Audit + Vier-Augen bei Exporten
- optional: ein separater Kanal `sensitive_extra` für Felder, die nur die Enklave
  sehen darf — dann aber ohne Safety-Anspruch

### 7.3 Schlüsselhierarchie: zwei Wraps pro Patient

Wie die Rituale bedient werden (Zeremonie, Rotation, Freigabe, Notfall) steht in
[docs/key-management.md](key-management.md). Hier steht nur die Struktur.

Jeder Patient hat genau einen Datenschlüssel (`subject_dek`, 32 Byte, AES-256). Er
existiert nur im Arbeitsspeicher des Dienstes und wird **zweimal** verpackt gespeichert:

```
KMS Root Key (HSM, nie im App-Prozess)
 ├─ Operations-KEK (pro Studie, online, rotierbar)
 │    └─ Wrap_ops(subject_dek)        ──► Zugriff für Zentrum, Safety, Queries
 │
 └─ Evaluation-KEK "SEK" (pro Studie, offline, beim Notar)
      └─ Wrap_analysis(subject_dek)   ──► erst nach Freigabe am Studienende
                                           └─ entschlüsselt event.payload_ciphertext
```

**Regeln**

1. `event.payload_ciphertext` ist ausschließlich mit `subject_dek` per AES-256-GCM
   verschlüsselt. In der Datenbank liegt kein Klartext und kein unverschlüsselter
   Schlüssel — nur Ciphertext und verpackte Schlüssel.
2. `Wrap_ops` liegt im KMS und ist für die Anwendung erreichbar (Zentrum, Safety,
   Query-Workflow) — jeder Zugriff wird protokolliert.
3. `Wrap_analysis` ist mit dem SEK verpackt. Der SEK ist während der gesamten Studie
   **nicht** im System vorhanden; er liegt als Shamir-Aufteilung beim Notar (§7.6).
   Ohne Freigabe ist keine Auswertung möglich — auch nicht durch Betrieb oder Sponsor.
4. **Crypto-Shredding:** Widerruf oder Löschanspruch → **zuerst Sperre** (neue Zugriffe
   blockiert), dann Prüfung der Aufbewahrungspflichten, erst danach Zerstörung von
   `subject_dek` und Wraps. Die Ciphertexte bleiben liegen, sind aber nicht mehr entschlüsselbar.
5. **Rotation:** Operations-KEK quartalsweise und bei Personalwechsel. Der SEK wird nicht
   rotiert; seine Integrität wird über ein Key-Commitment geprüft (§7.6). Wird eine
   Rotation doch nötig, ist das ein genehmigter Re-Wrap aller Patienten mit Audit.
6. **Backups:** verschlüsselt, Schlüssel getrennt vom Backup; Restore-Test monatlich
automatisch und jährlich als menschliche Übung.
   Ein Backup enthält nie den SEK.

**Konsequenz für die Studiengüte:** Niemand kann während der Laufzeit in die
Auswertungsdaten sehen — auch nicht „nur mal kurz“. Das ist der Zweck der Verwahrung.
Interimsanalysen sind deshalb kein Standard; wo sie regulatorisch nötig sind, brauchen
sie einen eigenen, im Protokoll festgelegten Freigabepfad (§7.6.5).

### 7.4 Geräteschlüssel und Recovery

- Bei der ersten Sitzung erzeugt die PWA ein Signaturschlüsselpaar
  (Ed25519, Fallback ECDSA P-256), `extractable: false`.
- Der öffentliche Schlüssel wird im Zentrum an das Pseudonym gebunden (Vier-Augen).
- **Recovery-Karte:** Das Zentrum druckt einen Code (12 Wörter oder QR), der den
  Geräteschlüssel ersetzt, nicht die Daten entschlüsselt. Aufbewahrung im Prüfarztordner.
- Gerätewechsel: Recovery-Code + Bestätigung durch das Zentrum → neuer `device_key`,
  alter wird `revoked_at` gesetzt. Jeder Wechsel ist ein Audit-Ereignis.
- **Kein Self-Service-Enrollment.** Der QR-Code auf dem Aufklärungsbogen führt zur
  Aktivierung, aber erst nach Freigabe durch das Zentrum.

### 7.5 Signaturen und Zeit

- Jedes Ereignis trägt die Gerätesignatur über den kanonischen Payload.
- Der Server signiert den Empfang (`receipt_hash`) und verkettet `prev_hash`.
- `server_time` ist die Zeit des Servers; optional RFC-3161-Zeitstempel für
  Studien mit hohem Beweisanspruch (Kosten und Anbieter prüfen).
- **Nicht** als „qualifizierter Zeitstempel“ bezeichnen, solange kein qualifizierter
  Anbieter nach eIDAS eingebunden ist.

### 7.6 Notarielle Schlüsselverwahrung

**Zweck:** Die Auswertung der Studiendaten darf erst nach Studienende beginnen. Bis
dahin ist der Auswertungsschlüssel (SEK) nicht im System vorhanden. Er ist organisatorisch
verwahrt und offline rekonstruierbar — nicht kryptografisch unmöglich. Wer drei der fünf
Anteile zusammenträgt, kann entschlüsseln; genau deshalb sind Aufteilung, Custody und
Protokoll die eigentliche Schutzmaßnahme.

#### 7.6.1 Was beim Notar liegt

- Anteile des SEK nach Shamir (Schwelle 3 von 5), ein Anteil pro Organisation, versiegelt
  in getrennten Tresoren, plus ein maschinenlesbares Medium (Smartcard/HSM-Backup).
- Ein **Key-Commitment**: `SHA-256(SEK)`, dokumentiert im Studienprotokoll und im
  Register. Damit ist nach der Freigabe beweisbar, dass der freigegebene Schlüssel
  der bei Studienstart erzeugte ist.
- Das Ceremony-Protokoll mit Datum, Zeugen, Geräten und Seriennummern.

Der Notar erhält **keinen** Zugriff auf Daten, nur auf Schlüsselmaterial. Er ist damit
kein Auftragsverarbeiter im Sinne von Art. 28 DSGVO, sondern Verwahrer; die genaue
rechtliche Einordnung (Verschwiegenheit, Haftung, Herausgabeanspruch) ist mit der
Notarkammer und dem DPO vor der ersten Studie zu klären.

#### 7.6.2 Key Ceremony

Ablauf als druckbare Checkliste: [runbooks/ceremony.md](runbooks/ceremony.md).

1. Erzeugung des SEK im HSM, offline, in einem Raum ohne Netzwerk. Die Anwendung erhält
   nur einen Grant, nie das Schlüsselmaterial.
2. Aufteilung in fünf Anteile, Versiegelung, Seriennummern, Fotos.
3. Verteilung: **ein Anteil pro Organisation** — Notar, Sponsor, Prüfärztin, TTP und
   eine unabhängige Stelle (z. B. Ombudsperson oder Ethikgeschäftsstelle). Fünf Inhaber
   in fünf Organisationen. Kein Inhaber hält zwei Anteile.
4. Commitment berechnen und **unabhängig** verankern (Studienprotokoll und Sponsor-Akte,
   nicht nur im Dashboard).
5. Vernichtung des Klartextschlüssels im HSM, dokumentiert und gefilmt.
6. Übergabe an den Notar mit Lieferschein, Quittung und Eintrag in der Custody-Landkarte.

Ohne drei unabhängige Organisationen ist keine Rekonstruktion möglich — der Notar kann
nicht allein freigeben, der Sponsor auch nicht.

**Gewaltenteilung:** Wer die Anteile hält, prüft nicht die Freigabevoraussetzungen. Diese
Prüfung liegt bei einer anderen Stelle (unabhängiger Monitor, DSMB oder eine zweite
Notarstelle). Sonst ist der Custodian der eigentliche Gatekeeper.

#### 7.6.3 Freigabe am Studienende

Ablauf als druckbares Runbook: [runbooks/release.md](runbooks/release.md).

Voraussetzungen, die die unabhängige Stelle prüft (Checkliste im Protokoll):

- Database Lock bestätigt
- letzte Visite und Monitoring abgeschlossen
- Abschlussanzeige an Ethik/Behörde, soweit erforderlich
- keine offenen Safety-Fälle, die eine Entschlüsselung erfordern

Ablauf:

1. Studienleitung stellt schriftlichen Freigabeantrag; der Antrag erzeugt einen
   `request_hash`.
2. Die Voraussetzungsprüfung erfolgt durch eine **vom Custodian getrennte Stelle**
   (unabhängiger Monitor, DSMB oder zweite Notarstelle); das Ergebnis wird signiert.
3. Sponsor und Prüfarzt erteilen je einen eigenen HSM-Grant, gebunden an den
   `request_hash`. Zwei Grants, zwei Identitäten — der Dienst kann keinen erzeugen.
4. Rekonstruktion des SEK, Verifikation gegen das Commitment.
5. `Wrap_analysis` aller Patienten wird entpackt, der Export wird erzeugt.
6. Analyse beginnt; jede Entschlüsselung ist ein `release_event` mit Zeitpunkt,
   Akteuren und Ergebnis-Hash. Der Grant verfällt nach 60 Minuten.

#### 7.6.4 Technische Durchsetzung

- Der Analyse-Export ist ein eigenes, verschlüsseltes Artefakt. Die Statistik-Umgebung
  hat keinen Zugriff auf die Produktionsdatenbank, nur auf dieses Artefakt.
- Ein Automatismus verweigert den Export, solange kein gültiges `release_event` vorliegt.
- Der Betrieb kann den SEK nicht beschaffen: er liegt nicht im KMS, nicht im Backup,
  nicht in der Anwendung.

#### 7.6.5 Sonderfälle

| Fall | Regel |
|---|---|
| SAE / Safety | Betriebsschlüssel (`Wrap_ops`) genügt; keine Auswertung, keine Entblindung nötig |
| Datenquery / SDV | ebenfalls `Wrap_ops`, protokolliert, ohne Auswertungsbezug |
| Geplante Interimsanalyse (DSMB) | eigener Freigabepfad im Protokoll: Teilfreigabe für ein benanntes Gremium, eigener Schlüssel, eigener Audit |
| Vorzeitiger Abbruch | Freigabe nach denselben Regeln, mit Begründung im `release_event` |
| Widerruf eines Patienten | Crypto-Shredding des `subject_dek` **nach dokumentierter Prüfung der Aufbewahrungspflichten**; der SEK bleibt unberührt |
| Notar fällt aus | Anteile gehen an die Nachfolgekanzlei; ohne 3 von 5 keine Rekonstruktion — deshalb die Verteilung |

#### 7.6.6 Was das nicht leistet

- Ein Notar kann gezwungen oder bestochen werden. Die Aufteilung reduziert das,
  beseitigt es nicht.
- Versiegelte Umschläge sind physisch. Brand, Diebstahl und fehlerhafte Einlagerung
  sind reale Risiken; dafür gibt es die zweite Niederlegung.
- Die Verwahrung ersetzt keine Zweckbindung: Nach der Freigabe ist der Schlüssel da,
  und dann entscheidet die Governance, wer ihn benutzen darf.

#### 7.6.7 Strikte Variante

Wenn eine Studie **keinerlei** Lesezugriff während der Laufzeit erlaubt (reine
Registerstudie), entfällt `Wrap_ops`. Dann sind aber SDV, Queries und klinische
Sicherheitsbewertung technisch unmöglich — das ist eine Protokollentscheidung, keine
Softwareoption, und muss in der DSFA ausdrücklich begründet werden.

---

## 8. Doppelblind

### 8.1 Grundsatz

Das Erfassungssystem ist blind, weil es die Zuordnung nicht besitzt. Randomisierung
und Kit-Verwaltung laufen in einem externen IWRS/IRT.

```
Zentrum ──einschließen──▶ IWRS ──▶ kit_id
                              │
                              └──▶ Studytech speichert nur kit_id, nie arm
```

### 8.2 Regeln

1. `subject.arm` existiert nicht. Es gibt `kit_id` und `randomization_ref`.
2. Die PWA zeigt keine Zuordnung, keine Kit-Bedeutung, keine Dosis.
3. Entblindung ist ein klinischer Prozess außerhalb der Software (Hotline, Apotheke,
   Notfallkuvert). Studytech protokolliert nur das Ereignis (`unblinding_request`).
4. Jede Entblindung verlangt `requested_by` + `approved_by` und einen Grundcode.
5. Der Monitor sieht Entblendungen, aber keine Identität.

### 8.3 Leckflächen, die Software nicht schließt

Verblindung leckt über Visit-Intervalle, Begleitmedikation, Freitext und Nebenwirkungen.
Deshalb:

- `visibility_rule` pro Item: blind-relevante Felder sind für bewertende Rollen
  ausgeblendet, bis die Datenbank gesperrt ist.
- Freitext ist default aus; wo er nötig ist, wird er als „blind-relevant“ markiert
  und für Prüfer erst nach Database Lock sichtbar.
- Unterschiedliche Visit-Pläne werden im Schema dokumentiert, damit das Monitoring
  sie prüfen kann — nicht versteckt.

---

## 9. Schema, Versionierung, Amendments

### 9.1 Kanonisches Schema

Intern: ein JSON-Schema-Derivat mit `item_oid`, Typ, Einheit, Wertebereich,
Sichtbarkeitsregel, `safety_critical: bool`, `blind_relevant: bool`.

Export:

- **ODM 1.3** als primäres Austauschformat (Statistik, EDC-Import)
- **FHIR Questionnaire / QuestionnaireResponse** für Rendering und Interoperabilität
- **CSV** für Ad-hoc-Auswertung, mit `schema_version` und `sha256`

Mappings werden getestet: Ein Roundtrip-Test meldet verlorene Felder als Fehler,
nicht als Warnung.

### 9.2 Version-Pinning

- Beim Einschluss wird dem Patienten eine `protocol_version` zugewiesen.
- Die PWA lädt die dazu passende `form_definition.version`.
- Ein Amendment erzeugt eine neue Version und eine Migrationsregel pro Item:
  `carry_over`, `reask`, `retire`.
- Offene Offline-Entwürfe einer alten Version werden beim Sync **nicht** still
  umgeschrieben, sondern in eine Amendment-Queue gelegt und vom Zentrum entschieden.

### 9.3 Validierung

| Ebene | Prüfung | Verhalten |
|---|---|---|
| Client | Typ, Pflichtfeld, Bereich | sofortige Rückmeldung, blockiert Submit |
| Server | identisch plus Skip-Logik und Cross-Field | ablehnen mit `validation_error` |
| Asynchron | Plausibilität (Ausreißer, zeitliche Muster) | Query, kein Blockieren |
| Export | Schema-Konformität, verlustfreies Mapping | Job schlägt fehl statt still zu verlieren |

Offline-Fehler dürfen keine „Fehlerwand“ erzeugen: Die PWA speichert lokal, markiert
fehlerhafte Items und erlaubt das Nachreichen in einer geführten Liste.

---

## 10. DSGVO und Governance

### 10.1 Rechtsgrundlagen (zu bestätigen)

- Art. 9 Abs. 2 lit. a DSGVO (ausdrückliche Einwilligung) für die meisten Studien
- Art. 9 Abs. 2 lit. j DSGVO i. V. m. § 27 BDSG für Forschungsvorhaben, wenn die
  Voraussetzungen erfüllt sind (Interessenabwägung, Garantien, Zweckbindung)
- Landesrecht (z. B. Heilberufe- und Krankenhausgesetze) prüfen

**Designfolge:** Die Rechtsgrundlage ist ein Feld am Projekt, nicht eine Annahme im Code.
`consent.scope_bits` bildet Zwecke ab, damit ein Widerruf granular wirken kann.

### 10.2 Einwilligungs-Matrix

| Scope | Bedeutung | Widerrufbar | Folge des Widerrufs |
|---|---|---|---|
| `core` | Teilnahme an der Hauptstudie | ja | Daten gesperrt; Crypto-Shredding erst nach Prüfung der Archivierungspflichten |
| `site_route` | Daten an das Zentrum | ja | Routing-Wechsel nur mit Zentrum |
| `pool_route` | Daten an den Pool | ja | zukünftige Ereignisse gesperrt |
| `optional_bio` | Bioproben | ja | Probenvernichtung |
| `recontact` | Kontakt für Folgestudien | ja | Kontaktfeld gelöscht |
| `safety_contact` | Erreichbarkeit für Safety | **ja, jederzeit** (Art. 7 Abs. 3) | Safety-Follow-up stützt sich auf eine andere Grundlage (rechtliche Pflicht oder lebenswichtige Interessen), nicht auf eine unbefristete Einwilligung |

### 10.3 Löschen vs. Aufbewahren

Append-only und Art. 17 sind Gegner. Auflösung:

1. **Identitätsseite:** Löschung ist echt und sofort möglich (Name, Kontakt, Dokumente).
2. **Forschungsseite:** Aufbewahrung nach Art. 89 Abs. 1 DSGVO mit Garantien;
   Pseudonymisierung plus Crypto-Shredding, wenn keine Aufbewahrungspflicht greift.
3. **Löschkonzept** dokumentiert pro Feld: Frist, Rechtsgrund, Verantwortlicher.
4. **Widerruf ≠ Rückwirkung:** Bereits ausgewertete Daten können in aggregierter Form
   bestehen bleiben, wenn dies vorab erklärt und genehmigt ist.

### 10.4 DSFA / DPIA

Die DSFA ist Teil des Repos (`docs/dpia/`), nicht ein PDF im Ordner:

- Verarbeitungsbeschreibung, Datenkategorien, Empfänger
- Risikomatrix (Eintrittswahrscheinlichkeit × Schwere) pro Bedrohung aus §7.1
- TOMs mit Verweis auf konkrete Implementierung
- Restrisiko und Freigabe durch DPO

### 10.5 TTP-Anforderungen

- eigene Rechtsperson oder klar abgegrenzte Organisationseinheit
- eigene Administratoren, kein gemeinsamer Root mit dem Betreiber
- Anfrage-Log, Zwei-Personen-Regel, regelmäßige externe Prüfung
- Notfallprozess mit definierter Maximalzeit (z. B. 30 Minuten, 24/7)
- Vertrag mit Auftragsverarbeitung und Weisungsbindung

**Wichtig:** Pseudonymisierte Daten bleiben personenbezogen. Die TTP ist damit kein
neutraler Vermittler, sondern Verantwortlicher oder Auftragsverarbeiter mit eigener
DSFA-Pflicht. Die Architektur verschiebt das Risiko, sie löst es nicht.

### 10.6 MDR-Einordnung

Arbeitshypothese: reine Datenerfassung und -anzeige ohne Interpretation ist **kein**
Medizinprodukt. Sobald das System Scores berechnet, Schwellen interpretiert, Alarme
auslöst oder Therapieempfehlungen ableitet, kippt die Einordnung.

**Designregel:** Rohwerte und Verläufe ja, Interpretation nein. Jede geplante
„kleine“ Zusatzfunktion wird gegen diese Regel geprüft und im MDR-Memo dokumentiert.

**Aber:** Kein MDR-Produkt heißt nicht kein Qualitätssystem. Wer Studiendaten erzeugt,
braucht ein validiertes System nach ICH E6 und Annex 11 (ggf. 21 CFR Part 11):
Anforderungs-Traceability, Risikoakte, IQ/OQ/PQ, SOPs, Change Control, Training.
Das ist ein eigener Aufwand und der häufigste Grund, warum eine Ethikkommission
eine Software ablehnt.

### 10.7 Validierung und QMS

Validierung ist kein Zertifikat, sondern ein Ordner, den ein Prüfer lesen kann:

| Artefakt | Inhalt | Ab wann |
|---|---|---|
| Anforderungskatalog | jede Funktion mit ID und Akzeptanzkriterium | Tag 1 |
| Risikoakte | Fehlermodi, Eintrittswahrscheinlichkeit, Gegenmaßnahme | Tag 1 |
| Testevidenz | Testfall → Ergebnis → Abweichung | pro Release |
| Change Control | jede Änderung mit Auswirkungsanalyse | ab erster Studie |
| SOPs | Betrieb, Incident, Backup/Restore, Amendment | vor Produktivbetrieb |
| Training | wer wurde worauf geschult | vor Produktivbetrieb |

Der Aufwand ist unabhängig davon, ob das System ein Medizinprodukt ist. Ein externer
Prüfer muss in der Lage sein, den Ordner ohne Erklärung zu verstehen.

### 10.8 Notar, Aufsicht und Freigabeordnung

- Die Schlüsselverwahrung (§7.6) wird im Studienprotokoll und in der DSFA beschrieben,
  inklusive Aufteilungsmodell, Aufbewahrungsort und Freigabekriterien.
- Der Notar wird vor Studienstart benannt; ein Wechsel während der Laufzeit braucht
  ein dokumentiertes Übergabeverfahren mit Quittung und erneuter Versiegelung.
- Die Freigabe ist ein Vier-Augen-Vorgang mit schriftlichem Antrag, Prüfliste und
  `release_event`. Der Vorgang ist Teil des Trial Master File.
- Das Key-Commitment (`SHA-256(SEK)`) steht im Protokoll, damit die Freigabe
  überprüfbar ist.
- Interimsanalysen sind nur über den im Protokoll definierten Sonderpfad zulässig
  (§7.6.5). Ein „kurzer Blick“ ist ausgeschlossen — technisch, nicht nur disziplinarisch.

---

## 11. Papier-Brücke

### 11.1 Druckbares CRF

- Aus demselben Schema gerendert, mit `form_version` und `item_oid` im Klartext.
- QR pro Abschnitt enthält: `study_id`, `site_code`, `subject_pseudonym`,
  `form_version`, `section_hash`. **Keine** Diagnosen, kein Name, kein Geburtsdatum.
- Papier ist damit kein Schatten-System, sondern eine Quelle mit dokumentierter Herkunft.

### 11.2 Transkription

Die Site-Konsole hat einen Modus „Papier erfassen“:

- Quelle wird `paper`, `entered_by` und `transcribed_at` werden gesetzt.
- Optional Doppelerfassung bei kritischen Items; Abweichung erzeugt eine Query.
- Der Audit-Trail behauptet nie „vom Patienten erfasst“, wenn jemand abgetippt hat.

### 11.3 Hybrid-Betrieb

Ein Zentrum kann dauerhaft Papier nutzen, ohne ausgeschlossen zu sein. Die Auswertung
sieht `source` und kann Papierdaten stratifizieren, statt sie stillschweigend zu mischen.

---

## 12. Datenqualität und Monitoring

| Werkzeug | Zweck |
|---|---|
| Query-Workflow | Rückfrage zu einem Item, mit Status und Historie |
| SDV | stichprobenartiger Quellenabgleich, Ergebnis pro Item |
| Vollständigkeitsbericht | fehlende Visiten pro Patient und Zentrum |
| Zeit-Plausibilität | `device_time` vs. `server_time` vs. Visitenplan |
| Duplikaterkennung | gleiches Formular, gleiche Visite, mehrere Geräte |
| Export-Audit | wer hat wann welche Daten exportiert |

**Grundsatz:** Kein stilles Korrigieren. Jede Bereinigung ist ein Ereignis mit Akteur.

---

## 13. Roadmap

### Phase 0 — Fundament (4–6 Wochen)

- kanonisches Schema + Validierung + Versionierung
- Event-Store mit Hash-Kette, `server_time`, Audit
- PWA mit einem Formular, Offline-Queue, Geräteschlüssel
- Pseudonym-Issuance, Recovery-Karte
- Arztweg, Site-Konsole minimal (Liste, Query)
- ODM-Export + Roundtrip-Test

**Erfolgskriterium:** Eine echte Studie mit 20 Patienten und einem Zentrum kann
vollständig digital laufen, Papier als Fallback inklusive.

### Phase 1 — Trennung und Recht (4–6 Wochen)

- Identity-Service getrennt, TTP-Broker (auch als organisatorischer Stub)
- Envelope-Verschlüsselung pro Patient, zwei Wraps (`ops`, `analysis`), Crypto-Shredding
- Envelope-Verschlüsselung mit **einem** Wrap (`ops`); `analysis`-Wrap folgt in P3
- Rollen/RLS, Export-Audit, DSFA-Entwurf
- eConsent mit Versionen und Scope-Bits

### Phase 2 — Pool und Papier (4–6 Wochen)

- Poolweg, Tenant-Scoping, Sponsor-Konsole
- Papier-CRF-Rendering mit QR, Transkriptions-Workflow, Doppelerfassung
- Query- und SDV-Oberflächen vollständig
- FHIR-Mapping (Renderpfad), ODM bleibt kanonisch

### Phase 3 — Blind und Skalierung (offen)

- IWRS-Integration (Kit-Nummern, Entblindungsevents)
- Multi-Site-Policies, Länderkonfiguration
- Analyse-Enklave, Export-Pipeline und Probe-Freigabe mit dem Notar
- Penetrationstest, ISO-27001-Vorbereitung, Betriebshandbuch

**Bewusst später:** qualifizierte Zeitstempel, zusätzliche Sprachen, Patienten-App
im Store, Integration in Krankenhausinformationssysteme.

---

## 14. Betrieb

- **Hosting:** EU, ein Mandant pro Studie, getrennte Datenbanken für Identität und Forschung
- **Backup:** täglich, verschlüsselt, Restore-Test monatlich automatisch und jährlich
  menschlich; enthält nie den SEK
- **Rotation:** additiv und automatisch (quartalsweise), kein Zeiger-Rollback —
  anhalten, beide Versionen behalten, Canary prüfen (siehe [key-management.md](key-management.md))
- **Ampel:** speist sich aus signierten HSM-Logs, Wrap-Zählung, Canary und Custody,
  nicht aus dem Job-Status
- **Schlüsselzeremonie:** einmal pro Studie, offline, mit Zeugenprotokoll; Wiederholung
  nur bei genehmigter Rotation oder Custodian-Wechsel
- **Custody-Landkarte:** fünf Inhaber, Orte, Siegelnummern, Nachfolger, jährliche
  Sichtprüfung
- **Notar:** benannter Verwahrer, Quittung, jährliche Bestandsbestätigung, Nachfolgeregelung
- **Freigabe-Runbook:** Antrag, Prüfliste, zwei HSM-Grants, Commitment-Prüfung,
  Export-Hash — einmal jährlich als Trockenlauf geübt
- **Disaster Recovery:** monatlicher automatischer Restore plus Canary-Entschlüsselung
  über den echten Escrow-Pfad; jährlich eine menschliche Übung und ein absichtlich
  fehlschlagender Test
- **Monitoring:** Verfügbarkeit, Sync-Rückstand, fehlgeschlagene Validierungen, Exporte,
  abgelehnte Entschlüsselungsversuche
- **Incident-Response:** 72-Stunden-Meldepfad (Art. 33), Kontaktliste, Übungsplan,
  eigener Pfad für Schlüsselverlust
- **Updates:** PWA versioniert, Service Worker mit kontrolliertem Rollout,
  Schema-Änderungen nur über Amendments
- **Zugriffsentzug:** bei Personalwechsel sofort, mit Audit und Rotation des Operations-KEK

---

## 15. Risiken

| Risiko | Wirkung | Gegenmaßnahme | Restrisiko |
|---|---|---|---|
| Geräteverlust ohne Recovery | Datenverlust, Safety-Lücke | Recovery-Karte, Zentrum-Freigabe | mittel |
| Falsches Routing | Daten beim falschen Verantwortlichen | ein Endpunkt, Server-Routing, Policy-Test | niedrig |
| TTP kompromittiert | Re-Identifikation | Rechtstrennung, Zwei-Personen-Regel | mittel |
| Freitext entblindet | Bias | default aus, Sichtbarkeitsregeln | mittel |
| Amendment mitten in Offline-Phase | falsche Version | Pinning, Amendment-Queue | niedrig |
| Append-only vs. Löschrecht | Rechtsverstoß | Crypto-Shredding, Konzept | niedrig |
| MDR-Kippe durch Feature | Zulassungspflicht | Purpose-Limitation, Review-Gate | mittel |
| Ethik pro Land | Verzögerung | Vorlagen, frühe Einbindung | hoch |
| Notar fällt aus oder verweigert | Analyse blockiert | Nachfolgekanzlei, 3-von-5-Aufteilung, jährliche Bestätigung | mittel |
| Verlust von Schlüsselanteilen | Sekundärdaten unlesbar | fünf Anteile, zwei Niederlegungen, Commitment zur Prüfung | niedrig |
| Freigabe zu spät | Auswertung verzögert | Runbook, Trockenlauf, Fristen im Protokoll | mittel |

---

## 16. Offene Entscheidungen

1. **TTP:** eigene Organisationseinheit, externer Treuhänder oder Berufsgeheimnisträger?
2. **Rechtsgrundlage:** Einwilligung, § 27 BDSG oder Mischmodell — pro Land?
3. **Hosting:** eigener Server, EU-Cloud oder Klinik-Rechenzentrum?
4. **Stack:** Rust/Axum + PostgreSQL (Vorschlag) oder Anschluss an bestehendes EDC?
5. **Zeitstempel:** reicht Serverzeit, oder braucht die erste Studie eIDAS?
6. **Enrollment:** ausschließlich im Zentrum, oder auch dezentral mit Videovisite?
7. **Sprache:** Deutsch-first mit i18n-Gerüst, oder sofort mehrsprachig?
8. **Papierquote:** Wie viele Zentren dürfen dauerhaft hybrid bleiben?
9. **Notar:** welche Kanzlei, welche Aufteilung (3 von 5 oder alle Anteile beim Notar),
   und wer sind die benannten Empfänger bei der Freigabe?
10. **Strikte Variante:** Soll es Studien ohne Operations-Wrap geben (kein Lesezugriff
    während der Laufzeit) — und wenn ja, wie wird dann Safety abgedeckt?
11. **Interimsanalysen:** sind sie in der ersten Studie geplant, und wenn ja, mit
    welchem separaten Freigabepfad?

---

## 17. Abnahme

Die verbindliche Abnahme steht in [requirements.md](requirements.md) §17 (Phase 1) und
§18 (Zielstufe). Dieses Dokument liefert nur die technischen Nachweise, die dort
gefordert werden:

**Phase P1**

- [ ] Studie mit **einem** Zentrum, 10 Patienten, 4 Wochen ohne Datenverlust
- [ ] Jedes Ereignis bis zur Quelle zurückverfolgbar (`source`, Akteur, Zeit)
- [ ] Widerruf innerhalb von 24 Stunden gesperrt; Shredding nach Prüfung
- [ ] Simulierter Server-Leak liefert keine lesbaren Messwerte
- [ ] Ein Geräteverlust ist über die Recovery-Karte reparierbar
- [ ] Ein Amendment erzeugt keine stillen Fehlzuordnungen
- [ ] ODM-Export reproduzierbar und hash-stabil
- [ ] Quartalsrotation ohne menschlichen Eingriff, Canary danach lesbar
- [ ] Abgebrochener Re-Wrap hinterlässt lesbaren Zwischenzustand
- [ ] Absichtlich fehlschlagender Restore-Test löst Alarm aus
- [ ] DSFA, Löschkonzept und MDR-Memo liegen versioniert vor

**Zielstufe P3**

- [ ] Ohne `release_event` liefert der Exportdienst nichts
- [ ] SEK ist während der Laufzeit in keinem System, Backup oder Log auffindbar
- [ ] Custody-Landkarte vollständig (5 Inhaber, 5 Organisationen, Nachfolger)
- [ ] Freigabe an `request_hash` gebunden; veränderter Antrag macht Grants ungültig
- [ ] Key-Commitment stimmt nach Rekonstruktion
