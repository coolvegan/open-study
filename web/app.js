// Studytech PWA: Aktivierung, signierte Erfassung, Einwilligung, Historie.
// Kein Framework, kein Build, keine Fremdabhängigkeiten.

const DB_NAME = "studytech";
const STORE = "device";
const KEY_TOKEN = "studytech.token";
const KEY_QUEUE = "studytech.queue";
const KEY_CONSENT = "studytech.consent";

const state = {
  token: localStorage.getItem(KEY_TOKEN) || "",
  form: null,
  queue: readQueue(),
  keyPair: null,
};

function readQueue() {
  try {
    return JSON.parse(localStorage.getItem(KEY_QUEUE) || "[]");
  } catch {
    return [];
  }
}

function writeQueue() {
  localStorage.setItem(KEY_QUEUE, JSON.stringify(state.queue));
}

const el = (id) => document.getElementById(id);

function setStatus(text, kind) {
  const node = el("status");
  if (!node) return;
  node.textContent = text;
  node.className = kind || "";
}

function hex(buf) {
  return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

// --- IndexedDB für den nicht-extrahierbaren Signaturschlüssel ---
function idb() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(STORE);
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function saveKey(pair) {
  const db = await idb();
  await new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, "readwrite");
    tx.objectStore(STORE).put(pair, "device");
    tx.oncomplete = resolve;
    tx.onerror = () => reject(tx.error);
  });
}

async function loadKey() {
  const db = await idb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, "readonly");
    const req = tx.objectStore(STORE).get("device");
    req.onsuccess = () => resolve(req.result || null);
    req.onerror = () => reject(req.error);
  });
}

async function sign(method, path, bodyText) {
  if (!state.keyPair) throw new Error("Gerät nicht aktiviert");
  const timestamp = String(Math.floor(Date.now() / 1000));
  const requestId = crypto.randomUUID();
  const msg = `${method}\n${path}\n${timestamp}\n${requestId}\n${bodyText}`;
  const signature = await crypto.subtle.sign(
    { name: "ECDSA", hash: "SHA-256" },
    state.keyPair.privateKey,
    new TextEncoder().encode(msg)
  );
  return { timestamp, requestId, signature: hex(signature) };
}

async function signedFetch(method, path, payload) {
  const bodyText = payload === undefined ? "" : JSON.stringify(payload);
  const { timestamp, requestId, signature } = await sign(method, path, bodyText);
  const res = await fetch(path, {
    method,
    headers: {
      "content-type": "application/json",
      "x-subject": state.token,
      "x-timestamp": timestamp,
      "x-request-id": requestId,
      "x-signature": signature,
    },
    body: method === "GET" ? undefined : bodyText,
  });
  return res;
}

// --- Formular ---
async function loadForm() {
  if (state.form) return state.form;
  const cached = localStorage.getItem("studytech.form");
  if (cached) state.form = JSON.parse(cached);
  try {
    const res = await fetch("/api/v1/form");
    if (res.ok) {
      state.form = await res.json();
      localStorage.setItem("studytech.form", JSON.stringify(state.form));
    }
  } catch {
    /* offline */
  }
  if (!state.form) throw new Error("Formular nicht verfügbar");
  return state.form;
}

function field(item) {
  const wrap = document.createElement("div");
  wrap.className = "field";
  const label = document.createElement("label");
  label.textContent = item.label + (item.required ? " *" : "");
  label.htmlFor = "f-" + item.oid;
  wrap.appendChild(label);

  let input;
  if (item.kind === "code") {
    input = document.createElement("select");
    for (const [v, t] of [["", "bitte wählen"], ...item.options.map((o) => [o, o])]) {
      const o = document.createElement("option");
      o.value = v;
      o.textContent = t;
      input.appendChild(o);
    }
  } else if (item.kind === "bool") {
    input = document.createElement("select");
    for (const [v, t] of [["", "bitte wählen"], ["false", "nein"], ["true", "ja"]]) {
      const o = document.createElement("option");
      o.value = v;
      o.textContent = t;
      input.appendChild(o);
    }
  } else if (item.kind === "num") {
    input = document.createElement("input");
    input.type = "text";
    input.inputMode = "decimal";
  } else {
    input = document.createElement("textarea");
    input.rows = 2;
  }
  input.id = "f-" + item.oid;
  input.dataset.oid = item.oid;
  input.dataset.kind = item.kind;
  wrap.appendChild(input);
  return wrap;
}

function renderForm(form) {
  const host = el("form");
  host.textContent = "";
  for (const item of form.items) host.appendChild(field(item));
}

function collect() {
  const items = {};
  for (const node of el("form").querySelectorAll("[data-oid]")) {
    const value = node.value.trim();
    if (value !== "") items[node.dataset.oid] = value;
  }
  return items;
}

function validateClient(items) {
  const errors = [];
  for (const item of state.form.items) {
    const value = items[item.oid];
    if (!value) {
      if (item.required) errors.push(item.label + ": Pflichtfeld fehlt");
      continue;
    }
    if (item.kind === "num") {
      const n = Number(value.replace(",", "."));
      if (!Number.isFinite(n)) errors.push(item.label + ": keine Zahl");
      else if (item.min != null && n < item.min) errors.push(item.label + ": zu klein");
      else if (item.max != null && n > item.max) errors.push(item.label + ": zu groß");
    }
  }
  return errors;
}

function updateQueueButton() {
  const btn = el("sync");
  btn.textContent = `Warteschlange senden (${state.queue.length})`;
  btn.disabled = state.queue.length === 0;
}

