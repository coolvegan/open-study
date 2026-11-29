# Studytech — Anforderungsspezifikation

| Feld | Inhalt |
|---|---|
| Dokument-ID | ST-REQ |
| Version | 1.0 |
| Status | **normativ** |
| Datum | 2026-11-29 |
| Eigentümer | Technische Leitung (siehe `roles.md`) |
| Review | ausstehend: Fach-Mitverantwortlicher, DPO |
| Ersetzt | keine; ergänzt `spec.md` |

**Verhältnis zu den anderen Dokumenten:** `spec.md` bleibt Design- und Begründungsdokument.
**Dieses Dokument ist normativ.** Bei Widerspruch gilt ST-REQ. Jede Anforderung hat eine
ID, ein Abnahmekriterium und eine Prüfmethode; ohne diese drei ist sie keine Anforderung,
sondern ein Wunsch.

---

## 0. Konventionen

### 0.1 Normative Sprache

- **MUSS** — verbindlich, Abweichung ist ein Fehler.
- **SOLLTE** — verbindlich, Abweichung braucht eine dokumentierte Begründung.
- **KANN** — optional, ohne Begründung zulässig.

### 0.2 Phasen

| Kürzel | Bedeutung |
|---|---|
| **P1** | Phase 1: observativ, ein Zentrum, kein Blinding, kein Notar, keine TTP |
| **P2** | mehrere Zentren, Poolweg, Papier im Regelbetrieb |
| **P3** | Blinding, Notar/SEK, Threshold-Krypto, Analyse-Enklave |

### 0.3 Priorität

**M** = Muss für die jeweilige Phase · **S** = Sollte · **C** = Kann.

### 0.4 Prüfmethode

**T** = Test (automatisiert oder protokolliert) · **I** = Inspektion (Dokument, Code,
Konfiguration) · **A** = Analyse (Berechnung, Bedrohungsmodell) · **D** = Demonstration
(manuell, mit Protokoll).

### 0.5 Test-IDs

`T-<DOMAIN>-<nn>` entspricht `REQ-<DOMAIN>-<nn>`. Jede Anforderung mit Prüfmethode **T**
braucht mindestens einen Test mit dieser ID in CI.

### 0.6 Offene Anforderungen

Mit **TBD** markierte Anforderungen sind nicht abnehmbar. Jede TBD hat einen Eigentümer
und ein Datum in Abschnitt 14.

### 0.7 Änderungsverfahren

Jede Änderung an ST-REQ ist ein eigener Commit mit: geänderte IDs, Grund, Auswirkung auf
Tests, Reviewer. Anforderungen werden nie gelöscht, nur als `zurückgezogen` markiert.

---

## 1. Scope

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-SCOPE-01 | Das System MUSS patientenberichtete und klinische Daten für observative Studien erfassen, speichern, exportieren und archivieren. | P1 | M | Ein vollständiger Studienlauf mit 10 Patienten ist ohne Medienbruch möglich. | D |
| REQ-SCOPE-02 | Das System DARF in P1 **keine** Randomisierung, kein Blinding, keinen Notar, keine TTP und keinen Poolweg enthalten. | P1 | M | Kein Code-Pfad, kein Feld und keine Oberfläche bietet diese Funktionen an. | I |
| REQ-SCOPE-03 | Das System DARF keine Diagnose, Therapieempfehlung, Dosisberechnung oder Interpretation von Werten liefern. | P1–P3 | M | Oberfläche zeigt ausschließlich Rohwerte, Verläufe und Vollständigkeit. | I |
| REQ-SCOPE-04 | Das System MUSS seine Zweckbestimmung in einer versionierten Datei dokumentieren (MDR-Memo). | P1 | M | Memo liegt vor, ist datiert und vom Fach-Mitverantwortlichen gegengezeichnet. | I |

---

## 2. Rollen und Zugriff

