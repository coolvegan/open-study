# Entscheidungsregister

Alle Entscheidungen, die das Projekt bisher tragen. Jede ist **umkehrbar**, sofern nicht
anders markiert. Die intern getroffenen Entscheidungen sind mit **intern** markiert: Sie
wurden ohne Rückfrage entschieden, um das Projekt entscheidungsfähig zu halten, und können
von dir jederzeit überstimmt werden.

Legende: **E** = extern entschieden (du / Auftrag) · **I** = intern entschieden (Rollen
unten) · **O** = offen, blockiert

---

## 0. Die Rollen der internen Dialektik

Für jede intern entschiedene Frage treten drei Rollen auf. Sie sind bewusst als Personen
gedacht, nicht als Prinzipien, damit ein echter Widerspruch entsteht.

| Rolle | Auftrag | Interesse |
|---|---|---|
| **Produktleitung (PL)** | Nutzen, Einfachheit, Zeit bis zur ersten Studie | will bauen, nicht verwalten |
| **Risiko & Recht (RR)** | Haftung, Datenschutz, Auditfestigkeit | will nichts Unbelegbares |
| **Technik & Betrieb (TB)** | Umsetzbarkeit, Betriebslast, Reversibilität | will nichts, was niemand warten kann |

Entscheidungsregel: Die Synthese muss **alle drei** Bedenken adressieren. Lässt sich ein
Bedenken nicht ausräumen, wird es als Restrisiko im Register geführt — nicht weggelassen.

---

## 1. Entscheidungen (Übersicht)

| ID | Entscheidung | Typ | Umkehrbar |
|---|---|---|---|
| E-01 | Reduzierter Phase-1-Zuschnitt: observativ, ein Zentrum, kein Blinding/Notar/TTP | E | ja, mit Neuaufwand |
| E-02 | Kein npm, kein TypeScript; Vanilla JS, WASM später | E | ja |
| E-03 | Nur Rust und Go, kein Python | E | ja |
| E-04 | AES-256 als einziges Vertraulichkeitsprimitive | E | nein (Grundsatz) |
| E-05 | Supply Chain: Baseline plus dokumentierte Risikoakzeptanz | E | ja |
| I-01 | Aggregationsschwelle k = 10 für interaktive Berichte | I | ja |
| I-02 | Sponsor hat in P1 keinen Login, nur feste Berichte | I | ja |
| I-03 | Freitext standardmäßig aus, nur pro Feld mit Vier-Augen-Freigabe | I | ja |
| I-04 | Patient sieht eigene Zugriffe pseudonymisiert, keine Trends | I | ja |
| I-05 | Keine TTP in P1; das Zentrum trägt die Trennung, kompensiert und dokumentiert | I | ja |
| I-06 | Integritätsanker: RFC-3161 **und** WORM-Kopie | I | ja |
| I-07 | Keine Kompaktierung in P1; Append plus jährliche Neuversiegelung | I | ja |
| I-08 | Kein Key-Release-Dienst in P1 | I | ja |
| I-09 | RTO 8 h / RPO 24 h als vorläufige Zielwerte | I | ja |
| I-10 | CSV in P1, PDF/A erst P2 | I | ja |
| I-11 | ISO 13485 als Prüfliste, **keine** Zertifizierung | I | ja |
| I-12 | Adoption ist Teil von P1: Parallelbetrieb, Export, Support, Exit | I | ja |
| I-13 | Deployment: Compose in P1, Kubernetes ab P2, gemeinsames Image | I | ja |
| I-14 | Backup nach 3-2-1-1-0, eigener Backup-Schlüssel, monatlicher Restore | I | ja |
| I-15 | P1-Referenz nutzt eingebettetes SQLite statt Postgres | I | ja |
| I-16 | Auth: ECDSA-P-256-Gerätesignatur; Admin-Token für Konsole | I | ja |
| I-17 | Integritätsanker lokal mit Hashkette; RFC-3161 folgt mit Vertrag | I | ja |
| O-01 | Phase-1-Scope unterschreiben (Indikation, Land, Zentrum) | O | — |
| O-02 | Rollen besetzen: PI, DPO, QA, zweiter Operateur | O | — |
| O-03 | Budget und Zeitrahmen freigeben | O | — |
| O-04 | Rechtsgrundlage bestätigen lassen (Art. 9a vs. 9j/§ 27) | O | — |
| O-05 | Fortsetzung: Go/No-Go nach Gate 1 | O | — |

