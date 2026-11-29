# ADR 0001 — Speicher- und Containerformat

Status: **angenommen** (vorbehaltlich Format-Spike, siehe §7)
Datum: 2026-11-29
Entscheider: zwei unabhängige Produktentwickler (Pro Eigenformat / Contra Eigenformat)

---

## 1. Kontext

Phase 1: observative Studie, ein Zentrum, hunderte bis wenige tausend Datensätze.
Vorgaben: AES-256 als einziges Vertraulichkeitsprimitive, Daten in der Datenbank nur
verschlüsselt, Auswertungsschlüssel treuhänderisch, keine Petabytes.

Offene Frage: Eigenes Tresorformat (STVLT) oder bewährtes Containerformat?

## 2. Optionen

| Option | Beschreibung |
|---|---|
| **A** | Eigenformat: A/B-Header, 64-MiB-Segmente, Record-Header als AAD, abgeleitete Nonce, Merkle, Keydir |
| **B** | Bewährter Container allein (SQLCipher, OpenPGP, ZIP), ohne eigenes Envelope |
| **C** | Hybrid: bewährter Container trägt die Bytes, eigenes Envelope trägt Schlüssel, Integrität, Anker |

## 3. Bewertung

Beide Gutachter bewerten unabhängig, 1–5 (5 = besser; bei Aufwand und Kosten bedeutet 5
den geringsten Aufwand).

| Kriterium | A | B | C |
|---|---:|---:|---:|
| Sicherheit (Nonce/AAD/Integrität) | 2–5 | 2–3 | 4–5 |
| Validierungsaufwand | 1 | 4–5 | 3–4 |
| Time-to-first-study | 1 | 5 | 3–4 |
| Betrieb/Restore | 2 | 4–5 | 3–4 |
| Langzeitlesbarkeit (10–25 J.) | 1–3 | 4–5 | 4 |
| Lock-in | 2–5 | 3–5 | 4 |
| Prüfbarkeit Ethik/Behörde | 2 | 4 | 4–5 |
| Gesamtkosten | 1 | 4–5 | 3–4 |

**Beide kommen zu C.** Beide betonen: Die ungewichtete Summe gewinnt B, aber zwei
Kriterien sind **Muss-Gates**, keine Punkte:

1. **Crypto-Shredding pro Patient** während der Laufzeit
2. **Rollback-Erkennung** durch externen Anker

B erfüllt beides nicht. A erfüllt beides, ist aber als Eigenformat nicht validierbar.

## 4. Entscheidung

**Option C — Hybrid, asymmetrisch.**

> Der Container ist geliehen. Das Envelope ist unseres. Und nur für das Envelope
> übernehmen wir die Validierungslast.

| Schicht | Träger | Begründung |
|---|---|---|
| **Live-Store (Phase 1)** | PostgreSQL, **nur Unix-Socket, kein TCP-Port** | Transaktionen, RLS, Crash-Recovery, bewährt |
| **Record-Verschlüsselung** | app-seitig AES-256-GCM, per-Patient-DEK, AAD = `subject_tag \|\| record_id \|\| schema_version` | Selektivität und Crypto-Shredding dort, wo sie gebraucht werden |
| **Archiv bei Database Lock** | **tar**-Container mit NDJSON-Records, `manifest.json`, `merkle.json`; Records einzeln AES-256-GCM | tar ist POSIX, NDJSON ist lesbar, Go-Stdlib kann beides prüfen |
| **Keydir** | separate Datei, nur gewrappte DEKs, **nicht im Artefakt** | Trennung von Bestand und Schlüssel |
| **Revocation-List** | separates, signiertes Append-only-Artefakt | wird bei **jedem** Restore angewendet |
| **Anker** | RFC-3161 über `manifest.sha256` plus WORM-Kopie, Frische 26 h | Rollback wird sichtbar |
| **Verifier** | zweite, unabhängige Implementierung in **Go**, **nur Standardbibliothek**, nur aus der Spezifikation | andere Sprache, kein geteilter Code, keine Fremd-Crates |

**Nicht gebaut:** eigenes Containerformat, eigene Segmentgrammatik, eigener
Crash-Recovery-Pfad, Kompaktierung, HSM-Zeremonie in Phase 1.

### 4.1 Auflösung des Konflikts „Schlüssel im Archiv?"

Der Fürsprecher wollte **keine** per-Patient-Schlüssel im Archiv (nach dem Lock ist die
Studie eingefroren, selektive Löschung widerspricht der Aufbewahrung). Das Red-Team
wollte Crypto-Shredding auch im Archiv.

**Synthese:** Der Container enthält **nur Ciphertext und Manifest**, keine DEKs. Die DEKs
liegen im separaten Keydir. Damit gilt beides: Das Artefakt ist eingefroren und
langzeitlesbar, und eine Löschung wirkt trotzdem, weil der zugehörige DEK im Keydir
zerstört wird (plus Revocation-List bei Restores).

## 5. Warum nicht A

- Ein neues Format ist eine neue Spezifikation, ein neuer Parser, ein neues Fuzzing-Ziel
  und ein Leser, den 2041 jemand warten muss.
- Das Fehlerbild ist stumm: eine wiederverwendete GCM-Nonce bricht alles, ohne dass ein
  Test rot wird.
- Eine Prüferin kann neuartige Krypto plus neuartigen Parser nicht reviewen.

## 6. Warum nicht B

- Ein Container allein liefert Vertraulichkeit und sonst nichts: kein Schlüssel pro
  Patient, keine Rollback-Erkennung, keine Bindung eines Records an seinen Patienten.
- SQLCipher verschlüsselt die ganze Datei mit einem Schlüssel — Crypto-Shredding nur
  durch Neuverschlüsseln des ganzen Archivs.
