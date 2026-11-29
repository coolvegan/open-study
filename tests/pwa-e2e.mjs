// End-to-End mit echter WebCrypto-Signatur (gleiche Krypto wie die PWA).
const BASE = process.env.BASE || "http://127.0.0.1:8099";
const ADMIN = process.env.ADMIN || "test";

const enc = new TextEncoder();
const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");

async function admin(path, options = {}) {
  const res = await fetch(BASE + path, {
    ...options,
    headers: { "content-type": "application/json", "x-admin-token": ADMIN, ...(options.headers || {}) },
  });
  return res;
}

function signer(privateKey, subject) {
  return async (method, path, bodyText = "") => {
    const ts = String(Math.floor(Date.now() / 1000));
    const rid = crypto.randomUUID();
    const msg = `${method}\n${path}\n${ts}\n${rid}\n${bodyText}`;
    const sig = await crypto.subtle.sign(
      { name: "ECDSA", hash: "SHA-256" },
      privateKey,
      enc.encode(msg)
    );
    return {
      "content-type": "application/json",
      "x-subject": subject,
      "x-timestamp": ts,
      "x-request-id": rid,
      "x-signature": hex(sig),
    };
  };
}

async function main() {
  const health = await fetch(BASE + "/health");
  if (!health.ok) throw new Error("Server nicht erreichbar");

  const enrolled = await (await admin("/api/v1/subjects", {
    method: "POST",
    body: JSON.stringify({ site: "Z01" }),
  })).json();

  const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, [
    "sign",
    "verify",
  ]);
  const raw = await crypto.subtle.exportKey("raw", pair.publicKey);

  const act = await fetch(BASE + "/api/v1/activate", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      subject: enrolled.subject,
      recovery_code: enrolled.recovery_code,
      public_key: hex(raw),
    }),
  });
  if (!act.ok) throw new Error("Aktivierung: " + (await act.text()));

  const sign = signer(pair.privateKey, enrolled.subject);

  // Einwilligung
  const consentBody = JSON.stringify({ version: 1, scopes: ["core"] });
  let res = await fetch(BASE + "/api/v1/consent", {
    method: "POST",
    headers: await sign("POST", "/api/v1/consent", consentBody),
    body: consentBody,
  });
  if (!res.ok) throw new Error("Consent: " + (await res.text()));

  // Erfassung
  const payload = JSON.stringify({
    visit: "V1",
    items: { "VITAL.SYS": "118", "VITAL.DIA": "76", "VITAL.HR": "62", "SYMP.DYSPNEA": "false" },
    device_time: String(Math.floor(Date.now() / 1000)),
    source: "app",
  });
  const headers = await sign("POST", "/api/v1/events", payload);
  res = await fetch(BASE + "/api/v1/events", { method: "POST", headers, body: payload });
  if (res.status !== 201) throw new Error("Event: " + (await res.text()));
  const first = await res.json();

  // Idempotenz: gleiche Request-ID, gleicher Body
  res = await fetch(BASE + "/api/v1/events", { method: "POST", headers, body: payload });
  if (res.status !== 200) throw new Error("Idempotenz: " + res.status);
  const again = await res.json();
  if (again.id !== first.id || again.idempotent !== true) throw new Error("Idempotenz kaputt");

  // Validierung
  const bad = JSON.stringify({ visit: "V1", items: { "VITAL.SYS": "999", "VITAL.DIA": "76", "VITAL.HR": "62", "SYMP.DYSPNEA": "false" } });
  res = await fetch(BASE + "/api/v1/events", {
    method: "POST",
    headers: await sign("POST", "/api/v1/events", bad),
    body: bad,
  });
  if (res.status !== 422) throw new Error("Validierung erwartet 422, war " + res.status);

  // Eigene Historie
  res = await fetch(BASE + "/api/v1/me/events", { headers: await sign("GET", "/api/v1/me/events") });
  if (!res.ok) throw new Error("Historie: " + res.status);
  const history = await res.json();
  if (!Array.isArray(history) || history.length !== 1) throw new Error("Historie falsch");

  // Fremde Signatur wird abgelehnt
  const stranger = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, ["sign", "verify"]);
  const wrong = signer(stranger.privateKey, enrolled.subject);
  res = await fetch(BASE + "/api/v1/events", {
    method: "POST",
    headers: await wrong("POST", "/api/v1/events", payload),
    body: payload,
  });
  if (res.status !== 401) throw new Error("Fremdsignatur nicht abgelehnt");

  // Monitor-Link
  const link = await (await admin("/api/v1/monitor/links", { method: "POST", body: "{}" })).json();
  res = await fetch(BASE + "/api/v1/monitor/subjects", { headers: { "x-monitor-token": link.token } });
  if (!res.ok) throw new Error("Monitor-Link: " + res.status);

  // Export + Verifier (Aufruf erfolgt im Shell-Skript)
  const archive = await admin("/api/v1/export");
  if (!archive.ok) throw new Error("Export: " + archive.status);
  await archive.arrayBuffer();

  console.log(`E2E OK: subject=${enrolled.subject} event=${first.id}`);
}

main().catch((e) => {
  console.error("E2E FEHLER:", e.message);
  process.exit(1);
});