Grundlage: `access-matrix.md`. Bei Widerspruch gilt die Matrix.

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-ACC-01 | Das System MUSS genau drei interaktive Rollen in P1 anbieten: Patient, Study Nurse, Prüfarzt. | P1 | M | Rollenmatrix und Login-Flows enthalten keine vierte interaktive Rolle. | I |
| REQ-ACC-02 | Das System MUSS jede Anfrage mit Rolle **und** Zweck autorisieren; eine Rolle allein genügt nicht. | P1 | M | Token mit `purpose=analysis` auf Nurse-Rolle wird abgelehnt (`403`). | T |
| REQ-ACC-03 | Das System MUSS default-deny anwenden: nicht ausdrücklich erlaubte Zugriffe liefern `403`. | P1 | M | Unbekannte Kombination aus Rolle, Zweck und Datenklasse wird abgelehnt. | T |
| REQ-ACC-04 | Das System MUSS fremde Subjekte mit `404` beantworten, nicht mit `403`, um Existenz nicht zu offenbaren. | P1 | M | Patient ruft fremdes Pseudonym ab → `404`. | T |
| REQ-ACC-05 | Das System MUSS Direkt-Identifikatoren ausschließlich in der Identitäts-DB speichern; die Forschungs-DB enthält keine Spalte dafür. | P1 | M | Schema-Inspektion: keine Namens-, Kontakt- oder Adressspalte in Forschungstabellen. | I |
| REQ-ACC-06 | Das System MUSS den System-Admin von Fachdaten ausschließen, auch von entschlüsselten Payloads. | P1 | M | Admin-Session erhält nur Ciphertext bzw. `permission denied`. | T |
| REQ-ACC-07 | Das System MUSS jede Lese-, Schreib- und Ablehnungsentscheidung auditieren. | P1 | M | Audit enthält Akteur, Rolle, Zweck, Objekt, Zeit, Ergebnis. | T |
| REQ-ACC-08 | Das System SOLLTE bei Mehrfachrollen (PI = Sponsor) getrennte Sitzungen erzwingen und Rollenwechsel re-authentifizieren. | P2 | S | Rollenwechsel verlangt Re-Auth; Audit zeigt die aktive Rolle. | T |

---

## 3. Einschluss und Pseudonym

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-ENR-01 | Das System MUSS ein Pseudonym pro Studienteilnehmer erzeugen, das keine Rückschlüsse auf Identität erlaubt. | P1 | M | Pseudonym ist zufällig, studienspezifisch gesalzen, nicht aus Initialen oder Geburtsdatum ableitbar. | A |
| REQ-ENR-02 | Das System DARF **kein** Self-Service-Enrollment zulassen; die Freigabe MUSS durch das Zentrum erfolgen. | P1 | M | Aktivierung ohne Zentrumsfreigabe ist technisch unmöglich. | T |
| REQ-ENR-03 | Das System MUSS eine Recovery-Karte mit Einmalcode ausgeben, die den Geräteschlüssel ersetzt, aber keine Daten entschlüsselt. | P1 | M | Geräteverlust ist mit Karte und Zentrumsfreigabe innerhalb eines Arbeitstags reparierbar. | D |
| REQ-ENR-04 | Das System MUSS jeden Gerätewechsel als Audit-Ereignis mit Vier-Augen-Freigabe protokollieren. | P1 | M | Alter `device_key` wird `revoked_at` gesetzt; Ereignis im Audit. | T |
| REQ-ENR-05 | Das System MUSS den Geräteschlüssel als nicht-extrahierbaren WebCrypto-Schlüssel erzeugen. | P1 | M | `extractable=false`; Exportversuch schlägt fehl. | T |
| REQ-ENR-06 | Das System SOLLTE den Einschluss statusbehaftet führen (`screening`, `enrolled`, `completed`, `withdrawn`). | P1 | S | Statusübergänge sind definiert und auditierbar. | I |

---

## 4. Einwilligung

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-CON-01 | Das System MUSS Einwilligungen versioniert speichern (Dokumentversion, Zeitpunkt, Scope-Bits, Nachweis). | P1 | M | Jede Einwilligung ist einer Dokumentversion zuordenbar. | T |
| REQ-CON-02 | Das System MUSS Zwecke als Scope-Bits abbilden, mindestens `core`, `recontact`, `optional_bio`. | P1 | M | Widerruf eines Scopes lässt die übrigen unberührt. | T |
| REQ-CON-03 | Das System MUSS Widerruf jederzeit ermöglichen (Art. 7 Abs. 3) ohne Begründung. | P1 | M | Widerruf ist in der PWA ohne Rückfrage möglich. | T |
| REQ-CON-04 | Das System DARF Safety-Follow-up **nicht** auf eine unbefristete Einwilligung stützen; es MUSS eine andere Rechtsgrundlage dokumentiert sein. | P1 | M | Rechtsmatrix nennt für Safety eine eigene Grundlage. | I |
| REQ-CON-05 | Das System MUSS den Einwilligungstext versioniert und in der geprüften Sprache ausliefern. | P1 | M | Textversion ist mit der gespeicherten Einwilligung verknüpft. | I |
| REQ-CON-06 | Das System MUSS den Widerruf innerhalb von 24 Stunden technisch wirksam machen (Sperre), die Löschung erst nach Prüfung der Aufbewahrungspflichten. | P1 | M | Nach Widerruf sind neue Zugriffe gesperrt; Shredding ist ein eigener, protokollierter Schritt. | T |

