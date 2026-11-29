# Speichermodell: Datenbank, Tresor-Datei oder beides?

Zwei Kryptografen haben dieselbe Frage geprüft: Reicht eine verschlüsselte Datei statt
mehrerer Datenbanken — und sollten Daten als Vektoren oder Tensoren darin liegen?

**Entschieden in [ADR 0001](adr/0001-speicher-container.md):** Hybrid — Postgres als
Live-Store (nur Socket), **tar + NDJSON + Manifest** als Archivcontainer (Records einzeln
AES-256-GCM), eigenes Envelope für Schlüssel, Integrität und Anker. Kein Eigenformat.
SQLCipher nur optional als Abfragekopie.

**Ergebnis der Prüfung:** Die Idee ist berechtigt, aber nicht aus dem Grund, der sie trägt. Der
Gewinn ist **kein Netzwerk-Listener und kein Klartext-Nebenschauplatz**, nicht „weniger
Datenbanken". Und Vektoren/Tensoren sind als Primärspeicher ein Kategorienfehler.

---

## 1. Klarstellung: Was ist der Einfallspunkt?

„Jede Datenbank ist ein Einfallspunkt" stimmt nur, wenn sie erreichbar ist. Der
Einfallspunkt ist der **Dienst, der entschlüsselt** — nicht der Port 5432.

| Angreifer | Postgres mit Socket | Tresor-Datei |
|---|---|---|
| Netzwerkscan | kein Port, kein Treffer | kein Port, kein Treffer |
| gestohlene Disk/Backup | Ciphertext | Ciphertext |
| SQL-Injection | möglich, wenn exponiert | nicht möglich |
| Fehlkonfiguration (`pg_hba`, Rollen) | reale Fehlerquelle | entfällt |
| kompromittierter Dienst | sieht alles, was er entschlüsseln darf | sieht alles, was er entschlüsseln darf |
| Klartext in WAL/Temp/`pg_dump` | möglich | entfällt |

**Fazit:** Die Datei entfernt eine Fehlkonfigurations- und Nebenschauplatzfläche. Sie
entfernt nicht den Angreifer, der den Prozess kontrolliert. Wer den Key-Release
kontrolliert, liest alles — in beiden Welten.

---

## 2. Entscheidung: Hybrid

| Phase | Primärspeicher | Tresor-Datei |
|---|---|---|
| **1 — observativ, ein Zentrum** | Postgres, **nur Unix-Socket, kein TCP-Port** | nein |
| **1 — Database Lock** | Export | **ja**: versiegeltes, signiertes TMF-Artefakt |
| **2 — mehrere Zentren** | Postgres mit RLS | ja, je Zentrum ein versiegeltes Journal |
| **3 — Langzeitarchiv** | — | ja, als allein lesbares Archiv |

**Begründung:** Postgres liefert Transaktionen, Constraints, RLS, PITR und bewährte
Crash-Recovery. Die Datei liefert ein prüfbares, hashstabiles Artefakt, das ohne
Datenbank lesbar ist — genau das, was ein Trial Master File braucht. Beides zusammen
ist stärker als jedes für sich.

**Die Datei als Primärspeicher** trägt nur unter drei Bedingungen (Abschnitt 9). Ohne sie
ist sie kein Tresor, sondern eine verschlüsselte Datei mit einem Versprechen.

---

## 3. Format der Tresor-Datei

Zwei Dateien, strikt getrennt:

```
studie.stv     Datenblob, append-only, 64-MiB-Segmente
studie.keys    Schlüsselverzeichnis, 160-B-Einträge, separat rewrappbar
```

### 3.1 Kopf (8 KiB, vier Slots à 2 KiB)

Zwei Header-Slots (A/B) und zwei Manifest-Slots (A/B), immer abwechselnd geschrieben,
Auswahl über die höchste gültige `generation`.

| Feld | Breite |
|---|---|
| `magic` `STVLT001` | 8 B |
| `format_version`, `suite_id` | 2 + 2 B |
| `block_size` | 4 B |
| `file_uuid`, `study_id` | 16 + 16 B |
| `created_at` | 8 B |
| `generation`, `commit_seq`, `committed_len` | 8 + 8 + 8 B |
| `merkle_root`, `keydir_hash` | 32 + 32 B |
| `header_sig` (Ed25519) | 64 B |

`committed_len` ist die Grenze: alles danach ist Tail und wird nie gelesen.

### 3.2 Record

Klarer Header (48 B) als AAD, dann Ciphertext, dann 16-B-Tag:

```
rec_type | flags | hdr_len | segment_id | slot_index | record_id
subject_tag (8 B, gekürztes HMAC) | epoch | pad_class | plaintext_len | reserve
```

