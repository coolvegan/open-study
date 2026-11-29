# Projektbeurteilung: Zuschnitt, Bedingungen, Gates

Zwei unabhängige Projekt-Perspektiven — einer für den Weg, einer gegen das Risiko — haben
dieselben Dokumente gelesen. Das Ergebnis ist kein Kompromiss, sondern eine Verengung.

**Kurzfassung:** Das Projekt ist als interventionelles Doppelblind-EDC für einen
Einzelentwickler nicht tragfähig. Als observatives Erfassungssystem mit Papier-Fallback,
einem Zentrum und einem benannten Fach-Mitverantwortlichen ist es ein reales Produkt.
Der Unterschied ist nicht Mut, sondern Zuschnitt.

---

## 1. Worin beide übereinstimmen

1. **Die Spezifikation ist gut — und gefährlich.** Sie erzeugt den Eindruck, das Produkt
   sei zu 70 % fertig. Es sind 0 %. Die Qualität der Papiere erhöht die Fallhöhe, sobald
   jemand nach dem Validierungsplan fragt.
2. **Der erste Partner ist kein Sponsor, sondern ein Prüfarzt** mit einer
   Investigator-initiierten Studie (IIT).
3. **Das eigentliche Produkt ist nicht das EDC, sondern das patientenseitige Tagebuch**
   plus ein sauberer Export in das System, das das Zentrum schon hat (meist REDCap).
4. **Die Freigabe dauert Monate, der Code Wochen.** Beides muss parallel laufen.
5. **Ohne schriftliche Zusage eines Zentrums ist alles Weitere Papier.**

## 2. Wo sie sich widersprechen — und was daraus folgt

| Streitpunkt | Fürsprecher | Risiko | Synthese |
|---|---|---|---|
| **Zuschnitt** | MVP = ePRO + Export, Rest später | interventionelles Doppelblind-EDC ist für einen Einzelnen nicht rettbar | **Stopp für den vollen Zuschnitt, Go für den reduzierten** |
| **Blinding/Notar** | können später kommen | sind der Kern der Haftung und des Scheiterns | **aus Phase 1 heraus, nicht „später" — gestrichen** |
| **Schlüsselversprechen** | „technisch nicht verfügbar" | wer drei Karten hat, rekonstruiert offline | **Zusicherung korrigieren: organisatorisch kontrolliert, protokolliert, offline rekonstruierbar** |

## 3. Der reduzierte Zuschnitt

| Bleibt | Fällt für Phase 1 weg | Kommt erst ab Gate 3 |
|---|---|---|
| kanonisches Schema, Versionierung, Validierung | Doppelblind, IWRS | Notar, Shamir, SEK |
| Append-only-Events, Audit-Trail | Poolweg, Sponsor-Konsole | TTP-Dienst |
| PWA mit Offline-Queue, QR-Enrollment | Papier-QR-Rückkanal | FHIR |
| Site-Konsole: Liste, Vollständigkeit, Query-Notiz | Mehrsprachigkeit | ISO 27001 |
| ODM-Export + Roundtrip gegen REDCap | HSM-Zeremonie | Pen-Test |
| Pseudonymvergabe durch das Zentrum, Mapping im Prüfarztordner | Break-Glass, Custody-Karten | Multi-Site |
| TOMs, Löschkonzept-Entwurf, Restore-Nachweis | jede Interpretation von Werten (MDR-Grenze) | Länderkonfiguration |

**System of Record bleibt zunächst das Zentrum.** Studytech ist Zulieferer, nicht
Verantwortlicher für die gesamte Studie. Das ist der entscheidende rechtliche und
kommerzielle Unterschied.

## 4. Fünf Mindestbedingungen (prüfbar, nicht verhandelbar)

1. **Scope-Cut schriftlich:** erste Studie observativ/Register, ein Zentrum, keine
   Prüfsubstanz, keine Randomisierung. Nachweis: Zusage des Zentrums.
2. **Benannter Fach-Mitverantwortlicher:** GCP/CSV, bezahlt, unterschriftsberechtigt für
   DSFA, MDR-Memo und Validierungsplan. Nachweis: Vertrag und Name im Dokument.
3. **Juristisches Gutachten** zu Rechtsgrundlage, TTP-Rolle und notarieller Verwahrung —
   für ein Land, vor Phase 1. Nachweis: Gutachten, kein selbstgeschriebenes Memo.
4. **Validierung ab Tag 1:** jede Funktion mit Anforderungs-ID, Risikoakte und Testevidenz.
   Ein externer Prüfer müsste den Ordner lesen können.
5. **Ehrliche Key-Story:** „technisch unmöglich" wird gestrichen. Nachweis: geänderte Spec
   und geänderter Protokolltext.

Ohne 1 und 2 bleibt es bei „keine Zeile Produktionscode an Patientendaten".

## 5. Gates