---

## 5. Erfassung durch Patienten

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-CAP-01 | Das System MUSS eine installierbare PWA ohne App-Store bereitstellen. | P1 | M | Installation auf Android und iOS möglich; Offline-Start funktioniert. | D |
| REQ-CAP-02 | Das System MUSS Eingaben offline zwischenspeichern und bei Verbindung synchronisieren. | P1 | M | 20 Einträge offline, danach Sync ohne Verlust. | T |
| REQ-CAP-03 | Das System MUSS bei jeder Erfassung `device_time` und `server_time` getrennt speichern. | P1 | M | Beide Felder sind im Datensatz vorhanden und unterscheidbar. | T |
| REQ-CAP-04 | Das System MUSS Eingaben lokal validieren (Typ, Pflichtfeld, Bereich) und fehlerhafte Werte vor dem Submit markieren. | P1 | M | Fehlerhafte Eingabe blockiert den Submit mit klarer Meldung. | T |
| REQ-CAP-05 | Das System DARF dem Patienten keine Auswertung, Trends, Scores oder Kausalaussagen zeigen. | P1 | M | Oberfläche zeigt nur erfasste Werte und Korrekturhinweise. | I |
| REQ-CAP-06 | Das System MUSS Korrekturen als neues Ereignis mit Verweis auf das alte darstellen, nie als stillen Überschreibvorgang. | P1 | M | UI zeigt „geändert am …“; Historie bleibt lesbar. | T |
| REQ-CAP-07 | Das System SOLLTE die PWA ohne Drittanbieter-Skripte, ohne CDN und ohne Analytics ausliefern. | P1 | S | CSP blockiert externe Skripte; Netzwerk-Log zeigt keine Fremdrequests. | T |
| REQ-CAP-08 | Das System MUSS die PWA mit einer Content-Security-Policy ausliefern, die `unsafe-inline` und Fremd-Origins ausschließt. | P1 | M | CSP-Header geprüft; Verstoß wird im Test erkannt. | T |

---

## 6. Erfassung durch das Zentrum

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-VIS-01 | Das System MUSS Visiten mit definierten Fenstern und Pflichtfeldern abbilden. | P1 | M | Visitenplan ist konfigurierbar; fehlende Pflichtfelder werden angezeigt. | T |
| REQ-VIS-02 | Das System MUSS jede Formulardefinition versionieren und pro Patient pinnen. | P1 | M | Ein Amendment erzeugt eine neue Version; alte Antworten bleiben zugeordnet. | T |
| REQ-VIS-03 | Das System MUSS einen Quellen-Vorrang pro Item erzwingen und `superseded_by` setzen statt zu überschreiben. | P1 | M | Drei widersprüchliche Quellen erzeugen einen eindeutigen gültigen Wert. | T |
| REQ-VIS-04 | Das System MUSS beim Sync offene Entwürfe einer alten Formularversion in eine Amendment-Queue legen statt still umzuschreiben. | P1 | M | Alter Entwurf wird nicht automatisch migriert. | T |
| REQ-VIS-05 | Das System SOLLTE eine Site-Konsole mit Teilnehmerliste, Fälligkeiten und Vollständigkeit anbieten. | P1 | S | Liste zeigt pro Patient offene Visiten und fehlende Felder. | D |

---

## 7. Papier-Brücke

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-PAP-01 | Das System MUSS ein druckbares CRF aus derselben Formulardefinition erzeugen. | P1 | M | Druck und Bildschirm zeigen identische Items und Version. | D |
| REQ-PAP-02 | Das System MUSS Papier-Transkriptionen als eigene Quelle (`paper`, `entered_by`, `transcribed_at`) kennzeichnen. | P1 | M | Datensatz unterscheidet klar zwischen App- und Papierherkunft. | T |
| REQ-PAP-03 | Das System MUSS bei safety-kritischen Items eine Doppelerfassung oder eine Prüfregel vorsehen; Abweichung erzeugt eine Query. | P1 | M | Abweichende Zweiterfassung erzeugt Query, keine stille Korrektur. | T |
| REQ-PAP-04 | Der QR-Code auf dem Papier DARF keine Diagnosen, keinen Namen und kein Geburtsdatum enthalten. | P1 | M | QR enthält nur Studien-ID, Zentrum, Pseudonym, Formularversion, Hash. | I |

---

