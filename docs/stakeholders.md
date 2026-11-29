# Stakeholder, Portal, Notar und Taktgeber

Zwei Produktperspektiven — einer für die Vision, einer gegen sie — haben dieselben Fragen
geprüft. Das Ergebnis ist keine Absage an das Portal, sondern eine Reihenfolge: **erst der
Taktgeber für eine Studie, dann das Portal für viele.**

---

## 1. Die zentrale Unterscheidung: Rolle, Kanal, Institution

Ein „Portal für alle" verwechselt drei Dinge:

| Ebene | Bedeutung | Technik |
|---|---|---|
| **Rolle** | interaktiv: lesen, schreiben, entscheiden | Login, MFA, Audit |
| **Kanal** | gerichtet: Bericht, Export, Quittung, Meldung | Datei, API, E-Mail, Post |
| **Institution** | Recht, Haftung, Zeugnis | Vertrag, nicht Software |

Von 14 genannten Stakeholdern brauchen **drei** einen interaktiven Zugang (Patient, Nurse, PI);
der Sponsor erhält in Phase 1 feste Berichte, einen Login erst ab Phase 2. Der Rest
bekommt einen Kanal. Jeder zusätzliche Login ist eine Identitäts-, Schulungs-, Support-
und Validierungsfläche ohne klinischen Mehrwert.

---

## 2. Stakeholder-Analyse

| Stakeholder | Interesse | Einfluss | Liefert | Erhält | Zugang |
|---|---|---|---|---|---|
| **Patient** | geringer Aufwand, Vertraulichkeit | niedrig–mittel | ePRO, Einwilligung, Symptome | Erinnerungen, Status | **Login (PWA)** |
| **Study Nurse** | keine Doppelarbeit, klare Liste | mittel–hoch | Visiten-CRF, Query-Antworten, Papier-Transkription | Tagesliste, Fälligkeiten | **Login (Site)** |
| **Prüfarzt (PI)** | Studienerfolg, Haftung, Publikation | **hoch** | Signatur, AE/SAE-Bewertung | Cockpit, offene Queries | **Login (Site, Rolle PI)** |
| **Monitor** | Prüfbarkeit, Abweichungen | mittel | SDV-Befunde, Queries | Quellenzugang vor Ort | **zeitlich begrenzter Read-only-Link** |
| **Sponsor** | Überblick, Kosten, Risiko | hoch | Protokoll, Budget, Freigaben | feste Berichte zu Cutoffs | **Kanal**; Login erst Phase 2 |
| **Statistiker** | saubere, vollständige Daten | mittel | Analyseplan | ODM/SDTM, Cutoff | Kanal (Export) |
| **Ethikkommission** | Schutz der Teilnehmer | **hoch (Veto)** | Votum, Auflagen | Antrag, Amendments, Berichte | Kanal (PDF/A) |
| **Behörde** | Rechtskonformität | hoch | Genehmigung, Auflagen | Meldungen | Kanal (vorgegebenes Format) |
| **DSB** | Rechtsgrundlage, Löschung, Zugriffe | **hoch (Veto)** | Prüfung, Auflagen | Verzeichnis, Access-Logs | Kanal (Audit-Export) |
| **Labor** | korrekte Zuordnung | mittel | Laborwerte | Auftrag, Pseudonym | API (HL7/FHIR) |
| **Apotheke** | Kit-Bestand | mittel (nur interventionell) | Lieferung, Rücknahme | Kit-Liste | API/CSV |
| **Notar / Custodian** | Weisungssicherheit | hoch (Freigabe) | Verwahrung, Quittung | Custody-Anweisung | **kein Login, nur Quittung** |
| **Hoster** | Verfügbarkeit | niedrig–mittel | Infrastruktur, Logs | Konfiguration, SLA | API, kein Datenzugriff |
| **Praxisverbund** | Rekrutierung, Aggregat | mittel | Patienten, Räume | Status, Benchmarks | Kanal (Aggregat-Export) |
| **Softwarebetreiber (du)** | Betrieb, Haftung | — | Software | Betriebsdaten | Admin, getrennt |

### 2.1 Was diese Tabelle verhindert

- **Monitor mit Namenssuche** würde in einem Klick re-identifizieren. Deshalb nur
  ein befristeter Link auf die Pseudonymliste, Quelleneinsicht vor Ort.
- **Behörde mit Rohdaten-Account** erzeugt eine zweite Kopie außerhalb des
  Inspektionsrahmens. Deshalb Kanal, kein Login.
- **Verbund-Dashboard über Praxen hinweg** wäre Cross-Site-Verarbeitung ohne
  Rechtsgrundlage. Aggregat nur, wenn Vertrag und Rechtsgrundlage das tragen
  (ggf. gemeinsame Verantwortlichkeit nach Art. 26 DSGVO).