| Gate | Zeitpunkt | Bedingung | Wenn nicht erreicht |
|---|---|---|---|
| **1 — Bedarf** | Tag 60 | schriftliche Interessenbekundung eines namentlichen PI + Zentrums für eine benannte, unverblindete Studie; Blank-CRF liegt vor | Produktpfad stoppen, nur Auftragsarbeit |
| **2 — Freigabe** | Tag 150 | Ethikvotum, DSFA-Review, 10 Patienten über 4 Wochen, ≥ 90 % Vollständigkeit, 0 Datenverlust, Export akzeptiert | No-Go, wenn Auflagen das Budget sprengen |
| **3 — Zahlung** | Monat 12 | ein zahlender Vertrag ≥ 3.000 € oder zweite Studie mit LOI | kein Produktgeschäft |

**Harte Abbruchkriterien aus dem Risiko-Gutachten:**

- **30 Tage:** kein benannter klinischer/regulatorischer Mitverantwortlicher, kein
  schriftlicher Scope → Stopp.
- **90 Tage:** kein vertikaler Durchstich (ein Formular, offline, Sync, Export,
  Audit-Trail), der von einem Nicht-Entwickler bedient wurde → Stopp.
- **180 Tage:** kein Ethik-Vorantrag, kein Pilotvertrag, kein zweiter Operateur → Stopp.

## 6. Was in den Specs falsch war (korrigiert)

| Behauptung | Problem | Korrektur |
|---|---|---|
| `safety_contact` sei „nicht widerrufbar" | Einwilligung ist nach Art. 7 Abs. 3 jederzeit widerrufbar | Safety-Follow-up braucht eine **andere** Rechtsgrundlage (rechtliche Pflicht, lebenswichtige Interessen), keine unbefristete Einwilligung |
| Break-Glass „2 von 5" | widerspricht der Schwelle 3 von 5 | es bleibt bei 3 von 5; Notfall ist derselbe Pfad mit beschleunigtem Verfahren |
| „Zertifikats-Pinning in der PWA" | im Browser nicht implementierbar | ersetzt durch HSTS, CSP, SRI und kurze Zertifikatslebensdauer |
| „Der SEK ist technisch nicht verfügbar" | drei Papierkarten rekonstruieren offline | „organisatorisch kontrolliert, protokolliert, offline rekonstruierbar" |
| „Kein MDR-Produkt, also kein QMS" | zwei verschiedene Regime | Validierung nach ICH E6 / Annex 11 bleibt Pflicht, unabhängig von der MDR-Frage |
| TTP als „neutraler Vermittler" | pseudonymisierte Daten bleiben personenbezogen | TTP ist Verantwortlicher oder Auftragsverarbeiter mit eigener DSFA-Pflicht |
| Crypto-Shredding „sofort" | kollidiert mit Aufbewahrungspflichten für Einwilligung und SAE-Quellen | Shredding nur nach dokumentierter Prüfung der Aufbewahrungspflichten |

## 7. Was du selbst lernst und was du niemals selbst machst

**Selbst lernen (Leseverständnis, nicht Zertifizierung):** DSGVO Art. 9 und 35, ICH E6
in Grundzügen, ALCOA+, Annex 11 / 21 CFR Part 11, ODM/CDISC, Validierungsdenken
(Anforderung → Test → Nachweis), Bedrohungsmodellierung, Verträge lesen.

**Niemals selbst:** DPO-Funktion, abschließende MDR-Einordnung, Ethikantrag als allein
Verantwortlicher, QMS-Zertifizierungsaussage, Pen-Test-Selbstbescheinigung, alleiniger
Schlüsselverwahrer, Safety-Bewertung, Rechtsberatung.

## 8. Zur Frage der Kompetenz

Die Lücke ist keine Wissenslücke, sondern eine Rollenlücke. Die Architektur verlangt
TTP-Admin, Betrieb, Safety, Custodian und Freigabe — fünf Rollen, die in einem
Ein-Personen-Projekt niemand besetzen kann. Deshalb sind Zwei-Personen-Regeln in den
Dokumenten derzeit eine Fiktion mit Audit-Eintrag.

Das ist behebbar, aber nicht durch mehr Lernen, sondern durch **Rollen von außen** und
einen Zuschnitt, der ohne sie auskommt. Der Papierteil der Spec ist dabei der stärkste
Teil, nicht der schwächste: Papier ist der Betriebsmodus, den ein kleines Zentrum
wirklich braucht.

## 9. Nächster Schritt

1. Scope-Entscheidung schriftlich festhalten (Indikation, Land, Studientyp, ein Zentrum).
2. Zehn Gespräche mit PIs/KKS führen, Blank-CRF besorgen.
3. Fach-Mitverantwortlichen und Juristen ansprechen — bevor die nächste Zeile Code
   entsteht.
4. Erst dann: vertikaler Durchstich mit einem Formular.

Bis Gate 1 gilt: **keine Patientendaten, kein Produktivbetrieb.**