## 8. Query und SDV

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-QRY-01 | Das System MUSS Queries mit Status, Historie und Antwortmöglichkeit führen. | P1 | M | Query ist öffnen, beantworten und schließen; Historie bleibt erhalten. | T |
| REQ-QRY-02 | Das System MUSS SDV-Ergebnisse pro Item speichern, ohne Quelldaten zu verändern. | P1 | M | SDV-Status ist unabhängig vom Messwert. | T |
| REQ-QRY-03 | Das System MUSS einen befristeten Monitor-Zugang als Capability bereitstellen, ohne Konto und ohne Export. | P1 | M | Link läuft ab (`401`), Download und Druck sind gesperrt. | T |
| REQ-QRY-04 | Das System MUSS jede Monitor-Ansicht auditieren und ein Review innerhalb von fünf Tagen ermöglichen. | P1 | M | Zugriffsprotokoll ist exportierbar und vollständig. | T |
| REQ-QRY-05 | Das System SOLLTE einen Vollständigkeitsbericht pro Patient und Zentrum liefern. | P1 | S | Bericht nennt fehlende Visiten und Felder. | D |

---

## 9. Safety

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-SAF-01 | Das System MUSS `knowledge_time` als menschlich bestätigten Zeitstempel führen, getrennt von Geräte- und Serverzeit. | P1 | M | Nur PI/Nurse kann ihn setzen; Patient nicht. | T |
| REQ-SAF-02 | Das System MUSS safety-kritische Items markieren und im Export gesondert kennzeichnen. | P1 | M | Kennzeichnung ist im Schema und im Export sichtbar. | T |
| REQ-SAF-03 | Das System MUSS einen dokumentierten Eskalationsweg für Safety-Funde bereitstellen (Runbook, Kontaktliste). | P1 | M | Runbook liegt vor; Trockenlauf mit fünf fiktiven Fällen protokolliert. | D |
| REQ-SAF-04 | Das System DARF keine automatische klinische Bewertung oder Schwelleninterpretation vornehmen. | P1 | M | Keine Ampel, kein Score, kein Alarm mit Handlungsempfehlung. | I |

---

## 10. Datenmodell und Provenienz

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-DAT-01 | Ereignisse MÜSSEN unveränderlich sein; Korrekturen sind neue Ereignisse mit `revises_event_id`. | P1 | M | `UPDATE` auf `event` ist technisch unmöglich. | T |
| REQ-DAT-02 | `item_oid` MUSS innerhalb einer Studie eindeutig und bedeutungsstabil sein. | P1 | M | Ein Item kann nicht umbenannt oder wiederverwendet werden. | T |
| REQ-DAT-03 | Jedes Ereignis MUSS genau eine `form_definition.version` referenzieren. | P1 | M | Ereignis ohne Version wird abgelehnt. | T |
| REQ-DAT-04 | `server_time` MUSS ausschließlich serverseitig gesetzt werden. | P1 | M | Client-Wert wird ignoriert. | T |
| REQ-DAT-05 | Jede Änderung an Query, SDV und Consent MUSS einen Audit-Eintrag erzeugen. | P1 | M | Audit ist vollständig und append-only. | T |
| REQ-DAT-06 | In der Datenbank DARF kein unverschlüsselter Schlüssel liegen; Schlüssel existieren nur als Wrap. | P1 | M | Schema- und Daten-Inspektion finden keinen Klartextschlüssel. | T |
| REQ-DAT-07 | In P1 MUSS jeder Patient genau einen `ops`-Wrap besitzen; `analysis`-Wraps sind optional und werden erst ab P3 Pflicht. | P1 | M | Insert ohne `ops`-Wrap wird abgelehnt; ohne `analysis`-Wrap nicht. | T |
| REQ-DAT-08 | Das System MUSS ein Audit-Log mit `prev_hash` führen; `UPDATE` und `DELETE` sind verboten. | P1 | M | Trigger bzw. Rechte verhindern Änderung. | T |
| REQ-DAT-09 | Das System MUSS die Routing-Policy pro Zentrum (`site_policy`) versioniert speichern. | P1 | M | Änderung der Policy erzeugt neuen Datensatz mit Version. | T |

---

