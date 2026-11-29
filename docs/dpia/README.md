# DSFA — Entwurf

Status: **Entwurf, nicht freigegeben.** Ersetzt keine Datenschutz-Folgenabschätzung nach
Art. 35 DSGVO. Die Freigabe erfolgt durch den DPO; die Risikobewertung durch die
Geschäftsführung.

Diese Datei existiert, damit der Verweis in `spec.md` §10.4 nicht ins Leere zeigt. Sie ist
ein Gerüst, kein Inhalt.

---

## 1. Verarbeitung

| Feld | Inhalt |
|---|---|
| Verantwortlicher | TBD |
| Auftragsverarbeiter | TBD (Hoster, Betrieb) |
| Zweck | Patientenberichtete und klinische Datenerfassung für eine observative Studie |
| Betroffene | Studienteilnehmer, Prüfzentrumspersonal |
| Datenkategorien | besondere Kategorie (Gesundheit), Art. 9 DSGVO |
| Rechtsgrundlage | TBD: Art. 9 Abs. 2 lit. a oder lit. j i. V. m. § 27 BDSG |
| Empfänger | Zentrum, Sponsor, Monitor (befristet), Statistik (nach Lock) |
| Drittland | TBD |
| Aufbewahrung | TBD je Datenklasse |

## 2. Datenklassen und Fristen

| Klasse | Inhalt | Frist | Rechtsgrund | Verantwortlich |
|---|---|---|---|---|
| K1 | Direkt-Identifikatoren | TBD | TBD | TBD |
| K2 | Consent-Status | TBD | TBD | TBD |
| K3 | Quasi-Identifikatoren | TBD | TBD | TBD |
| K4 | Messwerte | TBD | TBD | TBD |
| K5 | Safety | TBD | TBD | TBD |
| K6 | Endpunkt | TBD | TBD | TBD |
| K7 | Freitext | TBD | TBD | TBD |
| K8 | Metadaten | TBD | TBD | TBD |
| K9 | Audit | TBD | TBD | TBD |
| K10 | Aggregate | TBD | TBD | TBD |

**Regel:** Keine Frist ohne Rechtsgrund, kein Feld ohne Klasse. Die Prüfung der
Aufbewahrungspflichten ist Voraussetzung für jedes Crypto-Shredding (REQ-PRIV-07).

## 3. Risiken

| ID | Risiko | Eintritt | Schwere | Maßnahme | Restrisiko |
|---|---|---|---|---|---|
| R1 | Re-Identifikation über Quasi-IDs | mittel | hoch | Aggregationsschwelle, Unterdrückung | mittel |
| R2 | Zweckbindung verletzt durch Sponsor-Zugriff | mittel | hoch | feste Berichte, keine Ad-hoc-Filter | niedrig |
| R3 | Datenverlust durch Geräteverlust | mittel | hoch | Recovery-Karte, Zentrumsfreigabe | mittel |
| R4 | Löschanspruch nicht erfüllbar | niedrig | hoch | Sperre + Crypto-Shredding + Fristen | mittel |
| R5 | Unsachgemäße Auftragsverarbeitung | niedrig | hoch | AVV, Subprozessorliste | niedrig |

## 4. TOMs

Verweis auf `spec.md` §7, `key-management.md` und `access-matrix.md`. Konkrete TOMs
werden hier mit Verweis auf die technische Umsetzung eingetragen, nicht doppelt
beschrieben.

## 5. Freigabe

| Rolle | Name | Datum | Ergebnis |
|---|---|---|---|
| DPO | | | |
| Geschäftsführung | | | |
| Fach-Mitverantwortlicher | | | |
