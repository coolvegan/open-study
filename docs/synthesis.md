# Synthese: These, Antithese, Entscheidung

Acht Designideen wurden von zwei unabhängigen Positionen geprüft: einem Fürsprecher
(mechanistische Verteidigung) und einem Red-Team (konkrete Fehlerszenarien). Dieses
Dokument hält fest, was aus dem Widerspruch geworden ist.

Legende: **✔ übernommen** · **◐ abgewandelt** · **✘ verworfen**

---

## I1 — Pseudonym-first PWA

**These.** Kein Install, kein App-Store, keine Kontaktdaten: QR scannen, Pseudonym
erhalten, gerätegebundener Schlüssel signiert jeden Datensatz.

**Antithese.** Der Browser-Speicher ist die fragilste Stelle der Kette. Safari räumt
ihn, Geräte wechseln, und ohne Kontaktdaten gibt es keinen Recovery-Kanal. Wer den
Patienten nicht mehr zuordnen kann, kann ihn auch nicht schützen.

**Synthese.** Der Gedanke trägt, die Selbstbedienung nicht. Pseudonym-first bleibt,
aber das Enrollment wird vom Zentrum freigegeben, und es gibt ein physisches
Recovery-Token im Prüfarztordner. Re-Enrollment ist ein Vier-Augen-Vorgang mit
Audit-Eintrag.

**Entscheidung: ◐ abgewandelt.** PWA ohne Installation, aber mit Recovery-Karte und
Zentrum-Freigabe. Kein Self-Service-Enrollment (Spec §7.4).

---

## I2 — Zwei Routing-Modi

**These.** Ein Feld im Protokoll entscheidet, ob Daten beim Zentrum bleiben oder in den
Pool gehen. Das entscheidet über Genehmigungsfähigkeit pro Standort.

**Antithese.** Zwei Wege sind zwei Systeme, und Konfiguration kann still falsch sein.
Der Patient sieht nur einen Empfänger und kann die Fehlleitung nie bemerken.

**Synthese.** Der rechtliche Unterschied bleibt, die technische Verzweigung fällt weg.
Ein Ingestion-Endpunkt, serverseitig aufgelöste Route, Anzeigetext aus derselben
Konfiguration. Die Route ist Teil der Einwilligung und wird bei jeder Änderung
protokolliert.

**Entscheidung: ✔ übernommen, technisch vereinfacht.** `site_policy` statt zweier
Pipelines (Spec §5.2, §6).

---

## I3 — Identitätstrennung über TTP

**These.** Zwei Datenbanken, zwei Rollen, ein Token. Ein Leak der Forschungsdaten
liefert keine Namen, ein Leak der Identitätsdaten keine Messwerte.

**Antithese.** Die Trennung existiert nur, solange niemand eine Excel-Datei mit beidem
anlegt. Die TTP ist der Join — wer sie kontrolliert, re-identifiziert alles.

**Synthese.** Beibehalten, aber als organisatorische und vertragliche Konstruktion
abgesichert: eigene Rechtsperson, eigene Administratoren, Anfrage-Log,
Zwei-Personen-Regel, definierter Notfallpfad mit Maximalzeit.

**Entscheidung: ✔ übernommen.** Kern der Architektur (Spec §6.2, §10.5).

---

## I4 — Client-seitige Verschlüsselung

**These.** Der Server sieht nur Ciphertext. Ein Leak, ein neugieriger Admin, eine
Beschlagnahme beim Hoster — alles liefert Rauschen.

**Antithese.** Verschlüsselter Text lässt sich nicht validieren. Ein kritischer Wert
bleibt wochenlang unentdeckt, und der Schlüssel liegt in einem Browser, den der
Angreifer kontrolliert. Key-Escrow macht das Sicherheitsversprechen ungültig.