### 3.3 Nonce: abgeleitet, nie zufällig, nie gespeichert

```
nonce_key = HKDF-Expand(DEK, "nonce", 32)
nonce     = HKDF-Expand(nonce_key, "rec" || file_uuid || segment_id || slot_index, 12)
aad       = record_header || file_uuid
```

**Harte Regeln:**

1. Ein Slot wird **nie** neu beschrieben. Ein halb geschriebener Slot wird verworfen,
   der nächste Append nutzt `slot+1`. Damit ist `(DEK, segment_id, slot)` lebenslang
   eindeutig.
2. `file_uuid` ändert sich bei jeder Kompaktierung oder Migration.
3. Slot-Koordinaten stehen in der AAD: Ein Record lässt sich nicht umkopieren oder
   umsortieren, ohne das Tag zu brechen.
4. **Kein** Nonce aus Zufall und **kein** Nonce aus dem Datei-Offset mit In-Place-Update.
   Beides endet bei GCM im Totalbruch: gleiche Nonce ⇒ gleicher Keystream, und der
   GHASH-Schlüssel ist aus wenigen Paaren rekonstruierbar.

### 3.4 Integrität

- Leaf: `SHA-256(0x00 || header || ciphertext || tag)`
- Segment: Merkle-Wurzel im Segment-Fuß, `prev_segment_hash` verkettet
- Global: `merkle_root` im signierten Manifest
- Record: `record_id` monoton pro Patient

Erkennt: Änderung, Löschung, Umsortierung, Sequenzlücke, abgeschnittenen Tail.

**Erkennt nicht: Rollback.** Wer Datei und Manifest konsistent auf `commit_seq = n-100`
zurücksetzt, bekommt keine Fehlermeldung. Deshalb **externer Anker, zwingend**:

1. täglich `commit_seq` + `merkle_root` + `study_id` per RFC-3161 zeitstempeln,
2. Manifest zusätzlich in WORM oder ein zweites System außerhalb der Host-Rechte,
3. Frische überwachen: Anker älter als 26 h ⇒ Zustand grau, nicht grün.

### 3.5 Schlüsselverzeichnis

160-B-Eintrag pro Patient: `subject_tag`, `dek_version`, `wrap_ops`, `wrap_analysis`,
`created_at`, `status`. Ein Record ist nur gültig, wenn **beide** Wraps existieren.

Crypto-Shredding funktioniert, weil der Blob nur Ciphertext ist: Verzeichniseintrag und
DEK zerstören ⇒ alle Records des Patienten unlesbar, `merkle_root` bleibt gültig.

**Das Loch sind Backups.** Ein Vollbackup von gestern enthält den Wrap von gestern.
Deshalb: signierte, append-only **Revocation-List**, die jeder Restore vor Auslieferung
anwenden muss.

---

## 4. Nebenläufigkeit: ein Schreiber

Ein Schreiber pro Datei — nicht als Schwäche, sondern als Bedingung für Beweisbarkeit.

```
flock → epoch prüfen (Fencing) → Record in nächsten freien Slot
     → fsync(datei) → fsync(verzeichnis) → Index → ggf. Segment-Fuß
     → Manifest (A/B) → fsync → commit_seq++
```

- Nie committete Bytes werden nie angefasst.
- Torn Write: Record ohne gültiges Tag oder ohne Indexeintrag ist inexistent; er wird
  in Quarantäne kopiert (Beweismittel), der Slot verworfen.
- Stale Writer mit alter `epoch` wird abgelehnt.
- Leser brauchen kein Lock: `pread` auf unveränderliche Bytes.

Mehrere Schreiber über Zentren hinweg brauchen einen Koordinator — also wieder einen
Dienst. Das ist ehrlicher, als es „verteilte Datei" zu nennen.

---

## 5. Was die Datei kostet

| Verloren | Folge |
|---|---|
| RLS und `GRANT` | Autorisierung muss in der Anwendung neu gebaut und getestet werden |
| ACID-Transaktionen | Crash-Konsistenz ist Eigenbau, nicht geschenkt |
| Constraints, Fremdschlüssel | Duplikate und Einheitenfehler werden still |
| Ad-hoc-SQL | jede Auswertung braucht einen neuen Pfad |
| PITR, Replikation | Restore ist gröber |
| bewährte Crash-Recovery | Kompaktierung wird der gefährlichste Vorgang |

**Und der Validierungsaufwand:** Ein eigenes Format ist eine eigene Spezifikation, ein
eigener Parser, ein eigenes Fuzzing-Ziel. Postgres ist als COTS-Komponente billiger
zu validieren als ein Eigenformat.

---

## 6. Zugriffskontrolle ohne Zeilen