## 11. Schnittstellen

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-IF-01 | Das System MUSS einen Ingestion-Endpunkt bereitstellen, der App-, Site- und Papier-Ereignisse annimmt. | P1 | M | Alle drei Quellen nutzen denselben Endpunkt. | T |
| REQ-IF-02 | Der Endpunkt MUSS idempotent sein: identische `receipt_id` erzeugt kein Duplikat. | P1 | M | Doppelter Submit ergibt ein Ereignis. | T |
| REQ-IF-03 | Das System MUSS Fehler mit stabilen Codes und HTTP-Status zurückgeben (Validierung, Auth, Konflikt, Rate-Limit). | P1 | M | Fehlerkatalog ist dokumentiert und getestet. | T |
| REQ-IF-04 | Das System MUSS ODM 1.3 exportieren und einen Roundtrip-Test bestehen; Verlust ist ein Fehler, keine Warnung. | P1 | M | Roundtrip-Test meldet jedes verlorene Feld. | T |
| REQ-IF-05 | Das System SOLLTE CSV als Betriebsformat und PDF/A als Archivformat anbieten. | P2 | S | Exporte sind reproduzierbar und gehasht. | T |

---

## 12. Sicherheit und Kryptografie

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-SEC-01 | Alle Vertraulichkeit MUSS mit AES-256 erfolgen (GCM für Nutzdaten, KW für Schlüssel). | P1 | M | Kein anderer Vertraulichkeitsalgorithmus im Code. | I |
| REQ-SEC-02 | Nonces MÜSSEN abgeleitet, nie zufällig und nie aus dem Datei-Offset sein; ein Slot wird nie neu beschrieben. | P1 | M | Nonce-Test über 10⁶ Schreibvorgänge ohne Kollision. | T |
| REQ-SEC-03 | AAD MUSS Subjekt, Ereignis-ID und Formularversion binden. | P1 | M | Vertauschter Record bricht die Entschlüsselung. | T |
| REQ-SEC-04 | Das System MUSS einen externen Anker für Integrität führen (RFC-3161 oder WORM) und Frische überwachen. | P1 | M | Anker älter als 26 h ⇒ Status grau; Rollback wird erkannt. | T |
| REQ-SEC-05 | Das System MUSS eine Revocation-List führen, die bei jedem Restore angewendet wird. | P1 | M | Restore eines alten Backups liefert gesperrte Subjekte nicht aus. | T |
| REQ-SEC-06 | Der Build MUSS ohne Netz und ohne Secrets erfolgen; Signatur auf separatem Host. | P1 | M | Build-Job hat weder Egress noch Token. | I |
| REQ-SEC-07 | Abhängigkeiten MÜSSEN durch eine Allowlist freigegeben sein; `--locked` ist Pflicht. | P1 | M | CI wird rot bei nicht gelisteter Crate. | T |
| REQ-SEC-08 | Der Verifier MUSS unabhängig sein: andere Sprache (Go), nur Standardbibliothek, keine geteilte Krypto-Bibliothek. | P1 | M | `go.mod` enthält keine Fremdmodule. | I |
| REQ-SEC-09 | Das System MUSS Manipulation, Löschung und Umsortierung von Records erkennen und fail-closed reagieren. | P1 | M | Tamper-Matrix aus ADR 0001 §7 besteht vollständig. | T |

---

## 13. Datenschutz

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-PRIV-01 | Das System MUSS eine DSFA mit Risikomatrix und TOMs bereitstellen, bevor Patientendaten verarbeitet werden. | P1 | M | DSFA liegt versioniert vor und ist vom DPO freigegeben. | I |
| REQ-PRIV-02 | Das System MUSS ein Löschkonzept mit Fristen je Datenklasse K1–K10 führen. | P1 | M | Jede Klasse hat Frist, Rechtsgrund und Verantwortlichen. | I |
| REQ-PRIV-03 | Das System MUSS Auskunft, Berichtigung, Löschung und Datenübertragbarkeit technisch unterstützen. | P1 | M | End-to-End-Test für Art. 15/16/17/20 bestanden. | T |
| REQ-PRIV-04 | Das System MUSS die Rechtsgrundlage pro Verarbeitung dokumentieren (Art. 6/9, ggf. § 27 BDSG). | P1 | M | Rechtsmatrix ist vollständig und freigegeben. | I |
| REQ-PRIV-05 | Das System DARF personenbezogene Daten nicht in Logs, Fehlermeldungen oder Telemetrie schreiben. | P1 | M | Log-Scan findet keine Pseudonyme, Namen oder Freitextwerte. | T |
| REQ-PRIV-06 | Das System MUSS Datenresidenz und Auftragsverarbeitung vertraglich abbilden, bevor ein Hoster genutzt wird. | P1 | M | AVV liegt vor; Subprozessoren sind gelistet. | I |
| REQ-PRIV-07 | Das System MUSS die Aufbewahrungspflichten vor jedem Crypto-Shredding prüfen und dokumentieren. | P1 | M | Shredding ist ein eigener Schritt mit Prüfnachweis. | I |

