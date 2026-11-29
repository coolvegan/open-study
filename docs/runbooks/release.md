# Runbook: Freigabe am Studienende

**Einmal pro Studie. Ein Arbeitstag. Zwei Grants, drei Shares, ein Export.**
Ziel: Auswertungsschlüssel (SEK) erst nach Database Lock rekonstruieren, Export
erzeugen, Schlüssel wieder versiegeln.

Drucken, abhaken, unterschreiben, zum Trial Master File.

---

## Rollen

| Rolle | Person | Unterschrift |
|---|---|---|
| Antragsteller (Sponsor) | | |
| Prüfarzt | | |
| Custodian 1 (Share) | | |
| Custodian 2 (Share) | | |
| Notar / Verwahrer | | |
| IT-Beobachtung (kein Grant) | | |

**Regel:** Antragsteller und Prüfarzt sind zwei verschiedene Personen mit zwei
verschiedenen Rollen. Der Notar gibt keine Grants.

---

## Teil A: Voraussetzungen (vor dem Antrag prüfen)

- [ ] Database Lock bestätigt und dokumentiert
- [ ] Letzte Visite erfasst, alle offenen Queries geschlossen oder begründet
- [ ] Monitoring abgeschlossen, SDV-Bericht liegt vor
- [ ] Abschlussanzeige an Ethik/Behörde, soweit erforderlich
- [ ] Keine offenen Safety-Fälle, die eine vorzeitige Entschlüsselung brauchen
- [ ] Studienprotokoll nennt Freigabekriterien und Empfänger
- [ ] Custody-Landkarte aktuell (5 von 5 bestätigt, keine offenen Nachfolger)

**Fehlt ein Punkt: kein Antrag.** Die Freigabe ist kein Ermessensspielraum.

---

## Teil B: Antrag (15 Min)

- [ ] Antrag mit Zweck, Umfang (welche Daten, welcher Zeitraum) und Empfänger
- [ ] `request_hash` über den Antrag berechnen und im Antrag ausweisen
- [ ] Antrag von Sponsor und Prüfarzt unterschreiben
- [ ] Antrag im Audit ablegen

> Der `request_hash` bindet die späteren Grants. Ändert sich der Antrag, sind die
> Grants ungültig und müssen neu erteilt werden.

---

## Teil C: Grants (10 Min)

- [ ] Sponsor re-authentifiziert sich (Passkey) und erteilt Grant auf `request_hash`
- [ ] Prüfarzt re-authentifiziert sich separat und erteilt zweiten Grant
- [ ] System bestätigt: zwei verschiedene Identitäten, zwei verschiedene Rollen
- [ ] Grants laufen nach 60 Minuten ab — Uhr notieren

**Der Dienst kann keinen Grant selbst erzeugen.** Wer das behauptet, hat das Verfahren
nicht verstanden.

---

## Teil D: Rekonstruktion (15 Min)

- [ ] Custodian 1 und Custodian 2 öffnen ihre Umschläge, prüfen Siegelnummer
- [ ] Dritter Anteil kommt aus dem Notarpaket (Notar oder benannter Empfänger)
- [ ] Anteile in der Sitzung eingeben; niemand fotografiert, niemand kopiert
- [ ] `SHA-256(SEK)` gegen das im Protokoll verankerte Commitment prüfen
- [ ] **Stimmt nicht → sofort abbrechen**, Vorfall melden, keine Improvisation

---

## Teil E: Export (20 Min)

- [ ] `Wrap_analysis` aller Patienten entpacken
- [ ] Export als verschlüsseltes Artefakt erzeugen (ODM/CSV nach Protokoll)
- [ ] `sha256` des Exports protokollieren und im Übergabeprotokoll ausweisen
- [ ] Übergabe an die Analyse quittieren lassen
- [ ] Grants verfallen lassen (oder aktiv widerrufen)

---

## Teil F: Abschluss (15 Min)

- [ ] `release_event` schreiben: Zeitpunkt, Akteure, `request_hash`, Export-Hash
- [ ] Shares zurück in neue Umschläge, neu versiegeln, Siegelnummern dokumentieren
- [ ] Notarpaket wieder versiegeln oder beim Notar belassen (Protokoll)
- [ ] Sitzungsschlüssel und Zwischendateien verwerfen
- [ ] Protokoll von allen Rollen unterschreiben
- [ ] Kopie in den Trial Master File

---

## Abbruch- und Sonderfälle

| Situation | Verhalten |
|---|---|
| Commitment stimmt nicht | Abbruch, Vorfall, keine Auswertung |
| Ein Custodian nicht erreichbar | Termin verschieben; **nicht** auf 2 von 5 senken |
| Antrag nach Grant-Erteilung geändert | Grants verfallen, neuer Antrag |
| Notar nicht erreichbar | definierter Eskalationspfad, kein Ad-hoc-Öffnen |
| Export-Hash weicht ab | Export verwerfen, Vorfall, erneut erzeugen |
| Verdacht auf Kompromittierung | Stopp, Security-Incident, keine Löschung von Spuren |

## Nach der Freigabe

- [ ] Analyse startet **ausschließlich** mit dem Export-Artefakt, nicht mit der
      Produktionsdatenbank
- [ ] Zugriff auf `Wrap_analysis` bleibt dauerhaft gesperrt
- [ ] `release_event` und Export-Hash im Abschlussbericht nennen
- [ ] Custody-Abschluss: Karten vernichten oder nach Protokoll archivieren
- [ ] Retrospektive: Wie lange hat jeder Schritt gedauert? Was war unklar?

---

## Was dieses Runbook nicht erlaubt

- keinen „kurzen Blick“ vor dem Studienende
- keine Auswertung „nur für den Sponsor“
- kein Öffnen des Notarpakets ohne Antrag und Grants
- kein zweites Öffnen „weil es beim ersten Mal nicht geklappt hat“ — jeder Versuch
  ist ein eigener Vorgang mit eigenem `request_hash`
