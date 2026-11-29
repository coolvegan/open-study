# Zugriffsmatrix

Status: Entwurf für Phase 1 (observativ, ein Zentrum). Keine Rechtsauskunft.

**Wichtigster Befund aus der Dialektik:** Eine Zugriffsmatrix ist keine
Berechtigungstabelle. Sie muss pro Zeile **Zweck, Rechtsgrundlage, Empfänger, Dauer und
Kopierverbot** tragen — sonst beantwortet sie nur „darf Rolle R Feld F lesen?" und tut,
als sei die Rechtsfrage damit erledigt.

---

## 1. Prinzipien

1. **Zweckbindung vor Rolle.** Die Rolle ist die Obergrenze. Jede Anfrage trägt zusätzlich
   einen Zweck (`enrollment`, `safety`, `sdv`, `analysis`, `audit`). Rolle **und** Zweck
   **und** Einwilligungs-Scope müssen passen.
2. **Default deny.** Keine Rolle erhält eine Datenklasse, weil sie praktisch ist.
3. **Autorisieren, dann entschlüsseln, dann auditieren.** Verschlüsselung ist kein
   Autorisierungsersatz.
4. **Kein Login ohne Fall.** Wer nur einen Bericht braucht, bekommt einen Kanal.
5. **Ehrlichkeit über Trennung.** Am Zentrum liegen Identität und Messwerte in einer Hand.
   Das wird deklariert und kompensiert, nicht wegdefiniert.

---

## 2. Prinzipale in Phase 1

| Prinzipal | Art | Interaktiv? |
|---|---|---|
| Patient | Rolle | ja (PWA) |
| Study Nurse | Rolle | ja |
| Prüfarzt (PI) | Rolle | ja |
| Monitor | Capability-Link (Grant) | nein, befristet |
| Statistiker | Export-Grant nach Lock | nein |
| DSB | Audit-Grant | nein |
| System-Admin | Betriebsrolle | ja, aber ohne Fachdaten |
| Sponsor | **Kanal** (feste Berichte) | nein in Phase 1 |
| Notar | Institution | nein, Quittung |

**Sponsor-Login ist Phase 2.** `project-assessment.md` hat die Sponsor-Konsole für Phase 1
gestrichen; die Matrix hält sich daran. Sponsor erhält feste Berichte zu festen Cutoffs.

---

## 3. Datenklassen

| Klasse | Inhalt | Schutzbedarf |
|---|---|---|
| **K1 Direkt-ID** | Name, Kontakt, Adresse, volles Geburtsdatum, Einwilligungsdokument | sehr hoch — nur Identitäts-DB |
| **K2 Consent-Status** | Scope-Bits, Version, Widerruf, Datum (ohne Dokument) | hoch |
| **K3 Quasi-ID** | Geburtsjahr, Zentrum, Geschlecht, seltene Diagnose, Visit-Datum | hoch — Kombination identifiziert |
| **K4 Messwerte** | strukturierte ePRO-/CRF-/Laborwerte | hoch |
| **K5 Safety** | AE/SAE, Vitalzeichen, Suiziditem, kritische Werte, `knowledge_time` | sehr hoch |
| **K6 Endpunkt** | adjudikationsrelevante Werte und Bewertungen | hoch |
| **K7 Freitext** | Narrative, Kommentare, Freitext-AE | sehr hoch — default aus |
| **K8 Metadaten** | Zeit, Quelle, Gerät, Formularversion, `source_precedence` | mittel |
| **K9 Audit** | Zugriffe, Änderungen, Queries, SDV, Exporte, Ablehnungen | hoch (Integrität) |
| **K10 Aggregat** | Zählungen, Kennzahlen, Studienübersicht | mittel–hoch — kleine Zellen |

---

## 4. Matrix Phase 1

Legende: `–` kein Zugriff · `eig.` eigene Person · `Ztr.` eigenes Zentrum · `Lock` nach
Database Lock · `Grant` befristeter, zweckgebundener Grant · `Stichpr.` zugewiesene
SDV-Stichprobe · `n≥k` Aggregatsschwelle.

