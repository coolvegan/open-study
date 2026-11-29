# Supply Chain: Rust und Go

Zwei Teams — Verteidigung und Angriff — haben dieselbe Frage geprüft: Wie schützt sich
Studytech vor kompromittierten Abhängigkeiten?

**Ausgangspunkt:** Rust hat kein Sandboxing für Build-Zeit-Code. `build.rs` und
Prozedur-Makros laufen beim Kompilieren mit den Rechten des Build-Nutzers — Netz,
Dateisystem, Umgebungsvariablen, CI-Secrets. `cargo-audit` hilft dagegen nicht, weil eine
bösartige Crate keinen CVE braucht.

**Entscheidung Phase 1:** Aus Kostengründen gilt die reduzierte Baseline aus
[risk/2026-11-supply-chain.md](risk/2026-11-supply-chain.md). Die vollständigen Kontrollen
in diesem Dokument sind die Zielstufe ab Gate 2.

**Zweiter Ausgangspunkt:** Das Projekt hat noch keinen Code. Das ist der billigste
Zeitpunkt für Guardrails — und der letzte, an dem sie ohne Migration eingebaut werden
können.

---

## 1. Bedrohungsmodell

| Angriff | Eintritt | Wirkung |
|---|---|---|
| Typosquatting | `cargo add`, Blog-Empfehlung, Autocomplete | Schadcode im Build, oft in `build.rs` |
| Maintainer-Übernahme | Phishing, gestohlenes Token | vertraute Crate wird bösartig, Version und Hash bleiben „gültig" |
| bösartige neue Version | Release einer etablierten Crate | Exfiltration, Hintertür im Binary |
| bösartiges `build.rs` | jeder `cargo build` | volle Codeausführung auf dem Builder |
| Prozedur-Makro | Compile-Zeit, im rustc-Prozess | schleust Tokens in den eigenen Code ein |
| Dependency Confusion | interner Name existiert öffentlich | fremder Code statt Eigenentwicklung |
| Registry-/Mirror-Kompromittierung | crates.io, Proxy, Vendor-Verzeichnis | manipuliertes Tarball bei gleicher Version |
| kompromittierter CI-Runner | Cache-Poisoning, `pull_request_target` | Artefakt wird **nach** dem Review manipuliert |
| gestohlene Publishing-Tokens | `CARGO_REGISTRY_TOKEN` in CI/Logs | Publikation unter fremdem Namen |
| Fremd-JS im Browser | eingebettetes Skript, CDN, Service-Worker-Update | Geräteschlüssel, Offline-Queue, Sync-Token |

**Kernaussage:** Reputation und Downloadzahlen sind kein Signal. `xz` (2024) und
`event-stream` haben gezeigt, dass Vertrauen über Jahre aufgebaut und dann gekapert wird.
Für ein klinisches System zählt nur, was kryptografisch oder prozessual nachweisbar ist.

---

## 2. Die fünf Angriffsketten

| # | Kette | Warum Standardkontrollen schweigen |
|---|---|---|
| A | **Typosquat ohne crates.io-Kompromittierung** | kein Advisory, kein CVE; `Cargo.lock` pinnt den Hash des falschen Pakets |
| B | **Account-Diebstahl, bösartiges Patch-Release** | niemand meldet es, also kein Advisory; Dependabot merged |
| C | **`build.rs` einer vertrauten Crate** | Verhalten ist kein Advisory-Objekt; Signatur bleibt gültig |
| D | **CI-YAML-PR** (`pull_request_target`) | Review schaut auf Rust-Diff, nicht auf Workflow |
| E | **Fremd-JS in der PWA** | alle Rust-Kontrollen greifen hier gar nicht |

**Kette A ist die wichtigste**, weil sie null Infrastruktur braucht: crates.io hat keine
Namespaces. Wer zuerst registriert, besitzt den Namen.

**Kette C ist die stärkste**, weil sie die Beweiskette an der Wurzel bricht: Hash stimmt,
Signatur stimmt, Verifier bestätigt — nur der Schlüssel wurde vorher kopiert.

---

## 3. Kontrollen

### Schicht A — Auswahl