---

## 2. Intern entschiedene Fragen im Detail

### I-01 — Aggregationsschwelle k = 10

**These (PL):** k = 5 ist Standard und erlaubt mehr Auswertung; bei 20 Patienten ist jedes
Dashboard ohnehin dünn.

**Antithese (RR):** Bei einem Zentrum ist das Aggregat die Grundgesamtheit. Eine 1 ist ein
Zeiger, eine 0 plus Gesamtzahl verrät den Rest. k = 5 ist zu niedrig.

**Synthese (TB):** k = 10 für interaktive Berichte, zusätzlich Unterdrückung von Zellen mit
0 und 1 sowie Differencing-Schutz. Feste Berichte zu festen Cutoffs statt Ad-hoc-Filter.
**Restrisiko:** Bei seltener Diagnose bleibt die Kohorte identifizierbar; steht in der DSFA.

### I-02 — Sponsor ohne Login in P1

**These (PL):** Sponsoren erwarten Einsicht; ohne Dashboard wird die Zusammenarbeit zäh.

**Antithese (RR):** Jeder Einzelfallzugriff ist ein Re-Identifikationspfad; ein Aggregat
mit Filtern ist Row-Level mit Umweg.

**Synthese:** Feste Berichte zu festen Cutoffs, kein Drill-down, kein Ad-hoc-Filter.
**Restrisiko:** Verzögerte Einsicht; wird im Vertrag als Berichtsrhythmus festgehalten.

### I-03 — Freitext standardmäßig aus

**These (PL):** Ohne Freitext gehen klinische Nuancen verloren.

**Antithese (RR):** Freitext ist unkontrollierbare PII und entblindet über Muster.

**Synthese:** Default aus. Pro Feld freischaltbar, Freigabe durch zwei Personen, im Export
nur mit separatem Grant. **Restrisiko:** Ein Name im Narrativ wird nicht zuverlässig
erkannt.

### I-04 — Patient sieht eigene Zugriffe, keine Trends

**These (PL):** Transparenz stärkt Vertrauen.

**Antithese (RR):** Verläufe und Muster können entblinden; Scores sind Interpretation.

**Synthese:** Eigene Zugriffe pseudonymisiert einsehbar, keine Trends, keine Scores, keine
Kausalaussagen. **Restrisiko:** keines wesentliches.

### I-05 — Keine TTP in P1

**These (PL):** TTP ist Aufwand ohne Nutzen bei einem Zentrum.

**Antithese (RR):** Ohne TTP liegt Identität und Messwert beim selben Verantwortlichen.

**Synthese:** In P1 trägt das Zentrum die Trennung; das ist bereits heute so (Papier,
Recovery-Karte) und wird als Verantwortlichen-Zugriff deklariert, kompensiert (MFA, kein
Bulk-Export, Vier-Augen für Pseudonymliste) und in der DSFA als Restrisiko geführt.
**Restrisiko:** Mittel. Ab P2 Pflicht zur TTP.

### I-06 — Anker: RFC-3161 und WORM

**These (PL):** Ein Anker genügt.

**Antithese (RR):** Ein einzelner Zeitstempel ist ein Single Point; WORM ist unabhängig
davon.

**Synthese:** Beides, weil es billig ist: RFC-3161 für Zeit, WORM für Unveränderlichkeit.
**Restrisiko:** Beide Anbieter können ausfallen; Frischeprüfung 26 h schließt das.

### I-07 — Keine Kompaktierung in P1

**These (PL):** Aufräumen gehört dazu.

**Antithese (RR/TB):** Kompaktierung ist der riskanteste Vorgang — sie bricht Append-only
und ist der Ort, an dem Nonce- und Absturzfehler passieren.