**Synthese.** E2E für Kernmeldungen wird verworfen. Stattdessen Envelope-Verschlüsselung
at rest pro Patient plus Crypto-Shredding, Sicherheitsfelder serverseitig prüfbar.
Ein separater Kanal für Felder, die nur die Enklave sehen darf, bleibt optional und
ohne Safety-Anspruch.

**Entscheidung: ✘ für E2E, ✔ für Envelope + Shredding.** (Spec §7.2, §7.3)

> Das ist die einzige Idee, bei der beide Seiten recht hatten — und deshalb die einzige,
> bei der die Sicherheitszusage kleiner ist als der erste Entwurf versprach.

---

## I5 — Doppelblind by construction

**These.** Das Erfassungssystem kann nichts verraten, was es nicht besitzt. Nur
Kit-Nummern, keine Zuordnung. Entblindung als protokolliertes Ereignis.

**Antithese.** Verblindung leckt über Verpackung, Visit-Intervalle, Begleitmedikation
und Freitext. Protokollieren dokumentiert den Bruch, es verhindert ihn nicht.

**Synthese.** Kein Eigenbau. IWRS einkaufen, im Erfassungssystem nur `kit_id` und
`randomization_ref`. Zusätzlich Sichtbarkeitsregeln für blind-relevante Items und
Freitext default aus. Der Entblindungspfad bleibt außerhalb der Software.

**Entscheidung: ✔ übernommen, als Integration statt Eigenentwicklung.** (Spec §8)

---

## I6 — Schema-getriebene CRF

**These.** Formulare sind Daten, nicht Code. Studie 2 ist ein Upload. Versionierung
macht Amendments beherrschbar und den Audit-Trail beantwortbar.

**Antithese.** FHIR↔ODM ist verlustbehaftet, und Versionierung wird genau dann kritisch,
wenn mitten in der Studie geändert wird. Ein Patient mit alter Version submitted um
00:04 in die falsche Schicht.

**Synthese.** Kanonisches internes Schema, ODM als primäres Austauschformat, FHIR nur
als Render- und Interop-Pfad. Version-Pinning pro Patient, Amendment-Queue statt
stillem Umschreiben, Roundtrip-Tests, die Verlust als Fehler melden.

**Entscheidung: ✔ übernommen, mit ODM als Kanon.** (Spec §9)

---

## I7 — Offline-first, append-only, Papier-Brücke

**These.** Kliniken haben kein WLAN im Keller. Ein lokales Log verliert nichts, eine
Hash-Kette macht nachträgliche Änderungen sichtbar, und Papier bleibt anschlussfähig.

**Antithese.** Append-only und Art. 17 sind Gegner. Signiert und zeitgestempelt ist
kein qualifizierter Zeitstempel. Ein nachgetragener Wert sieht aus wie ein echter.

**Synthese.** Beibehalten, aber mit drei Ergänzungen: Crypto-Shredding pro Patient von
Tag 1, server-seitige Empfangszeit als Trusted Time plus Gerätezeit als Datenfeld, und
Papier-Transkription als eigene Quelle mit Akteur und Doppelerfassung — nicht als
„Nachtrag“.

**Entscheidung: ◐ abgewandelt.** (Spec §7.5, §11)

---

## I8 — Governance-Paket

**These.** DSFA, Rechtsgrundlage, Widerrufsmatrix, Löschkonzept und MDR-Memo als
versionierte Artefakte im Repo. Das verkürzt die Prüfung pro Standort.

**Antithese.** Die DSFA ist ein Foto, kein Zustand. Jede Ethikkommission darf eigene
Auflagen machen, und ein selbstgeschriebenes MDR-Memo ist keine Freistellung.

**Synthese.** Kein PDF-Paket, sondern ein gepflegtes System mit Eigentümern: Zweck und
Rechtsgrundlage pro Land vor der ersten Zeile, benannter DPO, QMS-Verantwortlicher,
Review-Gate für jede Funktion, die die Zweckbestimmung verändert.

**Entscheidung: ✔ übernommen, als Prozess.** (Spec §10)

---