| Rolle | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | K9 | K10 |
|---|---|---|---|---|---|---|---|---|---|---|
| **Patient** | lesen/schreiben (eig. Kontakt) | lesen/schreiben (eig., Widerruf) | lesen (eig.) | lesen/schreiben (eig., offene Visite) | schreiben (eig. Meldung); lesen (eig. Rohwert) | – | schreiben/lesen (eig., nur freigeschaltet) | lesen (eig.) | lesen (eig. Zugriffe, pseudonym) | – |
| **Study Nurse** | lesen/schreiben (Ztr.; Enrollment, Recovery; auditiert) | lesen/schreiben (Ztr.) | lesen/schreiben (Ztr.) | lesen/schreiben (Ztr.; `source=paper`/`site`) | lesen/schreiben (Ztr.; `knowledge_time` nur menschlich) | schreiben (Rohwert); lesen (eig. Eingabe) | lesen/schreiben (Ztr.; Feld explizit freigeschaltet) | lesen/schreiben (Ztr.) | lesen (eig. Aktionen) | – |
| **Prüfarzt** | lesen (Ztr.; kein Export) | lesen/schreiben (Ztr.) | lesen (Ztr.) | lesen/schreiben (Korrektur = neues Ereignis) | lesen/schreiben (Bewertung, SAE-Signatur) | lesen/schreiben (Adjudikation) | lesen/schreiben (protokollpflichtig) | lesen (Ztr.) | lesen (Ztr.) | aggregiert (n≥k, Ztr.) |
| **Monitor-Link** | – | lesen (Pseudonym + Status) | lesen (Code, Stichpr.) | lesen (Stichpr.) | lesen (Stichpr.) | lesen (Stichpr.) | – (maskiert) | lesen (Stichpr.) | lesen (eig. SDV) | – |
| **Statistiker-Grant** | – | lesen (Lock) | lesen (Lock) | lesen (Lock) | lesen (Lock) | lesen (Lock) | – (nur separater Grant) | lesen (Lock) | – | lesen (Lock) |
| **DSB-Grant** | lesen (Grant, Anlass) | lesen (Grant) | lesen (Grant) | lesen (Stichpr., Grant) | lesen (Anlass) | – | lesen (Anlass, protokolliert) | lesen (Grant) | lesen (voll, Grant) | lesen (voll, Grant) |
| **System-Admin** | – | – | – | – (nur Ciphertext) | – | – | – | lesen (Betrieb, ohne Personenbezug) | lesen (technisch, append-only) | – |
| **Sponsor (Kanal)** | – | – | – | – | – | – | – | – | – | **feste Berichte, n≥10, feste Cutoffs** |

**Lesart der kritischen Zellen:** Sponsor sieht kein K1 und kein Einzelmaß. Monitor ist
eine Capability, kein Konto. Admin sieht keine Fachdaten, auch nicht „zum Debuggen".
Der DSB sieht viel, aber nur mit Grant und selbst auditiert.

---

## 5. Rechtliche Spalten, die zur Matrix gehören

| Rolle | Zweck | Rechtsgrundlage (zu bestätigen) | Dauer | Kopierverbot |
|---|---|---|---|---|
| Patient | eigene Erfassung, Auskunft | Art. 9(2)(a) + Art. 15 | Studienlaufzeit | – |
| Nurse / PI | Behandlung, Dokumentation, Safety | Art. 9(2)(h)/(i), Art. 9(2)(a) | Studienlaufzeit + Aufbewahrung | Exportverbot ohne Grant |
| Monitor | SDV | Art. 28 / Vertrag | Visit + 5 Tage | ja, technisch |
| Statistiker | Auswertung | Art. 9(2)(j) + § 27 BDSG (zu prüfen) | bis Lock + Frist | ja, Wasserzeichen + Hash |
| DSB | Aufsicht, Prüfung | Art. 39, § 38 BDSG | Anlass + Frist | nein, aber protokolliert |
| Sponsor | Oversight | Vertrag + Protokoll | Cutoff-Bericht | ja, kein Rohdatenexport |