---

## 14. Betrieb

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-OPS-01 | Das System MUSS ohne Netzwerk-Listener für die Datenbank betrieben werden (Unix-Socket). | P1 | M | Port-Scan findet keinen DB-Port. | T |
| REQ-OPS-02 | Das System MUSS verschlüsselte Backups täglich erstellen; Restore-Test monatlich automatisch, jährlich menschlich. | P1 | M | 12 von 12 Monatstests, 1 Jahresübung protokolliert. | D |
| REQ-OPS-03 | Schlüsselrotation MUSS quartalsweise automatisch, additiv und ohne Zeiger-Rollback erfolgen. | P1 | M | Rotation ohne menschliches Ticket; Canary danach lesbar. | T |
| REQ-OPS-04 | Das System MUSS RTO und RPO dokumentieren und im Restore-Test nachweisen. | P1 | M | RTO ≤ 8 h, RPO ≤ 24 h (Zielwerte, zu bestätigen). | D |
| REQ-OPS-05 | Das System MUSS einen Incident-Pfad mit 72-Stunden-Meldung und eigener Schlüsselverlust-Prozedur haben. | P1 | M | Runbook liegt vor; Übung protokolliert. | D |
| REQ-OPS-06 | Das System MUSS ein Degradations-Runbook für Ausfall des Orchestrators bereitstellen. | P1 | M | Papierweg und Fristenliste sind geübt. | D |
| REQ-OPS-07 | Das System MUSS jedes Release mit SBOM und Hash dokumentieren. | P1 | M | SBOM liegt je Release vor. | I |
| REQ-OPS-08 | Das System SOLLTE Monitoring für Verfügbarkeit, Sync-Rückstand und fehlgeschlagene Validierungen bereitstellen. | P1 | S | Dashboard oder Alarm existiert. | D |
| REQ-OPS-09 | Container-Images MÜSSEN per Digest gepinnt, signiert, non-root und mit read-only Rootfs betrieben werden; SBOM liegt je Release vor. | P1 | M | `cosign verify` erfolgreich; SBOM vorhanden. | T |
| REQ-OPS-10 | Datenbanken DÜRFEN keinen Netzwerk-Port veröffentlichen (Compose: gemeinsamer Namespace; K8s: keine Service, nur NetworkPolicy). | P1 | M | Port-Scan findet keinen DB-Port. | T |
| REQ-OPS-11 | Das System MUSS die Backup-Matrix nach 3-2-1-1-0 erfüllen, mit eigenem Backup-Schlüssel getrennt vom Operations-KEK. | P1 | M | Matrix vollständig; Schlüssel getrennt verwahrt. | I |
| REQ-OPS-12 | Jeder Restore MUSS durch den Verifier geprüft und monatlich automatisch geübt werden; jährlich menschlich. | P1 | M | 12 von 12 Monatstests, 1 Jahresübung protokolliert. | D |
| REQ-OPS-13 | Dasselbe Image MUSS unter Compose und Kubernetes laufen; ein Laufzeitwechsel DARF keine Code-Änderung erfordern. | P2 | M | Image-Wechsel ohne Rebuild, Health-Endpunkte identisch. | T |

---

## 15. Nicht-funktionale Anforderungen

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-NFR-01 | Das System MUSS 10.000 Ereignisse pro Studie ohne Beeinträchtigung verarbeiten. | P1 | M | Lasttest mit 10.000 Ereignissen besteht. | T |
| REQ-NFR-02 | Die PWA MUSS auf den zwei jüngsten Versionen von Chrome, Safari und Firefox laufen. | P1 | M | Testmatrix dokumentiert und bestanden. | D |
| REQ-NFR-03 | Der Sync MUSS bei Verbindungsabbruch ohne Datenverlust fortsetzen. | P1 | M | 20 Abbrüche mitten im Sync, kein Verlust. | T |
| REQ-NFR-04 | Die Exportdauer SOLLTE bei 10.000 Ereignissen unter 5 Minuten liegen. | P1 | S | Messung im Lasttest. | T |
| REQ-NFR-05 | Das System MUSS ohne JavaScript-Framework und ohne npm-Abhängigkeiten auskommen. | P1 | M | Kein `package.json`, kein `node_modules`. | I |
| REQ-NFR-06 | Das System SOLLTE barrierearm sein (Tastaturbedienung, Kontraste, Screenreader-freundliche Labels). | P2 | S | Prüfliste dokumentiert. | D |

---

