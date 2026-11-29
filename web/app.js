// Studytech PWA: Formular rendern, offline puffern, synchronisieren.
// Kein Framework, kein Build-Schritt, keine Fremdabhängigkeiten.

const KEY_TOKEN = "studytech.token";
const KEY_QUEUE = "studytech.queue";

const state = {
  token: localStorage.getItem(KEY_TOKEN) || "",
  form: null,
  queue: readQueue(),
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
  node.textContent = text;
  node.className = kind || "";
}

async function loadForm() {
  if (state.form) return state.form;
  const cached = localStorage.getItem("studytech.form");
  if (cached) {
    state.form = JSON.parse(cached);
  }
  try {
    const res = await fetch("/api/v1/form");
    if (res.ok) {
      state.form = await res.json();
      localStorage.setItem("studytech.form", JSON.stringify(state.form));
    }
  } catch {
    /* offline: gecachte Version verwenden */
  }
  if (!state.form) throw new Error("Formular nicht verfügbar (offline und kein Cache)");
  return state.form;
}

function field(item) {
  const wrap = document.createElement("div");
  wrap.className = "field";
  const label = document.createElement("label");
  label.textContent = item.label;
  label.htmlFor = "f-" + item.oid;
  if (item.required) label.textContent += " *";
  wrap.appendChild(label);

  let input;
  if (item.kind === "code") {
    input = document.createElement("select");
    const empty = document.createElement("option");
    empty.value = "";
    empty.textContent = "bitte wählen";
    input.appendChild(empty);
    for (const option of item.options) {
      const o = document.createElement("option");
      o.value = option;
      o.textContent = option;
      input.appendChild(o);
    }
  } else if (item.kind === "bool") {
    input = document.createElement("select");
    for (const [value, text] of [["", "bitte wählen"], ["false", "nein"], ["true", "ja"]]) {
      const o = document.createElement("option");
      o.value = value;
      o.textContent = text;
      input.appendChild(o);
    }
  } else if (item.kind === "num") {
    input = document.createElement("input");
    input.type = "text";
    input.inputMode = "decimal";
    input.autocomplete = "off";
  } else {
    input = document.createElement("textarea");
    input.rows = 2;
    input.maxLength = 500;
  }
  input.id = "f-" + item.oid;
  input.name = item.oid;
  input.dataset.oid = item.oid;
  input.dataset.kind = item.kind;
  if (item.required) input.required = true;
  wrap.appendChild(input);
  return wrap;
}

function render(form) {
  const host = el("form");
  host.textContent = "";
  for (const item of form.items) host.appendChild(field(item));
  el("subject-label").textContent = state.token;
  el("login").classList.add("hidden");
  el("capture").classList.remove("hidden");
  updateQueueButton();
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

function payload(items) {
  return {
    visit: "V1",
    items,
    device_time: String(Math.floor(Date.now() / 1000)),
    source: "app",
  };
}

async function send(entry) {
  const res = await fetch("/api/v1/events", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-subject-token": state.token,
    },
    body: JSON.stringify(entry.payload),
  });
  if (res.status === 201) return res.json();
  let message = "HTTP " + res.status;
  try {
    const body = await res.json();
    message = body.error || message;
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
      await send(entry);
    } catch (e) {
      entry.error = String(e.message || e);
      remaining.push(entry);
    }
  }
  state.queue = remaining;
  writeQueue();
  updateQueueButton();
}

function updateQueueButton() {
  const btn = el("sync");
  btn.textContent = `Warteschlange senden (${state.queue.length})`;
  btn.disabled = state.queue.length === 0;
}

el("start").addEventListener("click", async () => {
  const token = el("token").value.trim();
  if (!/^S-[0-9a-f]{24}$/.test(token)) {
    el("token").focus();
    el("token").setAttribute("aria-invalid", "true");
    return;
  }
  state.token = token;
  localStorage.setItem(KEY_TOKEN, token);
  try {
    render(await loadForm());
    await flush();
  } catch (e) {
    setStatus(String(e.message || e), "error");
  }
});

el("logout").addEventListener("click", () => {
  state.token = "";
  localStorage.removeItem(KEY_TOKEN);
  el("capture").classList.add("hidden");
  el("login").classList.remove("hidden");
});

el("submit").addEventListener("click", async () => {
  const items = collect();
  const errors = validateClient(items);
  if (errors.length) {
    setStatus(errors.join(" · "), "error");
    return;
  }
  const entry = { queue_id: crypto.randomUUID(), payload: payload(items), at: Date.now() };
  try {
    const result = await send(entry);
    setStatus("Gespeichert · " + result.id.slice(0, 12) + "…", "ok");
    el("form").reset();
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

if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js").catch(() => {});
}

if (state.token) {
  el("token").value = state.token;
  loadForm().then(render).then(flush).catch(() => {});
}
