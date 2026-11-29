# Reifegrad der Spezifikation

> **Umsetzungsstand 2026-11-29 (nach diesem Gutachten):** `docs/requirements.md`
> angelegt (100 Anforderungen mit IDs, Abnahme, Prüfmethode). Drift D1–D12 bereinigt. Die Bewertung unten ist der Stand **vor** diesen
> Änderungen und bleibt als Momentaufnahme stehen.

Zwei Produktmanager haben dieselbe 12-Kategorien-Matrix unabhängig ausgefüllt. Die
Differenz (37 zu 28 von 60) ist keine Meinungsverschiedenheit über den Inhalt, sondern
über die Messlatte: „reif für den nächsten Schritt" gegen „reif als Anforderungsdokument".

**Konsens:** Die Spezifikation ist ein gutes Design- und Argumentationspapier. Sie ist
**kein prüfbares Anforderungsdokument**. Reif ist sie für Gate-1-Gespräche und den
Format-Spike; nicht reif für die erste Zeile Code am Ingestion-Pfad, in keinem Fall für
Produktivbetrieb.

---

## 1. Scorecard

| # | Kategorie | Pro | Kontra | Einordnung |
|---|---|---:|---:|---|
| 1 | Scope, Ziele, Nicht-Ziele | 4 | 3 | Zuschnitt klar, aber über drei Dokumente widersprüchlich |
| 2 | Rollen, Stakeholder, Rechte | 4 | 4 | stärkste Stelle — aber alle Sitze unbesetzt |
| 3 | Funktionale Anforderungen | 3 | 2 | Verhalten erzählt, keine IDs, keine Akzeptanzkriterien |
| 4 | Datenmodell, Semantik | 4 | 3 | Schema gut, widerspricht aber den eigenen Invarianten |
| 5 | Schnittstellen, Formate | 2 | 2 | Endpunkt-Abriss, kein Fehlervertrag, keine Mappings |
| 6 | Sicherheit, Kryptografie | 4 | 3 | stärkster technischer Teil, aber ohne Testvektoren |
| 7 | Datenschutz, Recht | 3 | 2 | Konzepte ja, DSFA/Gutachten/Fristen nein |
| 8 | Klinik, Regulatorik | 2 | 2 | Normen benannt, kein Validierungsplan, kein Protokoll |
| 9 | Betrieb | 3 | 2 | Runbooks ja, RTO/RPO/SLO/On-Call nein |
| 10 | Test, Abnahme, Traceability | 2 | 1 | 12 Negativtests, aber keine Requirement→Test-Kette |
| 11 | Projektführung | 2 | 2 | Gates ja, Budget/Personal/Termine nein |
| 12 | Nachvollziehbarkeit | 4 | 2 | gut verlinkt, aber **null Commits**, keine Dokument-IDs |
| | **Summe** | **37** | **28** | |

**Lesart:** Alles über 3 ist belastbar. Alles unter 3 ist der Grund, warum man noch nicht
baut. Die Kategorien 5, 8 und 10 sind in beiden Gutachten schwach — dort liegt der
eigentliche Nachholbedarf.

---

## 2. Verdikt nach Meilenstein

| Meilenstein | Reif? | Begründung |
|---|---|---|
| **Gate 1 fahren** | **ja** | Stakeholder-Map, Rollenmatrix und Scope-Cut sind die richtigen Werkzeuge |
| **Gate 1 bestehen** | **nein** | es fehlen die drei Nachweise: Scope-Seite, Blank-CRF, namentlicher PI |
| **Format-Spike (ADR 0001 §7)** | **ja** | synthetische Daten, Abnahmekriterien definiert, Tamper-Matrix konkret |
| **Vertikaler Durchstich** | **nein** | Formular, Anforderungs-IDs und Schlüsselentscheidung fehlen |
| **Produktivbetrieb** | **nein** | DSFA, Validierungsplan, Consent-Texte, NFR, Rollenbesetzung |

Die Grenze verläuft exakt zwischen Format-Spike und erster Zeile am Ingestion-Pfad.

---

## 3. Blockierende Lücken (fünf)

1. **Keine Unterschriften, keine Namen.** Gate 1 verlangt Scope-Entscheidung, PI-Zusage
   und Blank-CRF. `roles.md` §4 nennt die drei fehlenden Nachweise selbst.
2. **Kein beschlossener Phase-1-Scope.** Der reduzierte Zuschnitt steht als Prosa in drei
   Dokumenten, die sich beim Notar widersprechen. Ohne unterschriebenen Ein-Seiter baut
   der Spike gegen den falschen Umfang.
3. **Keine Anforderungs-IDs.** `spec.md` §10.7 fordert einen Katalog „ab Tag 1"; §17 prüft
   den vollen Ausbau. Es gibt kein Abnahmekriterium, das zu Phase 1 passt.
4. **Kein erstes Formular.** Ohne Blank-CRF ist das Datenmodell ungetestet — und das
   teuerste Risiko (`item_oid`-Mapping) bleibt unsichtbar.
