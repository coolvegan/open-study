# Runbook: Schlüsselzeremonie

**Einmal pro Studie. 45 Minuten. Vier Personen im Raum.**
Ziel: Operations-KEK und Auswertungsschlüssel (SEK) erzeugen, das SEK auf fünf
Custodians verteilen, das Notarpaket versiegeln — und danach nie wieder Klartext sehen.

Drucken, abhaken, unterschreiben, zum Studienprotokoll legen.

---

## Rollen

| Rolle | Person | Unterschrift |
|---|---|---|
| Zeremonienleitung (IT) | | |
| Vier-Augen-Packer | | |
| Zeuge (Prüfarzt oder Sponsor) | | |
| Notar (oder Kurier mit Vollmacht) | | |

**Regel:** Keine Person darf zwei Rollen gleichzeitig haben.

---

## T-7 Tage: Vorbereitung

- [ ] HSM/KMS eingerichtet, Admin-Zugang getestet, kein Fernzugriff im Zeremonienraum
- [ ] Custody-Landkarte angelegt: fünf Namen, fünf Organisationen, fünf Orte, Nachfolger
- [ ] Termin mit dem Notar bestätigt, Übergabeprotokoll vorbereitet
- [ ] Fünf Karten-Rohlinge, fünf nummerierte Umschläge, Siegel, Prüfzettel gedruckt
- [ ] Studienprotokoll enthält: Threshold (3 von 5), Commitment-Verfahren, Freigabekriterien
- [ ] Canary-Datensatz vorbereitet
- [ ] Raum ohne Netzwerk, ohne Kamera, ohne Papierkorb mit Inhalt

## T-1 Tag: Letzte Prüfung

- [ ] Rollen schriftlich bestätigt (wer unterschreibt was)
- [ ] Notarpaket-Adresse und Empfänger verifiziert
- [ ] Protokollvorlage ausgedruckt, Seiten numeriert
- [ ] Shredder getestet
- [ ] Kein Software-Deployment während der Zeremonie geplant

---

## Am Tag: fünf Schritte

### 1. Erzeugen (10 Min)

- [ ] Setup-Modus starten, Netzwerk trennen
- [ ] HSM erzeugt Operations-KEK und SEK
- [ ] **Die Anwendung erhält nur einen Grant, nie Schlüsselmaterial**
- [ ] `SHA-256(SEK)` anzeigen und auf dem Prüfzettel notieren

### 2. Teilen und Drucken (10 Min)

- [ ] SEK in fünf Anteile teilen (Threshold 3)
- [ ] Fünf Karten drucken: Index, Threshold, Prüfsumme, Anleitung in Alltagssprache
- [ ] Jede Karte einzeln gegen den Prüfzettel abgleichen (Vier-Augen)
- [ ] Fehldrucke sofort shreddern und im Protokoll vermerken

### 3. Versiegeln und Verteilen (10 Min)

- [ ] Jede Karte in einen nummerierten Umschlag, siegeln, Siegelnummer notieren
- [ ] Custody-Landkarte ausfüllen: Inhaber, Ort, Siegelnummer, Nachfolger
- [ ] Vier Umschläge persönlich übergeben, Quittung unterschreiben lassen
- [ ] Fünfter Umschlag ins Notarpaket

### 4. Notarpaket (10 Min)

- [ ] Paket mit Inhaltsliste, Paketnummer, `SHA-256(SEK)`, Prüfzettel
- [ ] Versiegeln, foto-dokumentieren, Übergabeprotokoll unterschreiben
- [ ] **Commitment unabhängig verankern:** Studienprotokoll **und** Sponsor-Akte
      (nicht nur im Dashboard)
- [ ] Notar bestätigt Empfang schriftlich

### 5. Abschluss (5 Min)

- [ ] Canary verschlüsseln, entschlüsseln, Hash protokollieren
- [ ] Setup-Modus schließen, Ampel prüfen (alle vier Segmente grün)
- [ ] Klartextschlüssel im HSM vernichten, Vernichtung dokumentieren
- [ ] Alle Entwürfe, Zwischenausdrucke und Kartenkopien shreddern
- [ ] Protokoll von allen vier Rollen unterschreiben

---

## Nach dem Tag

- [ ] Custody-Bestätigung innerhalb von 48 Stunden von allen fünf Inhabern
- [ ] Notarpaket-Eingang innerhalb von 7 Tagen bestätigt
- [ ] `docs/runbooks/release.md` als Trockenlauf für das Studienende terminiert
- [ ] Zeremonienprotokoll in den Trial Master File

---

## Abbruchkriterien

- Fehldruck einer Karte und keine saubere Neuversiegelung möglich → Zeremonie abbrechen,
  neuen Termin, neues SEK
- Commitment nicht unabhängig verankert → Zeremonie gilt als nicht abgeschlossen
- Eine Person fehlt oder ist nicht eindeutig identifiziert → nicht starten
- HSM meldet unerwartete Version oder fremden Grant → sofort stoppen, Vorfall melden

## Häufige Fehler

| Fehler | Folge |
|---|---|
| Karten mit dem Drucker, der sie erzeugte, „kurz kopiert" | Anteil leakt, unbemerkt |
| Commitment nur im Dashboard | keine unabhängige Prüfung bei der Freigabe |
| Zwei Custodians in derselben Verwaltung | ein Einbruch liefert zwei Anteile |
| Anleitung ohne Trockenlauf | Fehler zeigt sich erst 2033 |
| Protokoll nachträglich „aufgeräumt" | Beweiswert weg |
