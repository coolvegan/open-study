# Rollenmodell

Zweck: benennen, welche Sitze es gibt, wer sie besetzt, was passiert, wenn sie leer
bleiben — und welche Rolle der Gründer verantworten darf.

**Grundsatz:** Eine Rolle ist eine Funktion, keine Person. Wer zwei Rollen hat, handelt
in jeder Rolle getrennt (eigene Sitzung, eigener Audit-Eintrag). Wer eine Rolle
abzeichnet, die er ausübt, hat keine Prüfung, sondern eine Unterschrift.

---

## 1. Die Sitze

| Sitz | Aufgabe | Gründer? | Beleg, dass er besetzt ist | Wenn leer |
|---|---|---|---|---|
| **Technische Leitung** | Architektur, Krypto, Code, Betrieb | **ja** | Repo, Spezifikation, Tests | nichts läuft |
| **Product Owner** | Scope, Prioritäten, Abnahme | **nur mit klinischer Gegenzeichnung** | unterschriebene Scope-Entscheidung | Scope driftet zum vollen EDC, Gate 1 rutscht |
| **Klinischer Sponsor / PI** | Protokoll, medizinische Verantwortung, Ethik | **nein** | namentliche Zusage, Ethikantrag | keine Studie, kein Datensatz |
| **Regulatory / QA** | Validierungsplan, SOPs, Abweichungen | **nein** | Vertrag + Name im Dossier | Validierung wird Selbstbescheinigung |
| **DPO / DSFA** | Rechtsgrundlage, Löschkonzept, Freigabe | **nein** | Gutachten oder Bestellung | Verarbeitung ohne Grundlage, Ethik lehnt ab |
| **Safety** | AE/SAE-Bewertung, Fristen | **nein** | benannte ärztliche Person | SAE bleibt liegen |
| **Betrieb mit Zwei-Personen-Regeln** | Custody, Freigabe, Restore | **nein, allein** | zweiter Operateur benannt | „3 von 5" ist Fiktion mit Audit-Eintrag |
| **Statistik** | Analyseplan, Auswertung | **nein** | Vertrag, Analyseplan | keine belastbare Auswertung |
| **Supply-Chain-Prüfer** | Freigabe von Abhängigkeiten und Releases | **nein** | benannte Person mit Merge-Recht, Vertretung | Lockfile-Review wird Selbstbescheinigung |
| **Geschäftsführung / Haftung** | Verträge, Versicherung, Finanzen | **ja** | Gewerbe, Police | persönliche Haftung ohne Deckung |

---

## 2. Was der Gründer verantworten darf

**Ja:**

- Technische Leitung: Architektur, Speicherformat, Kryptokonzept, Code, Tests, Verifier
- Product Owner **nur zusammen mit einer klinischen Gegenzeichnung** — nicht allein
- Geschäftsführung und Verträge
- Betrieb **ausüben**, solange ein zweiter Operateur existiert

**Nein:**

- klinischer Sponsor, PI
- Regulatory-/QA-Freigabe
- DPO-Funktion
- Safety-Bewertung
- Rechtsberatung
- alleinige Schlüsselverwahrung
- Notar

Das sind **Unabhängigkeitsanforderungen**, keine Lernlücken. Ein Entwickler, der seine
eigene Validierung abzeichnet, hat keine Validierung. Ein Betreiber, der seine eigene
DSFA prüft, hat keine DSFA.

---

## 3. Entscheidungsrechte (vereinfacht)

| Entscheidung | Technische Leitung | Product Owner | Klinischer Sponsor | QA | DPO |
|---|---|---|---|---|---|
| Speicherformat | **entscheidet** | informiert | – | prüft | – |
| Scope Phase 1 | berät | **entscheidet** (mit Klinik) | **muss zustimmen** | – | – |
| Ethikantrag | liefert Technikteil | koordiniert | **verantwortet** | – | – |
| Validierungsplan | liefert Evidenz | – | – | **gibt frei** | – |
| DSFA | liefert TOMs | – | – | – | **gibt frei** |
| Einsatz an Patientendaten | – | **entscheidet** | **muss zustimmen** | **muss freigeben** | **muss freigeben** |

**Regel:** Kein Einsatz an Patientendaten ohne alle vier Zustimmungen. Fehlt eine, ist
die Antwort Nein — nicht „wir schauen mal".

---

## 4. Der unbesetzte Sitz, der dich betrifft

Du hast nicht die Rolle „Product Owner mit klinischer Gegenzeichnung". Du hast die
technische Rolle. Der Unterschied ist nicht Status, sondern Haftung: Der Product Owner
entscheidet, **was** gebaut wird und **wann** es rausgeht; die technische Leitung
entscheidet, **wie** es gebaut wird und **ob** es technisch trägt.

Solange der PO-Sitz faktisch von dir allein ausgefüllt wird, entscheidest du über Dinge,
für die die Gegenzeichnung fehlt — Scope, Studientauglichkeit, Freigabe. Das ist der
Punkt, an dem „mir fehlt die Rolle" wörtlich stimmt.

**Minimalbesetzung, um den PO-Sitz zu schließen:**

1. eine namentliche klinische Person, die Scope-Entscheidungen gegenzeichnet
2. eine schriftliche Scope-Entscheidung (Indikation, Land, Studientyp, ein Zentrum)
3. ein benannter zweiter Operateur für Betrieb und Custody

Ohne diese drei bleibt der PO-Sitz offen — und damit auch Gate 1.

---

## 5. Was intern entschieden wird

Siehe `decisions.md` §4. Kurzfassung: Technik, Formate, Krypto, Betrieb und intern
aufkommende Fachfragen entscheidet die technische Leitung, dokumentiert als `I-`-Eintrag
mit Restrisiko. Studientauglichkeit, Rechtsgrundlage, Datenschutzfreigabe, klinische
Bewertung, Geld und Besetzung bleiben bei den dafür vorgesehenen Rollen (`O-`Einträge).

**Grenze:** Die interne Entscheidungsfreiheit endet an Gate 1. Keine Patientendaten ohne
die drei Nachweise aus §4.

## 6. Was das für die Projektbeurteilung bedeutet

Die Rollenlücke ist nicht durch mehr Lernen zu schließen, sondern durch drei
Unterschriften und einen Vertrag. Deshalb steht im Projektassessment:

> Ohne benannten Fach-Mitverantwortlichen und juristisches Gutachten: keine Patientendaten.

Das ist keine Bürokratie, sondern die Bedingung, unter der die technische Arbeit
überhaupt einen Zweck hat.