5. **Keine Entscheidung „HSM oder nicht".** ADR 0001 schließt die Zeremonie für Phase 1
   aus, `key-management.md` und `ceremony.md` setzen sie voraus.

**Nicht blockierend** für Gate 1 und Spike: DSFA, juristisches Gutachten, ISO 13485,
Pen-Test. Sie gehören zu Gate 2. Diese Grenze nicht verwischen.

---

## 4. Drift und Widersprüche

| # | Widerspruch | Auflösung |
|---|---|---|
| D1 | **Phase-1-Notar:** Assessment streicht ihn, `spec.md` §13 verlangt Zeremonie, ADR 0001 „nicht gebaut" | Phase 1 ohne Notar/SEK; §13 korrigieren |
| D2 | **Container:** README sagte SQLCipher, ADR-Nachtrag sagt tar + NDJSON | **erledigt** (README korrigiert) |
| D3 | **Zwei Wraps vs. kein SEK:** §5.2 lehnt Insert ohne `analysis`-Wrap ab | Phase 1: ein Wrap; `analysis` optional, ab Gate 3 Pflicht |
| D4 | **Rotation:** §7.3 „jährlich" gegen §14/`key-management` „quartalsweise" | quartalsweise, eine Stelle |
| D5 | **Restore:** „quartalsweise" gegen `key-management` „monatlich" | monatlich automatisch, jährlich menschlich |
| D6 | **Custody:** „zwei Umschläge beim Notar" gegen „ein Anteil pro Organisation" | ein Anteil pro Organisation, fünf Inhaber |
| D7 | **Identität/Messung:** §4 behauptet Trennung, Matrix gibt sie am Zentrum zu | §4 ehrlich formulieren, wie die Matrix |
| D8 | **Schema vs. Invarianten:** `revises_event_id`, `knowledge_time`, `supersedes`, Audit-Tabelle fehlen | Schema nachziehen |
| D9 | **Abnahme:** §17 prüft Zwei-Zentren-Betrieb, Phase 1 schließt ihn aus | §17 in Phase-1- und Ziel-Abnahme trennen |
| D10 | **DSFA:** §10.4 verweist auf `docs/dpia/`, Verzeichnis existiert nicht | **erledigt:** Gerüst angelegt (`docs/dpia/README.md`) |
| D11 | **Dokumentenlenkung:** ISO-Abbildung verweist auf Git, es gibt null Commits | **erledigt:** erster Commit `ebacb6a` |
| D12 | **Crypto-Shredding:** „ab Tag 1" gegen „nach Prüfung der Aufbewahrungspflichten" gegen „24 h wirksam" | Stufenmodell: sperren sofort, shreddern nach Prüfung |

---

## 5. Minimaler Fix

| # | Maßnahme | Aufwand | Wirkung |
|---|---|---|---|
| 1 | **Phase-1-Scope als Ein-Seiter**, unterschrieben | 2 h + Termin | beendet D1–D3 |
| 2 | **Anforderungskatalog v0.1** (40 Anforderungen des Durchstichs, je ID + Akzeptanzkriterium + Test-ID) | 1–2 PT | macht §17 ableitbar |
| 3 | **Blank-CRF → kanonisches Schema** (Items, Typen, Bereiche, Skip-Logik) | 1–2 PT (mit Zentrum) | Gate-1-Evidenz, testet das Datenmodell |
| 4 | **`docs/dpia/` real anlegen**: DSFA-Skelett, Löschfristen je Klasse K1–K10, eConsent-Text v1 | 2–3 PT | Gate 2 vorbereitet |
| 5 | **Betriebs-SLI-Blatt**: RTO/RPO, Verfügbarkeit, Offline-Grenzen, Monitoring, Incident-Klassen | 1 PT | beendet D4, D5, D9 |
| 6 | **Drift-Bereinigung D1, D3–D12** | 2–3 h | drei Wahrheiten werden eine |
| 7 | **Erster Git-Commit** mit Dokument-IDs und Eigentümern | 30 min | Dokumentenlenkung existiert wirklich |

Punkte 6 und 7 kosten fast nichts und beseitigen die Hälfte der Befunde. Punkt 1 ist der
einzige, der eine Unterschrift braucht — und der einzige, der Gate 1 wirklich öffnet.

---

## 6. Was die beiden Gutachter trotz allem loben

- `project-assessment.md` §3–5: der Scope-Cut und die harten Stopp-Kriterien
- `roles.md` §3: die Entscheidungsmatrix mit vier Zustimmungen
- `access-matrix.md` §4/§8: Zweckbindung, Grant-Modell, zwölf Negativtests
- `storage-model.md` §3.3/§3.4 und ADR 0001 §7: Nonce-Regeln, Merkle, Anker, Tamper-Matrix
- `spec.md` §7.1–7.3: Bedrohungsmodell und Schlüsselhierarchie

Das ist der Teil, der bleibt. Der Rest ist Fleißarbeit.