async function submitEvent(entry) {
  const path = "/api/v1/events";
  const bodyText = JSON.stringify(entry.payload);
  const { timestamp, requestId, signature } = await sign("POST", path, bodyText);
  const res = await fetch(path, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-subject": state.token,
      "x-timestamp": timestamp,
      "x-request-id": requestId,
      "x-signature": signature,
    },
    body: bodyText,
  });
  if (res.status === 201 || res.status === 200) return res.json();
  let message = "HTTP " + res.status;
  try {
    message = (await res.json()).error || message;
  } catch {
    /* ignore */
  }
  throw new Error(message);
}

async function flush() {
  if (!state.queue.length) return;
  const remaining = [];
  for (const entry of state.queue) {
    try {
      await submitEvent(entry);
    } catch (e) {
      entry.error = String(e.message || e);
      remaining.push(entry);
    }
  }
  state.queue = remaining;
  writeQueue();
  updateQueueButton();
}

// --- Ansichten ---
function show(view) {
  for (const id of ["login", "activate", "consent", "capture"]) {
    el(id).classList.toggle("hidden", id !== view);
  }
}

async function boot() {
  state.keyPair = await loadKey().catch(() => null);
  if (state.keyPair) {
    await enterCapture();
  } else if (state.token) {
    show("activate");
    el("act-subject").textContent = state.token;
  } else {
    show("login");
  }
}

async function enterCapture() {
  try {
    renderForm(await loadForm());
    el("subject-label").textContent = state.token;
    show(localStorage.getItem(KEY_CONSENT) === "1" ? "capture" : "consent");
    updateQueueButton();
    await flush();
    await loadHistory();
  } catch (e) {
    setStatus(String(e.message || e), "error");
  }
}

async function loadHistory() {
  try {
    const res = await signedFetch("GET", "/api/v1/me/events");
    if (!res.ok) return;
    const list = await res.json();
    const host = el("history");
    host.textContent = "";
    for (const e of list.slice(-10).reverse()) {
      const row = document.createElement("li");
      row.textContent = `${e.visit} · ${new Date(Number(e.server_time) * 1000).toLocaleString()}`;
      host.appendChild(row);
    }
  } catch {
    /* offline */
  }
}

// --- Ereignisse ---
el("start").addEventListener("click", async () => {
  const token = el("token").value.trim();
  if (!/^S-[0-9a-f]{24}$/.test(token)) {
    el("token").setAttribute("aria-invalid", "true");
    return;
  }
  state.token = token;
  localStorage.setItem(KEY_TOKEN, token);
  state.keyPair = await loadKey().catch(() => null);
  if (state.keyPair) {
    await enterCapture();
  } else {
    el("act-subject").textContent = token;
    show("activate");
  }
});

el("activate-button").addEventListener("click", async () => {
  const code = el("recovery").value.trim();
  if (!/^[0-9a-f]{32}$/.test(code)) {
    setStatus("Recovery-Code muss 32 Hex-Zeichen haben", "error");
    return;
  }
  try {
    const pair = await crypto.subtle.generateKey(
      { name: "ECDSA", namedCurve: "P-256" },
      false,
      ["sign", "verify"]
    );
    const raw = await crypto.subtle.exportKey("raw", pair.publicKey);
    const res = await fetch("/api/v1/activate", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ subject: state.token, recovery_code: code, public_key: hex(raw) }),
    });
    if (!res.ok) throw new Error((await res.json()).error || "Aktivierung fehlgeschlagen");
    await saveKey(pair);
    state.keyPair = pair;
    await enterCapture();
  } catch (e) {
    setStatus(String(e.message || e), "error");
  }
});

el("consent-button").addEventListener("click", async () => {
  const scopes = [];
  for (const box of document.querySelectorAll("[data-scope]:checked")) scopes.push(box.dataset.scope);
  if (!scopes.includes("core")) {
    setStatus("Teilnahme ist Voraussetzung", "error");
    return;
  }
  const res = await signedFetch("POST", "/api/v1/consent", { version: 1, scopes });
  if (!res.ok) {
    setStatus("Einwilligung nicht gespeichert", "error");
    return;
  }
  localStorage.setItem(KEY_CONSENT, "1");
  show("capture");
  await flush();
});

el("submit").addEventListener("click", async () => {
  const items = collect();
  const errors = validateClient(items);
  if (errors.length) {
    setStatus(errors.join(" · "), "error");
    return;
  }
  const entry = {
    queue_id: crypto.randomUUID(),
    payload: {
      visit: "V1",
      items,
      device_time: String(Math.floor(Date.now() / 1000)),
      source: "app",
    },
  };
  try {
    const result = await submitEvent(entry);
    setStatus("Gespeichert · " + result.id.slice(0, 12) + "…", "ok");
    el("form").reset();
    await loadHistory();
  } catch (e) {
    state.queue.push(entry);
    writeQueue();
    updateQueueButton();
    setStatus("Offline oder Fehler — lokal gespeichert. " + (e.message || ""), "error");
  }
});

el("sync").addEventListener("click", async () => {
  await flush();
  setStatus(state.queue.length ? "Noch " + state.queue.length + " offen" : "Alles gesendet", "ok");
});

el("logout").addEventListener("click", () => {
  state.token = "";
  localStorage.removeItem(KEY_TOKEN);
  show("login");
});

el("withdraw").addEventListener("click", async () => {
  if (!confirm("Teilnahme wirklich widerrufen? Neue Erfassungen sind danach gesperrt.")) return;
  const res = await signedFetch("POST", "/api/v1/withdraw");
  if (res.ok) {
    localStorage.removeItem(KEY_CONSENT);
    setStatus("Widerruf gespeichert", "ok");
    show("consent");
  }
});

if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js").catch(() => {});
}

boot();
