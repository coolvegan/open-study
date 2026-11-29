# Status

**Stand:** 2026-11-29 · **Code:** keiner · **Entscheidungsfähig:** ja, mit fünf offenen
Punkten (unten).

Diese Seite ist der Einstieg. Wer 15 Minuten hat, liest nur sie und
[decisions.md](decisions.md). Alles andere ist Nachschlagewerk.

---

## 1. Wo das Projekt steht

Studienplattform für patientenberichtete und klinische Daten. Phase 1 ist bewusst klein:
**observativ, ein Zentrum, keine Randomisierung, kein Blinding, kein Notar, keine TTP.**

**Software:** Der P1-Kern läuft — Erfassung, AES-256, Archiv, Go-Verifier, Backup,
Docker. 56 von 118 Anforderungen erfüllt, 32 teilweise, 30 offen. Details:
[delivery-report.md](delivery-report.md).

Vorhanden: eine vollständige Spezifikation, 118 Anforderungen mit Abnahmekriterien,
Sicherheits- und Speicherkonzept, Schlüsselrituale, Zugriffsmatrix, Supply-Chain-Analyse,
Risikoakzeptanz, Rollenmodell.

Nicht vorhanden: Papier-CRF, externer Zeitanker, Verträge, Unterschriften, Besetzungen.

---

## 2. Was entschieden ist

| Thema | Entscheidung |
|---|---|
| Zuschnitt | observativ, ein Zentrum, P1 ohne Blinding/Notar/TTP |
| Stack | Rust (Anwendung), Go (Verifier, nur Standardbibliothek) |
| Frontend | Vanilla JS ohne npm; Rust/WASM als Phase 1.5 |
| Verschlüsselung | AES-256 überall, per-Patient-DEK, zwei Wraps ab P3 |
| Speicher | Postgres nur über Socket; Archiv als tar + NDJSON |
| Supply Chain | Baseline plus dokumentierte Risikoakzeptanz |
| Adoption | Parallelbetrieb, Vollexport, Support, Exit sind P1-Anforderungen |
| Deployment | Docker Compose in P1, Kubernetes ab P2, ein Image |
| Backup | 3-2-1-1-0, eigener Schlüssel, monatlicher Restore-Test |
| Rollen | technische Leitung ja; klinischer Sponsor, DPO, QA nein |

Details und Begründungen: [decisions.md](decisions.md).

---

## 3. Was ich ohne Rückfrage entschieden habe

Vierzehn Punkte, alle umkehrbar und alle mit Restrisiko notiert — zum Beispiel
Aggregationsschwelle k = 10, Sponsor ohne Login in P1, Freitext standardmäßig aus,
keine Kompakierung in P1, Anker doppelt (Zeitstempel plus WORM), Adoption als
P1-Anforderung (Parallelbetrieb, Export, Support, Exit), Compose vor Kubernetes,
Backup nach 3-2-1-1-0.

Wenn dir eine davon nicht passt: sag die ID, sie wird geändert. Keine Diskussion nötig.

---

## 4. Was nur du entscheiden kannst

| ID | Frage | Ohne Entscheidung |
|---|---|---|
| **O-01** | Indikation, Land, Studientyp, ein Zentrum | Gate 1 bleibt zu, kein Code an Patientendaten |
| **O-02** | PI, DPO, QA, zweiter Operateur benennen | jede Vier-Augen-Regel bleibt Fiktion |
| **O-03** | Budget und Zeitrahmen | keine Planung, keine Gate-Termine |
| **O-04** | Rechtsgrundlage bestätigen lassen | DSFA nicht freigebbar |
| **O-05** | Go/No-Go nach Gate 1 | Projekt treibt ohne Entscheidung |

Das sind keine Wissensfragen. Es sind Unterschriften, Geld und Haftung.

---

## 5. Nächster Schritt

1. **O-01** als Ein-Seiter festhalten: Indikation, Land, Studientyp, ein Zentrum.
2. **O-02** ansprechen: eine klinische Person, ein DPO, ein QA, ein zweiter Operateur.
3. Erst danach: Format-Spike (12 Tage, synthetische Daten, keine Patienten).

Bis dahin entscheide ich alles Weitere intern, dokumentiere es und melde nur die
O-Punkte.

---

## 6. Leseordnung

| Zeit | Dokument |
|---|---|
| 5 min | diese Seite |
| 10 min | [decisions.md](decisions.md) |
| 20 min | [requirements.md](requirements.md) §1–5 und §17 |
| 30 min | [project-assessment.md](project-assessment.md) |
| nach Bedarf | [spec.md](spec.md), [access-matrix.md](access-matrix.md), [storage-model.md](storage-model.md) |

---

## 7. Rollengrenze

Ich entscheide: Technik, Formate, Krypto, Betrieb, Dokumentstruktur, intern aufkommende
Fachfragen.

Ich entscheide nicht: Studientauglichkeit, Rechtsgrundlage, Datenschutzfreigabe,
klinische Bewertung, Geld, Besetzung. Das steht in [roles.md](roles.md) §2 und ist keine
Förmlichkeit — es ist der Unterschied zwischen einem Projekt und einer Haftung.