**Synthese:** In P1 nur Append plus jährliche Neuversiegelung. Kompaktierung erst, wenn
Volumen es erzwingt. **Restrisiko:** Datei wächst; bei 10⁴ Ereignissen irrelevant.

### I-08 — Kein Key-Release-Dienst in P1

**These (PL):** Braucht man für Zweckbindung.

**Antithese (RR):** Ohne SEK gibt es nichts freizugeben; der Dienst wäre eine neue
Zentralinstanz ohne Nutzen.

**Synthese:** Erst ab P3, wenn `analysis`-Wraps existieren. **Restrisiko:** keines in P1.

### I-09 — RTO 8 h / RPO 24 h

**These (PL):** Schnell genug.

**Antithese (RR):** Ohne Zahl ist „Restore" nicht abnehmbar.

**Synthese:** Vorläufige Zielwerte, im Restore-Test gemessen. **Restrisiko:** Werte sind
gesetzt, nicht verhandelt — Bestätigung durch den Sponsor steht aus (O-03).

### I-10 — CSV in P1, PDF/A in P2

**These (PL):** PDF/A braucht ein Archivkonzept.

**Antithese (RR):** Ein Zentrum will einen lesbaren Visitenbericht.

**Synthese:** CSV für Betrieb, PDF/A erst mit dem Papier-Regelbetrieb in P2.

### I-12 — Adoption ist Teil von P1, nicht Marketing danach

**These (PL):** Der Kunde will das System, sobald es besser ist. Funktionsumfang überzeugt.

**Antithese (RR):** Der Kunde wechselt nicht wegen Funktionen, sondern wegen
Reversibilität. Ohne Papier-Fallback, Vollexport und Support während der Visite
unterschreibt er nicht — unabhängig von der Qualität.

**Synthese (TB):** Vier Bausteine werden Pflichtanforderungen in P1: Parallelbetrieb,
jederzeitiger Vollexport, Support mit 15-Minuten-Ziel und Exit-Klausel. Der Export ist
damit kein Feature, sondern die Versicherung des Kunden. **Restrisiko:** Support kostet
Geld und ist im Budget O-03 noch nicht abgebildet.

### I-17 — Anker lokal, TSA später

**These (PL):** Ein externer Zeitstempel braucht einen Vertrag; für P1 genügt eine Kette.

**Antithese (RR):** Ohne externen Anker ist ein Rollback auf einen älteren Stand nicht
erkennbar.

**Synthese (TB):** Ankerdatei mit Hashkette (`prev|at|root`), die außerhalb des Hosts
kopiert wird. Sie erkennt Rollback, solange die Ankerdatei nicht mit zurückgesetzt wird.
RFC-3161 ist als nächster Schritt dokumentiert. **Restrisiko:** Wer Host und Anker
kontrolliert, kann beides zurücksetzen.

### I-15 — Eingebettetes SQLite in P1

**These (PL):** Postgres ist die dokumentierte Zielarchitektur; ein Wechsel später kostet.

**Antithese (RR):** Ein DB-Server ist ein Listener, ein Backup-Problem und ein
Betriebsdienst. In P1 mit einem Zentrum ist das reiner Aufwand.

**Synthese (TB):** Die Referenzimplementierung nutzt SQLite ohne Netzwerk-Listener; das
erfüllt REQ-OPS-01 strenger als Postgres. Der Speicher ist über `Store` gekapselt, ein
Postgres-Adapter ist ein zweiter Implementierungspfad ohne Änderung der Domäne.
**Restrisiko:** Zwei Speicher-Implementierungen, sobald P2 kommt.

### I-16 — Auth-Stub im Durchstich

**These (PL):** Für den Durchstich genügt ein Token.

**Antithese (RR):** Ohne Gerätesignatur ist REQ-ENR-05 nicht erfüllt, und ein Token ist
kein Nachweis.