## I9 — Notarielle Schlüsselverwahrung

**These.** Der Schlüssel für die Auswertung liegt bis Studienende bei einem Notar.
Niemand — kein Betrieb, kein Sponsor, kein Statistiker — kann vorher in die Daten sehen.
Auswertung beginnt erst nach der Freigabe, und die ist protokolliert und überprüfbar.

**Antithese.** Ein Schlüssel, der während der Studie nirgends verfügbar ist, macht auch
Safety, Queries und SDV unmöglich. Ein Notar ist ein Single Point of Failure, und eine
Verwahrung ist eine organisatorische Zusage, keine kryptografische: Wer die Anteile
zusammenträgt, liest alles.

**Synthese.** Zwei Wraps pro Patient. Der Operations-Wrap bleibt online und erlaubt
Zentrum, Safety und Query-Workflow. Der Auswertungs-Wrap hängt am SEK, und der SEK liegt
als Shamir-Aufteilung (3 von 5) beim Notar. Freigabe nach Database Lock, Vier-Augen,
Commitment-Prüfung, `release_event`. Wer wirklich gar keinen Lesezugriff will, wählt
die strikte Variante — dann fallen SDV und Safety-Review weg, und das ist eine
Protokollentscheidung.

**Entscheidung: ✔ übernommen.** (Spec §7.3, §7.6, §10.8)

---

## I10 — Schlüsselverwaltung „kinderleicht"

**These.** Niemand fasst Schlüssel an: Eine Ampel zeigt Zustand, Rotation läuft als
Hintergrundjob, Freigabe ist ein Vier-Augen-Klick, das Notarpaket ist ein versiegelter
Umschlag mit Prüfzettel.

**Antithese.** Eine Ampel, die sich selbst bewertet, ist ein Selbstbericht. Ein Klick
ist keine Kryptografie. Ein Break-Glass-Paket ist eine dauerhafte Hintertür. Papier ist
unprüfbar, bis es zählt.

**Synthese.** Die Rituale bleiben einfach, die Kryptografie wandert aus der Anwendung
heraus: KEK und SEK im HSM, die Anwendung bekommt nur Grants. Die Ampel speist sich aus
signierten HSM-Logs, Wrap-Zählung, Canary und Custody — nicht aus Job-Status. Rotation
ist additiv, „Rollback" heißt anhalten. Freigabe braucht zwei Grants, gebunden an einen
`request_hash`. Kein Break-Glass-Paket, sondern derselbe Pfad mit anderem Anlass.
Custody-Landkarte mit Namen, Orten, Nachfolgern, jährlicher Übung.

**Entscheidung: ✔ übernommen.** Details in [key-management.md](key-management.md).

---

## Was verworfen wurde — und warum

| Verworfen | Grund |
|---|---|
| Self-Service-Enrollment ohne Zentrum | Datenverlust und Safety-Lücke im Ernstfall |
| Zwei getrennte Datenpipelines für Arzt/Pool | Divergenz, doppelte DSFA, stille Fehlleitung |
| Durchgängige Client-E2E-Verschlüsselung | macht klinische Sicherheit blind |
| Eigene Randomisierungs-Engine | hohes Risiko, geringer Nutzen, einkaufbar |
| Native Apps | Review-Zyklen, Versionsfragmentierung, kein Mehrwert gegenüber PWA |
| Blockchain / Ledger | Hash-Kette genügt, Betriebsaufwand unverhältnismäßig |
| Freitext als Standard | entblindet und erzeugt unkontrollierbare PII |

---

## Die drei Sätze, die bleiben

1. **Struktur schlägt Disziplin:** Was das System nicht besitzt, kann es nicht verraten.
2. **Safety schlägt Geheimhaltung:** Ein Wert, den niemand prüfen kann, ist kein
   sicherer Wert — er ist ein unsichtbarer.
3. **Papier ist ein Betriebsmodus, kein Altlast:** Wer die Transkription versteckt,
   verliert die Provenienz.
