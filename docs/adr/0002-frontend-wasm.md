# ADR 0002 — Frontend: erst JavaScript, später WASM-Kern

Status: **angenommen**
Datum: 2026-11-29

---

## 1. Kontext

Die PWA kommt ohne npm aus (ADR „PWA ohne npm"): handgeschriebene ES-Module, Service
Worker, WebCrypto, statische Auslieferung.

WASM wurde geprüft, weil ein Teil der Browser-Fehlerquellen damit verschwindet —
Logikfehler, Typfehler, Parsing und Kanonisierung in JavaScript. WASM ändert dagegen
nichts an XSS, Same-Origin, Storage-Eviction, Service-Worker-Bugs oder einem
kompromittierten Browser: Es läuft in derselben Sandbox hinter demselben Origin.

## 2. Entscheidung

1. **Phase 1: Vanilla JavaScript.** Kein Framework, kein Bundler, kein npm.
2. **Phase 1.5: Rust-Kern als WASM**, **ohne** `wasm-bindgen`, **ohne** Framework.
3. **WebCrypto bleibt zuständig für den Geräteschlüssel.** Er wird nicht nach WASM
   verschoben — dort läge er im linearen Speicher und wäre extrahierbar.

## 3. Architektur des späteren Schnitts

```
JS-Schale (≈300 Zeilen)          WASM-Kern (Rust, C-ABI)
- DOM, Events                    - Schema-Validierung
- IndexedDB                      - Kanonisierung (sortierte Keys, keine Floats)
- Service Worker                 - SHA-256, Merkle
- WebCrypto (Geräteschlüssel)    - Payload-Encoding (NDJSON)
        │                                 │
        └──────── Bytes rein/raus ────────┘
```

**Grenzübergang sind Bytes**, kein generierter JS-Glue. Damit hat die WASM-Seite nur
eigene Crates als Abhängigkeiten — keine `wasm-bindgen`-Kette, keine `web-sys`-Fläche.

## 4. Warum dieser Schnitt

| Grund | Erklärung |
|---|---|
| Schlüsselschutz | WebCrypto-Schlüssel sind nicht extrahierbar; WASM-Speicher ist es |
| Kleine Lieferkette | ohne `wasm-bindgen`/`web-sys` bleibt die WASM-Seite bei eigenen Crates |
| Prüfbarkeit | dieselben Testvektoren wie das Backend, zwei Implementierungen |
| Dummes JS | DOM und Storage, sonst nichts — weniger Code, der falsch sein kann |

## 5. Kosten und Grenzen

- zweite Zielplattform `wasm32-unknown-unknown`, gepinnt
- Grenzübergang braucht ein Encoding; NDJSON ist bereits Projektstandard
- Debugging schlechter als JS: Panics über `console_error_panic_hook`, grobe Stacktraces
- Bundle realistisch 100–250 KB gzip (Schätzung, abhängig von `serde_json`)
- **CSP-Ausnahme `'wasm-unsafe-eval'`** ist nötig, sobald WASM dazukommt. Das wird
  dokumentiert und begründet, nicht stillschweigend gesetzt.
- WASM behebt **nicht** XSS, Storage-Eviction oder Service-Worker-Fehler.

## 6. Migrationsplan

1. JS-Version fertigstellen: ein Formular, Offline-Queue, Sync, Recovery-Karte.
2. **Testvektoren einfrieren** (Eingabe → kanonischer Payload → Hash) aus der JS-Version.
3. Rust-Kern bauen, der dieselben Vektoren erzeugt; Abweichung = Fehler.
4. Feature-Flag: beide Kerne parallel, Vergleich im Betrieb (Shadow-Mode), Abweichung
   wird geloggt und blockiert den Submit.
5. Umschalten, wenn über einen definierten Zeitraum null Abweichungen auftraten.
6. JS-Kern bleibt als Fallback lesbar, bis die WASM-Version eine Studienphase überstanden
   hat.

**Regel:** Kein Big-Bang. Der Wechsel ist ein Datenvergleich, keine Glaubensfrage.

## 7. Abnahmekriterien

- [ ] JS-Version erfüllt Gate-2-Kriterien ohne WASM
- [ ] Testvektoren sind versioniert und enthalten Fehlerfälle (fehlende Felder, falsche
      Typen, Sonderzeichen, Zeitstempel)
- [ ] WASM-Kern erzeugt byte-identische kanonische Payloads
- [ ] Kein Schlüsselmaterial im WASM-Speicher (Test: Speicher-Dump nach Signatur)
- [ ] Bundle-Budget eingehalten, CSP-Ausnahme dokumentiert
- [ ] Shadow-Mode über eine definierte Zahl Sessions ohne Abweichung

## 8. Umkehrbedingungen

- WASM-Kern erzeugt Abweichungen, die nicht erklärbar sind → bei JS bleiben.
- Bundle-Größe oder Ladezeit überschreitet das Budget für mobile Netze → bei JS bleiben.
- Debugging-Aufwand übersteigt den Nutzen in einer laufenden Studie → bei JS bleiben.
- Sicherheitsanforderung verlangt Schlüssel im WASM-Kontext → **nicht umsetzen**;
  WebCrypto bleibt die Grenze.

## 9. Konsequenzen

**Positiv:** Phase 1 bleibt einfach und abhängigkeitsfrei; der spätere Wechsel ist
messbar; die riskante Logik wandert schrittweise in eine typsichere Sprache.

**Negativ:** Zwei Implementierungen derselben Logik (temporär); WASM-Toolchain als
zusätzliche Lieferkette; CSP wird eine Ausnahme ärmer.