Fehlt eine dieser Spalten, ist die Matrix keine DSFA-Unterlage, sondern eine
Berechtigungstabelle mit Selbstbewusstsein.

---

## 6. Sonderfälle

**PI ist gleichzeitig Sponsor (IIT).** Eine Person, zwei Rollen, **zwei Sitzungen**. Keine
Vereinigungsmenge in einer Anfrage; Rollenwechsel mit Re-Authentifizierung. Die
Sponsor-Sicht bleibt Aggregat — der PI darf sie nicht nutzen, um Item-Sperren zu umgehen.

**Nurse erfasst Papierdaten.** `source=paper`, `entered_by`, `transcribed_at` werden
gesetzt; `source=app` ist für sie nicht setzbar. Bei Safety-Items Doppelerfassung,
Abweichung erzeugt eine Query. Das Papieroriginal bleibt im Prüfarztordner.

**Monitor ohne Konto.** Signierter Link, Zweck `sdv`, feste Subjektliste, 8 Stunden,
maximale Zeilenzahl. Kein Download, kein Druck, kein Export. Jede Item-Ansicht im Audit;
Review innerhalb von 5 Tagen. Nach Ablauf `401`.

**Patient sieht eigene Historie.** Nur eigenes Pseudonym; fremde ID liefert `404`, nicht
`403` (keine Existenz-Leakage). Keine Trends, Scores oder Auswertungen. Korrekturen
erscheinen als Korrektur, nicht als stiller neuer Wert.

**Admin ohne Fachdaten.** Getrennte Admin-Plane; kein `SELECT` auf Payload-Klartext, kein
KEK-Grant. Betriebsmetadaten ja, Personenbezug nein.

**Notar.** Kein Login, keine DB-Verbindung. Shares, Quittungen und Commitments laufen
über einen physischen Kanal.

---

## 7. Technische Durchsetzung

- **RBAC** liefert die Rollen-Obergrenze, **ABAC** die Attribute (Studie, Zentrum,
  Subjekt, Zweck, Consent-Scope, Lock-Status, Grant, Zeit).
- **Row-Level-Security** mit `FORCE ROW LEVEL SECURITY`; Applikationsrollen sind nie
  Tabelleneigentümer.
- **Spaltenrechte und Security-Barrier-Views** für K3 und K7; Direkt-IDs liegen in einer
  separaten DB ohne Spalte in der Forschungs-DB.
- **Purpose-Claim** im Token, in der Policy geprüft; `purpose=analysis` auf einem
  Nurse-Token wird abgelehnt.
- **Grants** statt Konten für Monitor, Export und DSB: `grant(id, role, subject_set,
  purpose, expires_at, max_rows, used_at, revoked_at)`.
- **Audit** insert-only mit `prev_hash`; `UPDATE`/`DELETE` per Trigger verboten; auch
  Ablehnungen werden protokolliert.
- **Export-Gate:** ohne `release_event` und Lock liefert der Exportdienst nichts.
- **Reihenfolge:** autorisieren → entschlüsseln → auditieren.

---

## 8. Tests (CI, nicht Word)

| Nr. | Negativtest | Erwartung |
|---|---|---|
| N1 | Monitor: `GET /subjects?name=Müller` | `403`; Antwort ohne Namensfeld; nach Ablauf `401` |
| N2 | Sponsor-Bericht mit Zelle n<10 | Zelle unterdrückt; Drill-down `403` |
| N3 | Nurse liest fremdes Zentrum | 0 Zeilen; `404` |
| N4 | Patient ruft fremdes Pseudonym ab | `404`, kein Existenz-Hinweis |
| N5 | Admin: `SELECT payload` | nur Ciphertext oder `denied`; Audit-`UPDATE` `denied` |
| N6 | Export vor Lock | `403`; Export ohne K1/K7 |
| N7 | PI bearbeitet signiertes Ereignis | `409`; nur neues Ereignis |
| N8 | DSB ohne Grant | `403`; jeder Zugriff selbst im Audit |
| N9 | Nurse-Token mit `purpose=analysis` | `403` |
| N10 | PI=Sponsor: Sponsor-Sitzung liest K4 | `403`; Rollenwechsel erfordert Re-Auth |
| N11 | Nurse setzt `source=app` / rückdatiert | `422` |
| N12 | Patient setzt `knowledge_time` | `403` |