## 16. Regulatorik und Validierung

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-REG-01 | Jede Anforderung dieses Dokuments MUSS eine Prüfmethode und eine Test-ID haben. | P1 | M | Keine Zeile ohne Abnahme und Prüfung. | I |
| REQ-REG-02 | Das System MUSS einen Validierungsplan mit Risikoakte und Traceability-Matrix führen. | P1 | M | Matrix verweist von jeder Anforderung auf Test und Evidenz. | I |
| REQ-REG-03 | Änderungen MÜSSEN über Change Control mit Auswirkungsanalyse laufen. | P1 | M | Jeder PR nennt betroffene REQ-IDs. | I |
| REQ-REG-04 | Das System MUSS eine MDR-Einordnung dokumentieren und bei Zweckänderung neu bewerten. | P1 | M | Memo vorhanden; Review-Gate im Prozess. | I |
| REQ-REG-05 | Das System MUSS Dokumente versionieren, mit Eigentümer und Review-Datum. | P1 | M | Jedes Dokument hat Kopf mit ID, Version, Eigentümer. | I |
| REQ-REG-06 | Das System SOLLTE ISO-13485-Klauseln abbilden, soweit die Norm angewendet wird. | P2 | S | Abbildung in `iso-13485.md` ist aktuell. | I |

---

## 17. Abnahme Phase 1

P1 gilt als abgenommen, wenn **alle** Muss-Anforderungen der Phase P1 erfüllt sind und:

- [ ] eine Studie mit einem Zentrum und 10 Patienten über 4 Wochen ohne Datenverlust läuft
- [ ] ≥ 90 % Vollständigkeit der geplanten Visiten erreicht sind
- [ ] ODM-Export vom Zentrum akzeptiert ist
- [ ] Restore aus verschlüsseltem Backup nachgewiesen ist
- [ ] Tamper-Matrix vollständig fail-closed besteht
- [ ] DSFA, Löschkonzept und MDR-Memo vorliegen
- [ ] die drei Gate-1-Nachweise (Scope-Seite, Blank-CRF, PI-Zusage) dokumentiert sind
- [ ] die Adoptionsanforderungen aus §21 erfüllt sind (Parallelbetrieb, Export, Support, Exit)

**Nicht** Teil der P1-Abnahme: Zwei-Zentren-Betrieb, Poolweg, Blinding, Notar, TTP,
Multi-Country. Diese stehen in Abschnitt 18.

---

## 18. Zielstufe (P2/P3)

Die Anforderungen der Phasen P2 und P3 sind in den Tabellen markiert. Sie werden bei
Phasenwechsel überprüft, nicht vorab implementiert. Insbesondere:

- P2: mehrere Zentren, `site_policy` pro Standort, Monitor-Link, Sponsor-Aggregat
- P3: IWRS, Blinding, SEK, Threshold-Krypto, Analyse-Enklave, Notar

Für P2/P3 gilt zusätzlich: Jede neue Anforderung braucht vor der Umsetzung eine
Risikobewertung und einen Eintrag in der Traceability-Matrix.

---

## 19. Offene Anforderungen (TBD)

| ID | Offen | Eigentümer | Frist |
|---|---|---|---|
| REQ-NFR-04 | Zielwert Exportdauer bestätigen | Technische Leitung | vor P1-Abnahme |
| REQ-OPS-04 | RTO/RPO-Zielwerte bestätigen | Technische Leitung + Sponsor | vor P1-Abnahme |
| REQ-ACC-08 | Mehrfachrollen-Verhalten in P2 | Product Owner | vor P2 |
| REQ-IF-05 | CSV/PDF/A-Umfang | Product Owner | vor P2 |
| REQ-REG-06 | Umfang der ISO-13485-Anwendung | Geschäftsführung | vor P2 |

---

## 20. Traceability

| Domäne | Anforderungen | Tests |
|---|---|---|
| Scope | REQ-SCOPE-01…04 | Inspektion, Demo |
| Zugriff | REQ-ACC-01…08 | T-ACC-01…08 |
| Einschluss | REQ-ENR-01…06 | T-ENR-01…06 |
| Einwilligung | REQ-CON-01…06 | T-CON-01…06 |
| Patientenerfassung | REQ-CAP-01…08 | T-CAP-01…08 |
| Zentrum | REQ-VIS-01…05 | T-VIS-01…05 |
| Papier | REQ-PAP-01…04 | T-PAP-01…04 |
| Query/SDV | REQ-QRY-01…05 | T-QRY-01…05 |
| Safety | REQ-SAF-01…04 | T-SAF-01…04 |
| Datenmodell | REQ-DAT-01…09 | T-DAT-01…09 |
| Schnittstellen | REQ-IF-01…05 | T-IF-01…05 |
| Sicherheit | REQ-SEC-01…09 | T-SEC-01…09 |
| Datenschutz | REQ-PRIV-01…07 | T-PRIV-01…07 |
| Betrieb | REQ-OPS-01…13 | T-OPS-01…13 |
| NFR | REQ-NFR-01…06 | T-NFR-01…06 |
| Regulatorik | REQ-REG-01…06 | Inspektion |
| Adoption | REQ-ADP-01…13 | T-ADP-01…13, Demonstration |

