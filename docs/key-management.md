# Schlüsselverwaltung: kinderleicht und trotzdem hart

Ziel: Eine Study Nurse, ein Prüfarzt und ein kleiner IT-Betrieb sollen Schlüssel weder
sehen noch halten noch verstehen müssen — und trotzdem soll kein einzelner Mensch, kein
Dienst und kein Backup allein an die Daten kommen.

Die zentrale Einsicht aus dem Widerspruch: **Einfachheit darf nicht durch Verstecken
entstehen.** Eine grüne Ampel, die sich selbst bewertet, ist kein Sicherheitsnachweis.
Deshalb gilt:

> Der Mensch bedient **Rituale**, nicht Schlüssel. Die Kryptografie liegt außerhalb der
> Anwendung (HSM/KMS). Die Anwendung darf Schlüssel benutzen, aber nie besitzen.

---

## 1. Die vier Rituale

| Ritual | Wann | Dauer | Wer | Häufigkeit |
|---|---|---|---|---|
| **Zeremonie** | Studienstart | 45 Min | IT + Prüfarzt + Zeuge | einmal |
| **Rotation** | automatisch | 0 Min (Job) | niemand | quartalsweise |
| **Freigabe** | Studienende | 1 Arbeitstag | Sponsor + Prüfarzt | einmal |
| **Übung** | jährlich | 2 Std | IT + ein Custodian | einmal pro Jahr |

Alles andere ist kein Ritual und hat keine Oberfläche. Es gibt keinen Menüpunkt
„Schlüssel exportieren", keine Versionsauswahl und keinen manuellen Re-Wrap.

---

## 2. Was die Ampel wirklich misst

Die Ampel ist **kein Selbstbericht des Jobs**. Sie speist sich aus vier unabhängigen
Quellen:

| Segment | Quelle | Grün heißt |
|---|---|---|
| **Schlüssel** | signierte HSM-/KMS-Logs | aktive Version aktiv, keine abgelaufene Version im Schreibpfad |
| **Wraps** | Datenbankzählung | jeder Patient hat `ops` **und** `analysis`, keine Lücke |
| **Canary** | täglicher Entschlüsselungstest | ein Referenzdatensatz ist mit der aktuellen Version lesbar |
| **Custody** | Custody-Landkarte | alle fünf Inhaber bestätigt, kein Nachfolger offen |

Zusätzlich: **Stale-Erkennung**. Meldet eine Quelle länger als 26 Stunden nichts, wird
die Ampel grau, nicht grün. Ein Test, der nicht gelaufen ist, ist kein bestandener Test.

---

## 3. Zeremonie (einmal, 45 Minuten)

**Vorbereitung:** Rollen und Custodian-Namen stehen vorher fest (Custody-Landkarte,
Abschnitt 7). Das HSM ist eingerichtet, das Notarpaket vorbereitet.

1. IT startet den Setup-Modus. Das HSM erzeugt Operations-KEK und SEK; die Anwendung
   erhält nur einen Grant, nie das Schlüsselmaterial.
2. Das SEK wird 3 von 5 aufgeteilt. Der Dienst druckt fünf Karten und ein Notarpaket,
   jede Karte mit Index, Threshold, Prüfsumme und einseitiger Anleitung.
3. **Vier-Augen-Packen:** Ein zweiter Mensch gleicht jede Karte gegen den Prüfzettel ab,
   siegelt die Umschläge mit nummerierten Siegeln und vergibt die Paketnummer.
4. **Unabhängiger Anker:** `SHA-256(SEK)` und die Paketnummer gehen ins Studienprotokoll
   und in die Sponsor-Akte — nicht nur ins Dashboard.
5. Canary anlegen, entschlüsseln, Hash protokollieren. Setup-Modus schließen, Ampel grün,
   Kartenkopien und Entwürfe vernichten.

**Regel:** Kein Schritt ohne Zeugen. Die Zeremonie ist der einzige Moment, in dem
Schlüsselmaterial existiert — danach nie wieder im Klartext außerhalb des HSM.

---

## 4. Rotation (automatisch, ohne Menschen)

Rotation ist **additiv, idempotent und ohne Rollback des Zeigers**.

```
Zustand:  active(v3)  ──rewrap──▶  active(v4), read(v3)
                                    │
                          Vollständigkeit geprüft
                                    ▼
                          active(v4), escrow(v3)   [v3 offline]
```

1. Der Scheduler meldet „Rotation fällig"; das HSM erzeugt `v4`.
2. Der Job verpackt alle `subject_dek` neu. Dual-Read ist aktiv: `v3` bleibt lesbar,
   neue Schreibvorgänge nutzen `v4`.
3. Nach Abschluss prüft der Job drei Dinge: Wrap-Zahl vollständig, Canary lesbar,
   keine Fehler im Audit. Erst dann wird `v3` auf `read-only` gesetzt.
4. Nach einer Karenzzeit (30 Tage) wandert `v3` in den Offline-Escrow — nie vorher.
5. Bricht der Job ab: **anhalten, beide Versionen behalten, Ticket.** Es gibt keinen
   Zeiger-Rollback; ein halber Re-Wrap ist ein gültiger Zwischenzustand, ein
   zurückgedrehter Zeiger nicht.

**Was Rotation nicht ist:** kein Widerruf. Bereits exfiltrierte Daten bleiben mit der
alten Version lesbar. Rotation begrenzt den Zeitraum, nicht den Schaden.

**Rhythmus:** Operations-KEK quartalsweise, automatisch. Der SEK wird **nicht** rotiert;
er wird nur bei Custodian-Wechsel neu versiegelt.

---

## 5. Freigabe (Studienende, ein Arbeitstag)

Der Klick ist eine Autorisierung, keine Kryptografie — deshalb liegt die Kryptografie
darunter im HSM.