Eine Datei hat keine Zeilenrechte. Die Matrix aus [access-matrix.md](access-matrix.md)
lässt sich nicht als Speicher-Semantik abbilden. Zwei Wege:

1. **Anwendung entscheidet** — dann ist die Matrix Code, der mit jedem Bug fällt, und
   es fehlt die zweite Verteidigungslinie (die DB, die auch bei fehlerhafter App
   verweigert).
2. **Key-Release pro Patient** — die Anwendung bekommt nur die DEKs, die Rolle, Zweck und
   Consent rechtfertigen. Das ist stärker als RLS, weil der Speicher bei falscher
   Freigabe **nichts** liefert. Aber der Release-Dienst wird zur neuen Zentralinstanz.

**Empfehlung:** In der Hybrid-Variante bleibt RLS die erste Linie; das Tresor-Artefakt
hat bewusst **keine** Rollen, sondern nur einen Zweck: versiegeltes Archiv. Wer es
öffnet, öffnet eine Studie, nicht einen Datensatz — und das steht im Runbook.

---

## 7. Vektoren und Tensoren

| Verwendung | Urteil |
|---|---|
| Events zeilenweise im Tresor | **ja** — Source of Record |
| Spalten-/Array-Snapshot (Parquet, Arrow, Zarr) nach Lock | **ja** — abgeleitet, eigener Key, eigener Grant |
| Dichte Visit-Matrizen, Signal-/Bildderivate | **ja**, in der Auswertungs-Enklave |
| Primärdaten als Tensor | **nein** — Typen, Einheiten, Codes, Missingness, Provenienz, `supersedes` gehen verloren |
| Embeddings von Freitext oder Patientenkarten | **nein** — verlustbehaftet, invertierbar, nicht feldweise berechtigbar, membership-inference-anfällig |

**Merksatz:** Ein Embedding ist keine Messung, es ist eine Behauptung über eine Messung.
Und eine Behauptung lässt sich nicht auditieren.

---

## 8. Betrieb

- **Backup:** Datei + Verzeichnis als konsistenter Commit-Präfix; Verifikation über
  `merkle_root` und Canary.
- **Restore:** Anker prüfen, `commit_seq` vergleichen, Revocation-List anwenden, sonst
  verweigern.
- **Kompaktierung:** neue Datei, neuer `file_uuid`, signiertes Zertifikat, neuer Anker;
  alte Datei bleibt bis Fristende offline. Der riskanteste Vorgang — er bricht
  Append-only und muss selbst beweisbar sein.
- **Rotation:** nur Verzeichnis-Rewrap, additive, kein Zeiger-Rollback.
- **Migration:** `format_version` + `suite_id`, Alt lesen / Neu schreiben, beide ankern.

---

## 9. Die drei Bedingungen

Die Tresor-Datei als **Primärspeicher** trägt nur, wenn alle drei erfüllt sind:

1. **Ein Schreiber** ist organisatorisch garantiert (ein Zentrum, ein Dienst, ein Lock,
   Fencing-Epoch). Mehrschreiber nur mit explizitem Koordinator.
2. **Ein externer Anker** außerhalb der Host-Rechte wird betrieben **und** auf Frische
   überwacht.
3. **Autorisierung wird ersetzt und validiert:** per-Patient-Key-Unwrap mit kurzen
   Grants, Audit-Journal, Revocation-List, Formatspezifikation und Parser-Fuzzing.

Fällt eine weg, bleibt es bei Postgres plus versiegeltem Archiv.

---

## 10. Was sich am Projekt ändert

| Bisher | Neu |
|---|---|
| Postgres als selbstverständlicher Store | Postgres **ohne TCP-Port**, nur Socket, in Phase 1 |
| „Export als ODM/CSV" | zusätzlich **Tresor-Artefakt** bei Database Lock |
| Vektoren/Tensoren als Idee | nur als abgeleiteter Snapshot, nie als Quelle |
| Integrität über Hash-Kette in der DB | Hash-Kette **plus** externer Checkpoint-Anker |
| Löschung über Crypto-Shredding | plus **Revocation-List** für Backups |

---

## 11. Offene Entscheidungen

1. **Anker:** RFC-3161-Dienst, WORM-Speicher oder beides?
2. **Tresor-Format:** entschieden — tar + NDJSON + Envelope (ADR 0001, Nachtrag).
   Offen: Kompression, Chunking großer Studien, Rotation im Archiv.
3. **Kompaktierung:** überhaupt nötig in Phase 1, oder nur Append plus jährliche
   Neuversiegelung?
4. **Key-Release-Dienst:** jetzt bauen oder erst, wenn die Datei Primärspeicher wird?