- **Patientenportal mit voller Historie** kann über Muster entblinden
  (Nebenwirkungscluster plus Visit-Intervalle). Deshalb zeigt die PWA nur das
  Protokollierte, keine Auswertung, keine Trends.

### 2.2 Rollenkonflikt, der eingeplant werden muss

In Investigator-initiierten Studien sind PI und Sponsor oft dieselbe Person. Ein Portal,
das strikt trennt, erzeugt Zweitaccounts — und damit genau die Vermischung, die es
verhindern soll. Deshalb: **eine Person darf mehrere Rollen haben, aber jede Handlung
trägt die Rolle, in der sie ausgeführt wurde.**

---

## 3. Notar: Mensch, Mathematik oder beides?

### 3.1 Zerlegung

| Funktion | Ersetzbar? | Wodurch | Grenze |
|---|---|---|---|
| Verwahrung | teilweise | Shamir, Threshold-Krypto, HSM | Rekonstruktion erzeugt wieder einen Punkt |
| Vertraulichkeit bis Freigabe | ja | Threshold-Entschlüsselung (t von n) | Liveness: fehlende Parteien blockieren |
| Zeitpunkt | ja | qualifizierter Zeitstempel (QTS) | beweist Zeit, nicht Wahrheit |
| Reihenfolge/Unveränderlichkeit | ja | Merkle-Transparency-Log | Split-View ohne unabhängige Monitore |
| Identität | teilweise | qualifizierte eID/QES | Delegation und Rollenmissbrauch bleiben |
| Wille und Freiwilligkeit | **nein** | — | Zwang, Irrtum, Abhängigkeit erkennt kein Code |
| Belehrung und Verständnis | **nein** | — | menschliche Interaktion, dokumentiert |
| Neutralität | **nein** | — | Interessenkonflikt ist organisatorisch |
| Haftung | **nein** | — | niemand, den man verklagen kann |
| Öffentlicher Glaube | teilweise | QTS + Log + QES | Anerkennung variiert nach Rechtsordnung |

### 3.2 Was Proof-of-Work leistet — und was nicht

**Leistet:** eine öffentliche, teure, schwer umkehrbare Ordnung und Zeitordnung ohne
zentrale Instanz; Sybil-Widerstand unter anonymen Teilnehmern.

**Leistet nicht:** Geheimhaltung, Identität, Willensprüfung, Haftung, Wahrheit der
Eingabe. Ein PoW beweist Rechenarbeit, nicht einen Blutdruckwert. Für ein Konsortium
**bekannter** Institutionen mit Verträgen ist eine öffentliche Chain teurer, langsamer
und semantisch schwächer als ein permissioniertes Log mit Zeugensignaturen und QTS.

**Fazit:** Proof-of-Work ist kein Notarersatz. Die Analogie scheitert genau dort, wo der
Notar teuer ist (Zeugnis, Haftung), und gelingt dort, wo er billig ist (Hashing).

### 3.3 Die bessere Architektur

| Schicht | Mechanismus | Wer |
|---|---|---|
| **Vertraulichkeit** | Threshold-Entschlüsselung, kein Rekonstruieren | 3 von 5 Custodians |
| **Zeit** | qualifizierter Zeitstempel | TSA |
| **Ordnung** | Transparency-Log mit Inclusion-Proofs | Betrieb + externe Monitore |
| **Tatbestand „Studienende"** | signierte Attestierung durch zwei unabhängige Stellen | Sponsor + Ethik oder Monitor |
| **Rechtsgültigkeit** | notarielle Beurkundung, wo Formvorschrift | menschlicher Notar |
| **Haftung** | Vertrag und Versicherung | Unternehmen |

**Wichtige Korrektur an der bisherigen Spec:** Der Notar hielt zwei von fünf Anteilen
**und** prüfte die Freigabevoraussetzungen. Damit war er der eigentliche Gatekeeper —
ein Gewaltenteilungsfehler, kein Kryptofehler. Neu: **ein Anteil pro Organisation**,
Voraussetzungsprüfung bei einer anderen Stelle.

### 3.4 Shamir ist nicht Threshold

Bei Shamir wird der Schlüssel zur Nutzung **rekonstruiert** und liegt dann als Ganzes im
Speicher. Threshold-Entschlüsselung nutzt die Anteile direkt; keine Partei sieht den
Schlüssel. Für „der Notar gibt am Ende den Schlüssel ein" ist das der Unterschied
zwischen Zeremonie und Mathematik — und der Grund, warum Phase 3 Threshold-Krypto
braucht, nicht nur Karten.

---

## 4. Datenliefer-Matrix

Vier Achsen, nicht zwei: **Quelle, Zeit, Version, Rechtsgrund.**