1. Sponsor und Prüfarzt beantragen mit Zweck und Umfang; der Antrag erzeugt einen
   `request_hash`.
2. Jede Person erteilt **ihren eigenen KMS-Grant** für genau diesen `request_hash`.
   Zwei Grants, zwei Identitäten, zwei Rollen. Der Dienst kann keinen Grant selbst
   erzeugen.
3. Das HSM rekonstruiert das SEK aus drei Shares (Custodian-Sitzung) oder öffnet das
   Notarpaket; die Anwendung erhält für 60 Minuten einen Grant auf `Wrap_analysis`.
4. Export erzeugen, Hash protokollieren, Übergabe quittieren, Grant verfällt.
5. `release_event` schreiben, Shares zurück versiegeln, Protokoll abschließen.

**Missbrauchsschutz:** Ein Grant ist an den `request_hash` gebunden. Wird der Antrag
zwischen Klick und Ausführung verändert, ist der Grant ungültig. Re-Authentifizierung
ist Pflicht (Passkey, nicht Passwort).

---

## 6. Notfall (Break-Glass neu gedacht)

Ein versiegeltes Paket mit Ablaufdatum ist eine dauerhafte Hintertür mit Wunschzettel.
Deshalb gibt es **keine Kopie des SEK**. Der Notfallpfad ist:

1. **3 von 5 plus zwei Rollen.** Drei Custodian-Shares plus Sponsor- und Prüfarzt-Grant —
   dieselbe Schwelle wie die reguläre Freigabe, nur mit anderem Anlass. Es gibt keine
   reduzierte Schwelle und keine Kopie des SEK.
2. **Zeitfenster:** Der Grant gilt 60 Minuten und nur für einen benannten Export.
3. **Einmaligkeit:** Jede Notöffnung erzeugt einen Vorfall. Danach: Re-Key des
   Operations-KEK, Review, Meldung an den Notar, neues versiegeltes Paket.
4. **Kein „der Notar ist nicht erreichbar“ als Dauerzustand.** Ist der Notar länger als
   30 Tage nicht bestätigt, eskaliert die Custody-Ampel und die Studienleitung muss
   einen Nachfolger benennen.

---

## 7. Custody-Landkarte

Ohne Namen, Orte und Nachfolger ist „3 von 5" nur eine Zahl.

| Feld | Inhalt |
|---|---|
| Custodian | Name, Rolle, Organisation |
| Anteil | Index 1–5 |
| Ort | Gebäude, Raum, Tresor/Schließfach |
| Siegelnummer | fortlaufend, im Protokoll |
| Nachfolger | benannte Person, eingewiesen |
| Bestätigung | Datum der letzten Sichtprüfung |
| Austritt | Rückgabe- oder Vernichtungsprotokoll |

**Verteilung:** fünf Inhaber in fünf Organisationen, ein Anteil pro Person. Zwei Shares
in derselben Verwaltung sind ein Share. Wer die Anteile hält, prüft nicht die
Freigabevoraussetzungen — diese Prüfung liegt bei einer getrennten Stelle.

**Jährlicher Trockenlauf:** mit einem Dummy-Secret, echtem Ablauf und echter Anleitung.
Wer die Karte falsch herum liest, merkt es dann — nicht 2033.

---

## 8. Disaster Recovery

| Test | Rhythmus | Was er beweist |
|---|---|---|
| Automatischer Restore in isolierte Umgebung | monatlich | Backup ist vollständig |
| Canary-Entschlüsselung über den **echten** Escrow-Pfad | monatlich | Schlüssel sind benutzbar |
| Menschliche Übung mit Karten und Notar | jährlich | Der Notfall funktioniert ohne die Plattform |
| Absichtlich fehlschlagender Test | jährlich | Der Alarm funktioniert |

Der letzte Punkt ist der wichtigste: Ein Alarm, der nie ausgelöst wurde, ist eine
Behauptung.

---

## 9. Was wir bewusst nicht bauen

| Nicht bauen | Grund |
|---|---|
| Schlüssel-Export in der Oberfläche | jeder Export ist eine Kopie außerhalb der Kontrolle |
| Zeiger-Rollback bei Rotation | erzeugt zwei Wahrheiten; anhalten ist sicherer |
| Durchschnitts-Ampel aus Job-Status | Selbstbericht, kein Nachweis |
| Break-Glass-Kopie des SEK | dauerhafte Hintertür |
| Rein papierenes Notarpaket ohne Hash-Anker | nicht prüfbar, wenn es zählt |
| Rotation als „Ereignis mit Downtime" | findet dann nicht statt |

---

## 10. Kennzahlen

1. **Rotation ohne Ticket:** 100 % der Quartalsrotationen laufen ohne menschlichen
   Eingriff; Medianzeit bis „grün" unter 24 Stunden.
2. **Freigabe ohne IT:** über 90 % der Freigaben ohne Telefonat oder Ticket; Antrag bis
   Export unter einem Arbeitstag.
3. **Canary:** 365 von 365 Tagen erfolgreich entschlüsselt.
4. **Custody:** 5 von 5 Bestätigungen, keine älter als 12 Monate.
5. **Übung:** 12 von 12 Monatstests, 1 von 1 Jahresübung, 1 von 1 Fehlalarm-Test.

---

## 11. Die fünf Sätze, die bleiben

1. **Der Mensch bedient Rituale, nicht Schlüssel.**
2. **Das HSM besitzt, die Anwendung benutzt, der Mensch bestätigt.**
3. **Rotation ist additiv — anhalten statt zurückdrehen.**
4. **Papier braucht einen digitalen Anker, sonst ist es nur Papier.**
5. **Jede Nutzung eines Notfallpfads ist ein Vorfall, kein Betriebsmodus.**