| Kontrolle | Aufwand | Verhindert | Nachweis |
|---|---|---|---|
| **Allowlist je direkter Dependency** mit Zweck und Prüfer | mittel | Typosquatting, Zufalls-Crates | `docs/supply-chain/allowlist.md` |
| **`cargo-deny`** (advisories, bans, licenses, sources) | niedrig | CVE, fremde Registries, Duplikate | CI-Log, `deny.toml` |
| **`cargo-vet`** für ~30 kritische Crates | hoch (5–10 PT Erstlauf) | ungeprüfte Versionen | `supply-chain/audits.toml` |
| **`cargo-machete`** | niedrig | tote Dependencies | PR-Report |
| **kein `cargo add` ohne Review** | niedrig | Zufalls-Dependencies | PR-Template |

### Schicht B — Fixierung

| Kontrolle | Aufwand | Verhindert |
|---|---|---|
| `Cargo.lock` eingecheckt, `--locked` in CI, `--frozen` im Release | niedrig | stille Versionsdrift |
| **Vendoring** (`cargo vendor` + source replacement) | mittel | Registry- und Mirror-Kompromittierung |
| gepinntes Toolchain-Image (Digest, nicht Tag) | hoch | Toolchain-Drift |
| `SOURCE_DATE_EPOCH`, `--remap-path-prefix` | mittel | Pfad- und Zeit-Leaks im Binary |

### Schicht C — Bau-Isolation

| Kontrolle | Aufwand | Verhindert |
|---|---|---|
| **Builder ohne Netz** (`--network=none`, `CARGO_NET_OFFLINE=true`) | mittel | Exfiltration, Nachladen |
| **keine Secrets im Build-Job** | niedrig | Diebstahl von Tokens und Signaturschlüsseln |
| **`build.rs`-Inventar** (`cargo tree --edges build`) mit Obergrenze | mittel | unbemerkte Build-Skripte |
| **Proc-Macros nur aus Allowlist, exakt gepinnt** | mittel | Compile-Zeit-Code |
| **CI-Actions per Commit-SHA**, nicht `@v3` | niedrig | kompromittierter Action-Tag |
| **getrennter Signatur-Host** | mittel | Signierschlüssel im Build |

### Schicht D — Prüfung

| Kontrolle | Aufwand | Verhindert |
|---|---|---|
| `cargo-audit` täglich + im PR | niedrig | bekannte CVE |
| **SBOM** je Release (CycloneDX/SPDX) | niedrig | Unwissen über Komponenten — **Inventar, keine Kontrolle** |
| **Diff-Review neuer Versionen** (`cargo vet diff`) | hoch | Hintertür im „kleinen Patch" |
| `cargo-geiger` (unsafe-Anteil) | niedrig | unnötiges `unsafe` |

### Schicht E — Freigabe

| Kontrolle | Aufwand | Verhindert |
|---|---|---|
| **Rebuild-Vergleich** auf separatem Host | mittel | manipuliertes CI-Artefakt |
| **`cosign`-Signatur + Attestierung** | mittel | unbemerkte Artefakt-Ersetzung |
| SLSA-Provenance (Build-Level 2/3) | hoch | Runner-Kompromittierung |
| **unveränderliche Artefakte + Rollback-Übung** | mittel | „Fix nach vorne" unter Druck |

---

## 4. Entscheidungen

1. **Allowlist statt Lockfile-Review.** Ein Diff, den niemand liest, ist keine Kontrolle.
   Neue Crates sind verboten, bis jemand sie freigibt — nicht erlaubt, bis jemand
   widerspricht.
2. **`build.rs` und Proc-Macros sind ein Budget.** Jede Crate mit Build-Zeit-Code wird
   namentlich erfasst, gepinnt und begründet. Die Anzahl ist nach oben begrenzt und wird
   bei jedem neuen Eintrag geprüft.
3. **Der Build hat keine Secrets und kein Netz.** Signieren passiert auf einem anderen
   Host. Wer Signieren in den Build legt, liefert den Schlüssel mit.
4. **Der Verifier ist stdlib-only Go.** Er rechnet Hashes und Manifest-Regeln selbst nach
   und glaubt dem Manifest nicht. Das ist die einzige Kontrolle, die eine kompromittierte
   Rust-Toolchain überlebt.
5. **Reproduzierbarkeit ist Detektion, nicht Prävention.** Zwei Rebuilds auf demselben
   kompromittierten Host stimmen überein und beweisen nichts. Der Wert liegt beim
   unabhängigen Dritten.
6. **Kein npm, kein `node_modules`, kein Build-Schritt.** Die PWA besteht aus
   handgeschriebenen ES-Modulen, die statisch ausgeliefert werden. Damit entfällt die
   gesamte JS-Lieferkette — es gibt keine Transitive, kein `postinstall`, keinen
   Lockfile-Baum.
