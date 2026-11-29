# Risikoakzeptanz: Supply Chain (Rust und Go)

| Feld | Inhalt |
|---|---|
| ID | RA-2026-11-01 |
| Datum | 2026-11-29 |
| Eigentümer | Geschäftsführung (siehe `docs/roles.md`) |
| Status | **angenommen, befristet** |
| Nächste Prüfung | Gate 2 / erste Patientendaten / jeder Advisory mit Bezug zu direkten Abhängigkeiten |
| Betroffene Anforderung | ISO 13485 §7.4 (Beschaffung), §7.1 (Risikomanagement), §4.1.6 (Softwarevalidierung) |

---

## 1. Entscheidung

Aus Kosten- und Zeitgründen wird in Phase 1 **kein vollständiges Supply-Chain-
Sicherheitsprogramm** umgesetzt. Insbesondere **nicht** umgesetzt:

- `cargo-vet` / `cargo-crev` (Audit-Netzwerk)
- SLSA-Provenance / in-toto
- zwei unabhängige Builder mit Hash-Vergleich
- signierte Releases mit `cosign`
- vollständige Diff-Reviews jeder Transitive

Stattdessen gilt eine **Baseline** (Abschnitt 3). Die verbleibenden Risiken werden
bewusst getragen.

## 2. Begründung

- Phase 1 hat noch keine Patientendaten; das System ist nicht produktiv.
- Der Aufwand für `cargo-vet` (5–10 Personentage Erstlauf, laufend) und SLSA
  (4–6 Personentage plus Betrieb) steht derzeit außer Verhältnis zum Nutzen.
- Die Baseline kostet wenige Personentage und deckt die häufigsten Fälle ab.

## 3. Baseline, die trotzdem gilt

| Maßnahme | Aufwand | Warum sie bleibt |
|---|---|---|
| `Cargo.lock` eingecheckt, `--locked`, `--frozen` | < 1 PT | verhindert stille Versionsdrift |
| `cargo-deny` mit `deny.toml` | 1–2 PT | CVE, fremde Quellen, Lizenzen automatisch |
| `cargo-audit` wöchentlich, Ticket bei Fund | < 1 PT | bekannte Schwachstellen |
| `cargo-machete` im PR | < 1 PT | tote Abhängigkeiten entfernen |
| **kein `cargo add` ohne Review** | 0 PT | verhindert Typosquatting |
| **`build.rs`/Proc-Macro-Inventar** (`cargo tree --edges build`) | 1 PT | macht Build-Zeit-Code sichtbar |
| Go-Verifier: `go.sum`, `-mod=readonly`, `GOTOOLCHAIN=local` | < 1 PT | Standardverhalten erzwingen |
| SBOM je Release (CycloneDX) | 1 PT | Inventar für Reaktion |

**Summe: ca. 5 Personentage, einmalig; laufend unter 2 Stunden pro Woche.**

## 4. Was das nicht ist

**Keine Haftungsübertragung.** Die Formulierung „im Angriffsfall ist die Rust-Community
verantwortlich" ist rechtlich nicht haltbar und wird in diesem Dokument nicht verwendet.

Gründe:

1. **Die Community ist kein Zulieferer im Sinne der Norm.** ISO 13485 §7.4 verlangt
   Bewertung, Auswahl und Überwachung von Lieferanten. Ein anonymer Maintainer ohne
   Vertrag ist kein Lieferant, den man bewerten kann — die Pflicht bleibt beim
   Hersteller des Produkts.
2. **Risikoakzeptanz ist eine Entscheidung des Herstellers, keine Delegation.** Wer ein
   Risiko kennt und trägt, bleibt verantwortlich; er kann es nur dokumentiert tragen.
3. **„Nach bestem Wissen" ist kein Freibrief.** Es beschreibt Sorgfalt, ersetzt sie aber
   nicht. Ein Dokument, das die Verantwortung an Dritte abschiebt, ist im Audit ein
   Befund und vor Gericht eher belastend als entlastend.
4. **Die Baseline ist billig.** Der Unterschied zwischen „blind vertrauen" und
   „kontrolliert vertrauen" sind hier rund fünf Personentage.

## 5. Restrisiko

| ID | Risiko | Eintritt | Wirkung | Akzeptiert? |
|---|---|---|---|---|
| R1 | Bösartige neue Crate (Typosquat) | mittel | Codeausführung im Build | ja, mit Baseline |
| R2 | Übernommener Maintainer, bösartiges Patch-Release | niedrig–mittel | Hintertür im Binary | ja |
| R3 | Bösartiges `build.rs`/Proc-Macro | niedrig | Zugriff auf Build-Umgebung | ja |
| R4 | Kompromittierter CI-Runner | niedrig | Artefakt-Manipulation | ja |
| R5 | Fremd-JS in der PWA | niedrig | Geräteschlüssel, Sync-Token | entfällt: kein npm, keine Fremdskripte |
| R6 | Kompromittierte Rust-Toolchain | sehr niedrig | alles | ja, nicht beherrschbar |

**Eintrittswahrscheinlichkeiten sind Schätzungen, keine Messungen.**

## 6. Bedingungen, unter denen die Akzeptanz endet

Die Akzeptanz gilt **nicht** mehr, sobald eine der folgenden Bedingungen eintritt:

- erste echte Patientendaten im System
- ein Advisory, das eine direkte Abhängigkeit betrifft
- ein Zentrum oder Sponsor verlangt im Vendor-Assessment Nachweise
- ein Ethikvotum oder eine Behörde fordert Lieferantenkontrolle
- ein Vorfall in der Rust-Lieferkette, der diese Kette trifft

Dann gilt `docs/supply-chain.md` vollständig, inklusive Allowlist, Vendoring,
netzlosem Builder und benanntem zweiten Prüfer.

## 7. Unterschrift

| Rolle | Name | Datum |
|---|---|---|
| Geschäftsführung | | |
| Technische Leitung | | |
| Fach-Mitverantwortlicher (falls benannt) | | |

**Hinweis:** Ohne benannten Fach-Mitverantwortlichen ist diese Akzeptanz nur eine
technische Entscheidung, keine QMS-konforme Risikoakzeptanz.