| Quelle | Liefert | Wann | Wohin | Format | Verbindlichkeit |
|---|---|---|---|---|---|
| Patient | ePRO, Tagebuch, Symptome | täglich/wöchentlich | PWA → Ingestion | intern JSON → ODM | Protokoll |
| Study Nurse | Visiten-CRF, Query-Antworten, Papier-Transkription | pro Visit, Query-SLA | Site-Konsole | ODM | Protokoll |
| Prüfarzt | Signatur, AE/SAE, Bewertung | ereignisnah | Portal + Safety-Kanal | ODM, PDF/A | Regulatorisch |
| Monitor | SDV-Befunde, Queries | laufend, risikobasiert | Portal | CSV/JSON | Vertraglich |
| Sponsor | Freigaben, Oversight | monatlich/quartalsweise | Report | PDF/CSV | Vertraglich |
| Ethik | Votum, Auflagen | vor Start, Amendment, jährlich | Ethikportal | PDF/A | Regulatorisch |
| Behörde | Genehmigung, Auflagen | falls einschlägig | Behördenportal | vorgegeben | Regulatorisch |
| Labor | Laborwerte | pro Probe | API | HL7 v2/FHIR | Vertraglich |
| Apotheke | Kit-Lieferung, Accountability | pro Lieferung | API/CSV | CSV/API | Vertraglich |
| Statistiker | Analyse | Cutoff, Lock | Export | ODM → SDTM + Define.xml | Vertraglich |
| DSB | Prüfung, Löschkonzept | quartalsweise/Anlass | Audit-Export | CSV/PDF | Gesetzlich |
| Notar | Anteile, Quittung | einmalig/Freigabe | physisch | Papier/HSM | Vertraglich |

### 4.1 Regeln, die in die Spec gehören

1. **Quellen-Vorrang pro Item.** Ohne „Wahrheit pro Feld" entstehen drei Versionen und
   ein Query-Krieg. Beispiel: Gewicht — Waage vor Patientenangabe; Blutdruck —
   Praxisgerät vor Selbstmessung. Der Export weist Quelle und Präzedenz aus.
2. **Kenntnisnahme ist ein Ereignis.** SUSAR-Fristen laufen ab Kenntnis, nicht ab
   Eingabe. `knowledge_time` ist ein menschlicher Zeitstempel, keine Gerätezeit.
3. **Version ist Teil der Semantik.** Ein Export nach Amendment mischt v1 und v2;
   das Analyse-Set braucht eine explizite Definition.
4. **Formatverlust braucht ein Budget.** ODM ist kanonisch, FHIR verliert Query-, SDV-
   und Audit-Semantik. Ein binäres „Roundtrip = fehlerfrei" erzeugt eine rote Liste,
   die stummgeschaltet wird. Besser: erlaubter Verlust pro Feld, dokumentiert.
5. **PDF/A ist Archiv, CSV ist Betrieb, nie Source of Record.**
6. **Das Zentrum bleibt System of Record**, solange Studytech Zulieferer ist.

---

## 5. Metronom: sechs Takte, ein Vorschlagsmodus

| Takt | Auslöser | Fenster | Eskalation |
|---|---|---|---|
| Patient | Tagebuch, Visit | täglich/wöchentlich | Erinnerung → Nurse → PI |
| Site | Enrollment, Query | Query-SLA (Designparameter) | Nurse → PI → Monitor |
| Safety | AE/SAE | sofort, Frist protokollspezifisch | PI + Sponsor + Safety |
| Daten | Cutoff, Lock | quartalsweise/interim | Statistiker + Sponsor |
| Gremien | DSMB, Ethik | Sitzungsrhythmus | Sponsor |
| Regulatorik | Amendment, Jahresbericht | landesspezifisch | Sponsor + DSB |

### 5.1 Regeln

1. **Default ist Vorschlag, nicht Anweisung.** Das System schlägt die nächste beste
   Aktion vor; es verschiebt keine Visite, es setzt keine Frist.
2. **Rubato ist ein dokumentiertes Ereignis.** Verlängertes Fenster, verschobener
   Cutoff, Amendment — mit Begründung, Akteur und Neuberechnung künftiger Takte.
   Vergangene Takte werden nie rückwirkend geändert.
3. **Taktfehler sind sichtbar.** Verzug erzeugt einen Status, keine stille Verspätung.
4. **Degradations-Runbook.** Was passiert, wenn der Orchestrator ausfällt? Papierformular,
   Fristenliste, Telefonkette — einmal geübt.
5. **Zeitzonen explizit.** Studientag ist definiert (z. B. lokale Mitternacht des
   Zentrums), nicht UTC; 23- und 25-Stunden-Tage sind Testfälle.
6. **Safety umgeht den Score.** Ein SAE wartet nicht auf eine Ampel.

### 5.2 Haftungsgrenze