- Ein ZIP mit Manifest beweist „die Bytes sind die Bytes", nicht „diese Bytes gehören zu
  Subject X".

## 7. Format-Spike (2 Wochen, synthetische Daten)

Kein Produktivcode an Patientendaten — Gate 1 gilt.

| Tag | Ergebnis |
|---|---|
| 1 | Envelope-Spezifikation auf einer Seite: Manifestfelder, kanonisches JSON, Merkle-Blatt mit Domain-Separation, Keydir, Revocation, Anker |
| 2–3 | Writer/Reader gegen Fixtures; NDJSON, Manifest, Merkle, Container |
| 4 | Unabhängiger Verifier in **Go**, ohne geteilten Code und ohne gemeinsame Krypto-Bibliothek |
| 5 | Tamper-Matrix: Byte-Flip, Truncation, Umsortierung, Duplikat, Löschung, Manifest-Rollback, falscher Empfänger, fehlende Revocation → jeweils **fail-closed** |
| 6 | Parser-Fuzzing 24 h; Crash-Injection an Bytegrenzen |
| 7–8 | Postgres-Slice: Ciphertext, `subject_tag`, AAD-Test, Shred-Test |
| 9 | Anker über RFC-3161-Testdienst, Offline-Verifikation |
| 10 | Restore-Drill auf frischem Host (Ziel: unter 2 h, Schätzung) |
| 11 | Validierungsdossier-Gerüst: 12 Anforderungen mit IDs, Risikoakte, Evidenzindex |
| 12 | Umkehr-Memo: Was würde uns zu B treiben? |

**Abnahme:** drei unabhängige Werkzeuge lesen den Container; der Verifier erkennt
Manipulation; Restore unter einem Tag; kein Tamper-Fall besteht.

## 8. Konsequenzen

**Positiv**

- Prüfbares, hashstabiles TMF-Artefakt ohne Datenbankabhängigkeit
- Kein Klartext-Backup, kein Klartext in WAL/Temp
- Crypto-Shredding bleibt möglich, ohne das Artefakt zu verändern
- Geringere Validierungslast als A, höhere Sicherheit als B

**Negativ**

- Zwei Verschlüsselungsschichten (SQLCipher plus Envelope) — beide müssen erklärt werden
- Keydir und Revocation-List sind zusätzliche Artefakte, die verloren gehen können
- Ein Verifier ist eine zweite Codebasis, die gepflegt werden muss
- `age` scheidet aus: ChaCha20-Poly1305 widerspricht der AES-256-Vorgabe

## 9. Umkehrbedingungen

1. Der unabhängige Verifier weicht bei einem Vektor ab, ein Tamper-Fall besteht, oder
   Crash-Injection verliert einen committeten Record → **B**.
2. Ethik oder Behörde verlangen ein offenes Standardformat und lehnen versiegelte
   Container ab → offener Export, Verschlüsselung nur Transport/at rest.
3. Aufbewahrungspflichten schließen Crypto-Shredding ohnehin aus → **B**.
4. Ein geprüftes Archivprodukt liefert per-Subject-Löschung und Rollback-Nachweis
   billiger (Integration < 2 Monate, Schätzung) → kaufen.
5. Multi-Site oder zweiter Schreiber vor einem Koordinator → Postgres plus
   zentrumsweise Exporte.
6. Kein benannter Eigentümer für die Spezifikation über 10 Jahre → **B**.

## 10. Sprachpolitik

- **Anwendung und Betrieb:** Rust (Axum, SQLx, RustCrypto/libsodium-Bindings).
- **Verifier:** Go — bewusst andere Sprache und Standardbibliothek, damit ein gemeinsamer
  Bug nicht beide Implementierungen trifft.
- **PWA:** TypeScript/JavaScript ist im Browser nicht vermeidbar; Rust/WASM ist möglich,
  erhöht aber Bundle-Größe und Debug-Aufwand. Ausnahme dokumentieren, nicht verstecken.
- **Kein Python**, auch nicht für Skripte, Analysen oder Einmal-Tools. Auswertung läuft
  über den Export, nicht über Ad-hoc-Skripte.

## 11. Offene Punkte

- SQLCipher-Version und KDF-Parameter (PBKDF2-Interationen) festlegen und testen
- Anker: RFC-3161-Dienst oder WORM — oder beides
- Wer besitzt die Formatspezifikation und den Verifier ab Jahr 2?

---

## 12. Nachtrag 2026-11-29 — Containerwechsel nach Supply-Chain-Review

**Geändert:** Der Archivcontainer ist nicht SQLCipher, sondern **tar + NDJSON +
Manifest**, Records einzeln AES-256-GCM-verschlüsselt.

**Grund:** Der Verifier soll ausschließlich mit der Go-Standardbibliothek arbeiten, damit
seine eigene Lieferkette leer ist. Go-Stdlib kann `tar`, `crypto/aes`, `cipher.GCM`,
`crypto/sha256` und `encoding/json` — aber keinen SQLite-Treiber ohne Fremdmodul. Ein
Verifier, der eine Fremd-Crate braucht, ist keine unabhängige zweite Implementierung,
sondern eine zweite Abhängigkeitskette.

**Folgen:**

- SQLCipher entfällt als Pflicht; es kann als optionale Abfragekopie bestehen, ist aber
  nicht Teil des Beweises.
- Der Container ist damit teilweise wieder „unser Format" — aber nur die Anordnung
  (tar + NDJSON + Manifest), nicht die Kryptografie. Das ist die Grenze, die ADR 0001
  ohnehin gezogen hat: Container geliehen, Envelope unseres.
- Die Umkehrbedingung „Verifier scheitert" bleibt: Wenn die stdlib-only-Implementierung
  die Container-Prüfung nicht leisten kann, fällt C auf B zurück.