7. **Keine Krypto-Crate ohne Fach-Mitverantwortlichen.** RustCrypto-Standard bleibt,
   Eigenbau verboten.
8. **Restrisiko wird benannt, nicht wegdefiniert:** rustc/LLVM, crates.io, CI-Provider und
   die freigebende Person stehen als vertrauenswürdig in der Risikoakte.

---

## 5. Prozess für Abhängigkeiten

**Neue direkte Dependency:**

```
Issue mit Zweck → „geht es mit std oder eigenem Code?" → Allowlist-Eintrag
→ cargo deny + cargo vet → Review durch zweite Person → Merge
```

**Jede `Cargo.lock`-Änderung** ist ein eigener PR (`chore(deps):`). Der Prüfer liest
nicht das Lockfile, sondern:

```bash
git diff Cargo.lock
cargo tree --diff        # was kam hinzu, was ging
cargo deny check
cargo vet --locked
```

**Rot markiert werden:** neue Crate-Namen, neue `build.rs`, neue Proc-Macros,
Versionssprünge über Patch hinaus, neue Quellen (Git/Path).

**Vier-Augen-Realität:** Ein Ein-Personen-Projekt kann kein internes Vier-Augen-Prinzip
liefern. Zwei ehrliche Optionen:

- (a) externer Entwickler oder QA mit Merge-Recht für `Cargo.lock`-PRs — die einzige
  Variante, die einer Annex-11-Prüfung standhält;
- (b) dokumentierte Ersatzkontrolle: automatisierte Prüfung plus Stichprobe vor jedem
  Release, mit dem Risiko im Dossier.

Alles andere ist Papier.

---

## 6. Release-Kette

```
1. Quelltext + Cargo.lock + vendor/  (reviewed, allowlist-konform)
2. Builder A: kein Netz, keine Secrets, --frozen  → Artefakt + SBOM
3. Builder B (anderer Host): gleicher Quelltext   → Hash-Vergleich
4. Signatur-Host: cosign sign-blob + Attestierung (SBOM, Build-Log)
5. Verifier (Go, stdlib-only): liest das veröffentlichte Artefakt und rechnet
   Manifest, Merkle und Hashes selbst nach
6. Auslieferung: unveränderliches Artefakt, Rollback-Version bleibt verfügbar
```

**Wichtig:** Schritt 5 ist keine Formsache. Der Verifier darf nicht dem Manifest glauben,
sondern muss es aus den Bytes neu berechnen.

---

## 7. Go-Verifier: stdlib-only

Der Verifier ist die unabhängige zweite Implementierung — seine eigene Lieferkette ist
Teil des Beweises.

```bash
GOTOOLCHAIN=local GOFLAGS=-mod=readonly go build -trimpath -buildvcs=false ./...
go mod verify && govulncheck ./...
```

| Aspekt | Go | Zusätzlich |
|---|---|---|
| Integrität | `go.sum` je Modul/Version | `go mod verify` |
| Registry | Checksum-DB `sum.golang.org` (Transparency Log) | `GOSUMDB=off` ist ein Finding |
| Toolchain | `GOTOOLCHAIN=local` | sonst lädt Go bei Bedarf selbst eine Toolchain nach |
| Abhängigkeiten | **Ziel: null** außer Standardbibliothek | dokumentierter Modulgraph |

**Konsequenz für das Archivformat:** Ein stdlib-only-Verifier kann kein SQLCipher lesen.
Deshalb wird der Archivcontainer auf **tar + NDJSON + Manifest** umgestellt, Records
einzeln AES-256-GCM-verschlüsselt. Go-Standardbibliothek kann `tar`, `crypto/aes`,
`cipher.GCM`, `crypto/sha256` und `encoding/json` — das reicht. SQLCipher entfällt als
Pflicht, nicht als optionale Abfragekopie.

> Diese Änderung ist als Nachtrag in [ADR 0001](adr/0001-speicher-container.md) vermerkt.

---

## 8. PWA ohne npm

**Es gibt kein npm, kein `package.json`, kein `node_modules`, keinen Bundler.** Die PWA
besteht aus:

- `index.html`, `app.css`, `app.js` als ES-Module — handgeschrieben, ohne Framework
- einem Service Worker für Offline-Cache
- WebCrypto für den Geräteschlüssel
- statischer Auslieferung über den Webserver, mit CSP und SRI-freien, selbst gehosteten
  Dateien

Damit entfällt die gesamte JavaScript-Lieferkette. Es gibt keine Transitive, kein
`postinstall`, keinen Lockfile-Baum, keinen Registry-Zugriff.