**Synthese (TB):** Gerätesignatur mit ECDSA P-256 und nicht-extrahierbarem WebCrypto-
Schlüssel; jede Anfrage signiert Methode, Pfad, Zeit, Request-ID und Body. Der
Admin-Token bleibt für die Konsole. **Restrisiko:** Recovery-Code ist der einzige
Wiederanlauf; er wird einmalig verbraucht.

### I-13 — Compose in P1, Kubernetes ab P2

**These (PL):** Compose ist in einem Tag deployt und jeder versteht es.

**Antithese (RR/TB):** Compose hat kein Self-Healing und keine NetworkPolicies; bei
mehreren Zentren wird Deployen zur Handarbeit. K8s bringt dafür etcd, Ingress und ein
eigenes Backup-Problem mit.

**Synthese (TB):** Ein Image, zwei Laufzeiten. P1 Compose, P2 K8s, Migration als
Manifest-Wechsel. Postgres bleibt in beiden Phasen außerhalb des Orchestrierers oder als
eigener Stateful-Dienst mit logischem Backup. **Restrisiko:** Zwei Laufzeiten müssen
getestet werden, sonst driftet die Konfiguration.

### I-14 — Backup-Regel

**These (PL):** Täglicher Dump genügt.

**Antithese (RR):** Ohne Offline-Kopie ist Ransomware ein Totalverlust; ohne getrennten
Backup-Schlüssel ist ein KMS-Verlust ein Datenverlust; ohne Restore-Test ist der RTO
Fantasie.

**Synthese (TB):** 3-2-1-1-0, eigener Backup-Schlüssel, monatlicher automatischer Restore
mit Verifier-Prüfung, jährliche menschliche Übung, absichtlich fehlschlagender Test.
**Restrisiko:** Keydir-Verlust ist nicht behebbar — er wird getrennt verwahrt und monatlich
mit Canary geprüft.

### I-11 — ISO 13485 als Prüfliste

**These (PL):** Zertifizierung kostet fünfstellig und blockiert.

**Antithese (RR):** Wer die Norm nennt, muss sie ganz anwenden.

**Synthese:** Keine Zertifizierung, keine Nennung nach außen; die Norm dient intern als
Checkliste. **Restrisiko:** Wenn ein Sponsor sie verlangt, ist der Aufwand nachzuholen —
und dann groß.

---

## 3. Was nur du entscheiden kannst

Diese fünf Punkte sind keine Technikfragen. Sie brauchen Unterschrift, Geld oder
Haftungsübernahme — und keine dieser Rollen darf sie ersetzen.

| ID | Frage | Warum nicht intern | Was passiert ohne Entscheidung |
|---|---|---|---|
| O-01 | Indikation, Land, Studientyp, ein Zentrum | braucht klinische Zusage | Gate 1 bleibt zu, kein Code an Patientendaten |
| O-02 | PI, DPO, QA, zweiter Operateur benennen | Unabhängigkeit, Haftung | alle Vier-Augen-Regeln bleiben Fiktion |
| O-03 | Budget und Zeitrahmen | Geld | keine Planung, keine Gate-Termine |
| O-04 | Rechtsgrundlage | Rechtsberatung | DSFA nicht freigebbar, keine Verarbeitung |
| O-05 | Go/No-Go nach Gate 1 | unternehmerisch | Projekt treibt ohne Entscheidung |

---

## 4. Was ich ab jetzt intern entscheide

Bis du O-01 bis O-05 entschieden hast, gilt:

1. **Neue Fragen werden intern entschieden**, mit den drei Rollen aus §0, und hier
   eingetragen — nicht als Rückfrage an dich.
2. **Jede intern getroffene Entscheidung ist als `I-` markiert**, mit Restrisiko und
   Umkehrbarkeit.
3. **Nur O-Fragen kommen zu dir.** Alles andere wird entschieden und berichtet.
4. **Nichts wird umgesetzt, was Patientendaten berührt.** Die interne Entscheidungsfreiheit
   endet an Gate 1.
5. **Jede Entscheidung wird als Commit festgehalten**, damit du den Verlauf lesen kannst,
   ohne alles nachzuvollziehen.