**Regel:** Kein Test ohne Anforderung, keine Anforderung ohne Test. Abweichungen sind
Lücken und werden im Validierungsdossier als solche geführt.

---

## 21. Adoption und Wechsel

Grundlage: [adoption.md](adoption.md). Diese Anforderungen sind Teil der P1-Abnahme — ein
Wechsel, der nicht stattfindet, entwertet alle technischen Anforderungen.

| ID | Anforderung | Phase | Prio | Abnahme | Prüfung |
|---|---|---|---|---|---|
| REQ-ADP-01 | Das System MUSS Parallelbetrieb ermöglichen: Papier bleibt Source, bis das Zentrum schriftlich freigibt. | P1 | M | Ein Zentrum kann drei Monate parallel arbeiten, ohne Entscheidungszwang. | D |
| REQ-ADP-02 | Das System MUSS einen Papier-Fallback mit auditfähigem Übertragungsweg bereitstellen (drucken, erfassen, `source=paper`, `entered_by`, `transcribed_at`). | P1 | M | Netzausfall während einer Visite führt nicht zum Datenverlust. | T |
| REQ-ADP-03 | Das System MUSS jederzeit einen vollständigen Export in offenem Format liefern, ohne Ticket und ohne Freigabe. | P1 | M | Export dauert ohne Support unter einer Stunde und ist vollständig. | T |
| REQ-ADP-04 | Das System MUSS ODM mit den Variablen des Zentrums exportieren und einen Roundtrip gegen das Zielsystem bestehen. | P1 | M | Das Zentrum akzeptiert den Export ohne Nachbesserung. | T |
| REQ-ADP-05 | Der Support MUSS während der Visitenzeit erreichbar sein: benannter Kontakt, Rückruf, 15 Minuten Zielzeit. | P1 | M | Testanruf während einer simulierten Visite wird within 15 min beantwortet. | D |
| REQ-ADP-06 | Das System SOLLTE eine Vor-Ort-Schulung (zwei halbe Tage) plus eine Woche Begleitung vorsehen. | P1 | S | Schulungsprotokoll und Begleitungsplan liegen vor. | I |
| REQ-ADP-07 | Es MUSS ein Referenzzentrum gleicher Größe benannt sein, das ohne Vertrieb anrufbar ist. | P1 | M | Name und Einwilligung zur Referenz liegen vor. | I |
| REQ-ADP-08 | Es MUSS eine Audit-Trail-Demo gegen echte Prüferfragen geben (vier Stunden, ohne Skript). | P1 | M | Demo protokolliert; Prüferfragen beantwortet. | D |
| REQ-ADP-09 | Der Migrationsaufwand MUSS in Kundenstunden ausgewiesen werden, nicht in Anbieterstunden. | P1 | M | Aufwandsplan liegt vor und ist vom Zentrum bestätigt. | I |
| REQ-ADP-10 | Der Vertrag MUSS eine Exit-Klausel enthalten: 30 Tage Kündigung, Daten in 10 Tagen, offenes Format. | P1 | M | Klausel ist im Vertragsentwurf enthalten. | I |
| REQ-ADP-11 | Der Vertrag DARF keine automatische Verlängerung und keine Modulpreise enthalten. | P1 | M | Vertragsentwurf geprüft. | I |
| REQ-ADP-12 | Das System DARF keine Nutzung von Patientengeräten erzwingen; Papier bleibt für Patienten zulässig. | P1 | M | Eine Studie ohne Patientengerät ist vollständig möglich. | I |
| REQ-ADP-13 | Das System MUSS die 90-Tage-Messung ermöglichen: Zeit pro Visit, Query-Latenz, Transkriptionsfehler. | P1 | M | Messgrößen sind im Pilot definiert und erhoben. | D |

**Regel:** Kein Pilotstart ohne REQ-ADP-01, -03 und -05. Das sind die drei Bedingungen,
an denen der Kunde den Wechsel abbricht.