**Was das kostet:** mehr manueller DOM-Code, keine Komponentenbibliothek, kein
TypeScript. Für ein Formular- und Tagebuch-Frontend ist das vertretbar — und es ist der
einzige Teil des Systems, der dann wirklich null Abhängigkeiten hat.

**Falls später gebündelt werden muss:** `esbuild` ist ein einzelnes Go-Binary, kein
npm-Paket. Rust/WASM (Leptos, Dioxus) wäre die zweite Option, ist aber ein eigenes
Projekt.

**Verboten:** CDN-Skripte, Analytics, Fremd-Fonts von Drittanbietern, jede
`<script src="https://…">`-Zeile.

Die PWA hält den Geräteschlüssel — deshalb ist „keine Abhängigkeiten" hier keine
Sparmaßnahme, sondern die stärkste verfügbare Kontrolle.

---

## 9. Was nicht hilft

| Maßnahme | Warum nicht |
|---|---|
| `cargo-audit` allein | erkennt nur gemeldete CVE, nicht bösartige Crates |
| SBOM als Sicherheitskontrolle | Inventarliste, kein Verhalten |
| Lockfile-Diff ohne Allowlist | wird nach drei Monaten durchgewinkt |
| Reproduzierbarkeit auf demselben Host | beweist nur, dass derselbe Input denselben Output erzeugt |
| Signatur ohne getrennten Signatur-Host | signiert auch Böses |
| „Wir vertrauen der Crate" | Vertrauen ist kein Nachweis |

---

## 10. Restrisiko

1. **Der Compiler ist vertrauenswürdig.** Ein bösartiger rustc/LLVM erzeugt aus sauberem
   Quelltext bösartigen Code. Dagegen hilft nur ein diverser zweiter Compiler — den es
   für Rust praktisch nicht gibt.
2. **Der letzte menschliche Freigabeschritt ist eine Person.**
3. **Krypto schützt Daten, nicht den Moment davor.** Wer den Build kontrolliert, sieht
   den Klartext, bevor AES-256-GCM ihn sieht.
4. **Ein Mapping-Fehler ist kein Security-Bug und trotzdem fatal.** Falsches `item_oid`
   erzeugt keine Signaturverletzung, sondern eine falsche Studie.

Leben mit dem Restrisiko heißt: **Blast Radius begrenzen** (keine Langzeit-Secrets im
Build, per-Studie-Schlüssel, Signatur auf dediziertem Host), **detektieren statt
verhindern** (externer Anker, unabhängiger Rebuild, Verifier) und das Restrisiko
**benennen** — in der DSFA und in der Risikoakte.

---

## 11. Prüfbare Bedingungen

- [ ] `cargo build --locked --offline` gelingt in einem Netzwerk-Namespace ohne Egress,
      ausschließlich aus `vendor/`
- [ ] Jede `Cargo.lock`-Änderung außerhalb der Allowlist lässt CI rot werden
- [ ] Jede Crate mit `build.rs` oder Proc-Macro ist namentlich erfasst, gepinnt und hat
      einen Eigentümer; die Anzahl ist gedeckelt
- [ ] Der Release-Hash wird auf dem Signatur-Host aus einem Rebuild berechnet und mit dem
      CI-Artefakt verglichen
- [ ] Der Verifier baut mit `-mod=readonly`, vollständigem `go.sum`, ohne `replace`, und
      sein Modulgraph ist leer bis auf die Standardbibliothek
- [ ] Eine benannte Vertretung existiert für Lockfile-Freigaben (Urlaub, Ausfall)
- [ ] Die Risikoakte nennt rustc/LLVM, crates.io, CI-Provider und die freigebende Person

---

## 12. Prioritäten

| # | Maßnahme | Aufwand | Wirkung |
|---|---|---|---|
| 1 | `Cargo.lock` + `deny.toml` + `cargo-deny` in CI, `--locked` überall | 2 PT | sofort |
| 2 | netzloser Builder, keine Secrets im Build, Actions per SHA | 2–3 PT | größter Einzelhebel |
| 3 | Vendoring + zwei Builder + Hash-Vergleich + `cosign` | 4–6 PT | Beweiskette |
| 4 | SBOM je Release, `cargo-audit`/`govulncheck` wöchentlich mit SLA | 1–2 PT | Reaktion |
| 5 | **benannter zweiter Prüfer** für Lockfile- und Release-PRs | Vertrag | macht 1–4 erst echt |