**Re-Identifikations-Test:** Für jede freigegebene Aggregat-Zelle wird die
Äquivalenzklasse über Quasi-IDs berechnet; Assertion: Klasse ≥ k. Der Fall „ein Zentrum,
seltene Diagnose" **muss die Unterdrückung erzwingen**, nicht bestehen. Zusätzlich:
Differencing-Angriff (zwei Aggregate, die sich um genau ein Subjekt unterscheiden) und
ein Join-Test Identität↔Forschung ohne TTP-Grant.

---

## 9. Ehrliche Restrisiken

1. **Am Zentrum sind Identität und Messwerte in einer Hand.** Das ist klinisch notwendig
   und wird als Verantwortlichen-Zugriff dokumentiert: namentliche Nutzer, MFA, kein
   Bulk-Export, Vier-Augen für Pseudonymliste und Recovery-Karte.
2. **Der Monitor erinnert sich.** Die Befristung schützt den Link, nicht das Gedächtnis.
   SDV ohne Identität ist nicht möglich — das ist die Tätigkeit, nicht ein Fehler.
3. **Exporte leben weiter.** Excel, Mail, Screenshot: außerhalb von RLS, Audit und
   Crypto-Shredding. Wasserzeichen sind Abschreckung, keine Kontrolle.
4. **Small-n bleibt.** Unterdrückung und Generalisierung reduzieren, lösen nicht. Bei
   einem Zentrum und seltenen Diagnosen bleibt ein Restrisiko, das der DSB bewerten muss.
5. **Ein-Personen-Betrieb.** Wer schreibt, implementiert, testet und genehmigt, hat keine
   Gewaltenteilung. Das ist die eigentliche Governance-Lücke — und sie ist organisatorisch,
   nicht technisch.

---

## 10. Fünf Auflagen

1. **k vor Einschluss fixiert.** Sponsor erhält nur feste Berichte zu festen Cutoffs,
   keine Ad-hoc-Filter, keine Längsschnitte. Ein synthetischer Fall mit 1er-Zelle und
   komplementärer 0 belegt Suppression.
2. **Monitor-Link ohne Kopierpfad.** Kein Download, kein Druck, kein Export; Review
   innerhalb von 5 Tagen; Ablauf technisch erzwungen.
3. **Site-Zugriff ehrlich deklariert** und in der DSFA als Restrisiko akzeptiert.
4. **Rechtsmatrix pro Zeile** (Zweck, Grundlage, Empfänger, Dauer, Kopierverbot) mit
   DPO-Freigabe; End-to-End-Test für Art. 15/16/17/20.
5. **Betrieb und Drift:** benannter Eigentümer, versionierte Matrix, CI-Abgleich gegen
   die tatsächliche RLS-Konfiguration, quartalsweise Rezertifizierung, Auslöserliste
   (Amendment, Personalwechsel, neues Feld).

---

## 11. Offene Entscheidungen

1. **k:** 5, 10 oder studienspezifisch? Und wer legt es fest — DSB, Sponsor, Protokoll?
2. **Sponsor in Phase 1:** wirklich nur Kanal, oder doch ein Read-only-Aggregat?
3. **Freitext:** ganz aus, oder nur mit Vier-Augen-Freigabe pro Feld?
4. **Audit-Einsicht des Patienten:** pseudonymisiert ja — aber wie viel?
5. **TTP in Phase 1:** gestrichen. Wer trägt dann die Trennung — das Zentrum allein?