Je mehr das System anweist statt vorzuschlagen, desto näher rückt es an klinische
Entscheidungsunterstützung — und damit an eine Sorgfaltspflicht. Ein Kalender, der
berät, ist ein Werkzeug. Einer, der entscheidet, ist ein Co-Investigator ohne
Qualifikation. **Das Tempo gehört dem Protokoll und der Kapazität des Zentrums.**

---

## 6. Kosten: wo wirklich gespart wird

| Block | Anteil (Schätzung) | Hebel | Was ihn begrenzt |
|---|---|---|---|
| Rekrutierung | 20–40 % | **sehr niedrig** | Portal ersetzt keine Indikation |
| Ärztliche Zeit | hoch | niedrig | menschliche Bewertung bleibt |
| Monitoring/SDV | 15–30 % | hoch | kritische Daten brauchen Vor-Ort |
| Datenmanagement | 10–20 % | hoch | Mapping-Aufwand verschiebt sich |
| Site-Aktivierung | 5–15 % | hoch | Verträge, Ethik, lokale IT |
| Analyse | 10–20 % | mittel | Auswertung selbst bleibt Handwerk |
| Ethik/Regulatorik | 5–15 % | niedrig–mittel | Prüfung ist nicht komprimierbar |
| Infrastruktur | 3–8 % | mittel | Validierung und Betrieb steigen |

**Ehrliche Größenordnung:** 15–30 % der operativen Kosten, nicht 70 %. Und die Struktur
ist wichtiger als der Prozentsatz: **Fixkosten pro Studie dominieren, Grenzkosten pro
Patient sind nahe null.** Große Studien amortisieren die Plattform, kleine nicht.

**Strategische Konsequenz:** Der Praxisverbund mit vielen kleinen Studien ist der
schlechteste Kunde einer Fixkostenplattform. Tragfähig wird es, wenn ein Verbund
**studienspezifisch aggregiert** (ein Protokoll, viele Praxen) oder wenn der Käufer ein
Sponsor/CRO ist. „Maximal senken" ist keine Spezifikation — der Hebel ist
Koordinationsaufwand, nicht Studienkosten insgesamt.

---

## 7. Internationalisierung: Was zuerst bricht

Nicht die Software, sondern der Vertrag.

- Ethik ist keine Instanz: Landeskommissionen plus Bundesbehörden bei Arzneimittelstudien.
- Einwilligung braucht validierte Übersetzungen, versioniert pro Sprache.
- Datenresidenz erzwingt eine Instanz pro Jurisdiktion; jeder grenzüberschreitende
  Zugriff braucht eine Transfergrundlage.
- Steuern, Währung, Rechnungsstellung, lokale Haftung und Versicherung sind neue Prozesse.
- Laborreferenzbereiche unterscheiden sich bei gleichem `item_oid`; ein „normal"-Flag
  wäre bereits Interpretation.

**Reihenfolge:** ein Land, eine Sprache, ein Zentrum → mehrere Zentren im Land →
Grenzfall mit gemeinsamer Sprache und ähnlichem Regime → echte Multi-Country-Instanz.

---

## 8. Bedingungen (prüfbar)

1. Rollenmatrix mit **höchstens drei interaktiven Rollen** (Phase 1), je Zweck, Rechtsgrundlage und
   Datenminimierung; DPO-Review dokumentiert.
2. **Quellen-Vorrang pro Item** im Schema plus Testfall mit drei widersprüchlichen Quellen;
   Export weist Quelle und Präzedenz aus.
3. **Kenntnisnahme** als menschliches Ereignis modelliert; Trockenlauf mit fünf fiktiven
   Safety-Fällen.
4. **Metronom-Default „Vorschlag"**; ein Test beweist, dass autonome Visitenverschiebung
   technisch blockiert ist; Runbook „Orchestrator down" einmal geübt.
5. **Kostenmodell** mit mindestens drei echten Angeboten (HSM, Notar, Hosting, Support)
   und einer Go/No-Go-Schwelle, gerechnet an einer großen Studie.

## 9. Entscheidung

| Vorhaben | Entscheidung |
|---|---|
| 14-Rollen-Portal | **Stopp** |
| Notar durch Proof-of-Work | **Stopp** |
| Autonomes Metronom | **Stopp** |
| Multi-Country in Phase 1 | **Stopp** |
| Orchestrator Lite (3 interaktive Rollen, 1 Studie) | **Go** |
| Threshold-Krypto + Transparency Log ab Phase 3 | **Go, später** |
| Menschlicher Notar für Wille, Belehrung, Haftung | **Go, bleibt** |

**Reihenfolge:** Taktgeber für eine Studie bauen, Kanäle statt Logins, Quellen-Vorrang
und Kenntnisnahme zuerst — das Portal für viele entsteht durch Weglassen, nicht durch
Hinzufügen.
