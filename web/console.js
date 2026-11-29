// Zentrums-Konsole: Teilnehmer, Queries, SDV, Export. Kein Framework.

const state = { token: sessionStorage.getItem("studytech.admin") || "" };

const el = (id) => document.getElementById(id);

async function api(path, options = {}) {
  const res = await fetch(path, {
    ...options,
    headers: {
      "content-type": "application/json",
      "x-admin-token": state.token,
      ...(options.headers || {}),
    },
  });
  if (res.status === 401) throw new Error("Admin-Token ungültig");
  return res;
}

async function connect() {
  state.token = el("admin").value.trim();
  sessionStorage.setItem("studytech.admin", state.token);
  try {
    const res = await api("/api/v1/subjects");
    if (!res.ok) throw new Error("Verbindung fehlgeschlagen");
    el("login").classList.add("hidden");
    el("app").classList.remove("hidden");
    await refresh();
  } catch (e) {
    el("admin").setAttribute("aria-invalid", "true");
    alert(String(e.message || e));
  }
}

async function refresh() {
  const [subjects, queries, audit] = await Promise.all([
    api("/api/v1/subjects").then((r) => r.json()),
    api("/api/v1/queries").then((r) => r.json()),
    api("/api/v1/audit").then((r) => r.json()),
  ]);
  el("metrics").textContent =
    `${subjects.length} Teilnehmer · ${subjects.reduce((n, s) => n + s.events, 0)} Ereignisse · ` +
    `Audit ${audit.entries} (${audit.chain_valid ? "Kette ok" : "Kette FEHLER"})`;

  const tbody = el("subjects");
  tbody.textContent = "";
  for (const s of subjects) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>${s.pseudonym}</td>
      <td>${s.site}</td>
      <td>${s.events}</td>
      <td>${s.device_bound ? "aktiv" : "—"}</td>
      <td>${s.consent_version > 0 ? "v" + s.consent_version : "—"}</td>
      <td>${s.status}</td>
      <td class="row-actions"></td>`;
    const actions = tr.lastElementChild;
    if (s.device_bound) {
      const reset = document.createElement("button");
      reset.textContent = "Gerät zurücksetzen";
      reset.className = "link";
      reset.onclick = async () => {
        if (!confirm("Gerät zurücksetzen? Der Patient braucht einen neuen Recovery-Code.")) return;
        await api("/api/v1/device/reset", { method: "POST", body: JSON.stringify({ subject: s.pseudonym }) });
        refresh();
      };
      actions.appendChild(reset);
    }
    tbody.appendChild(tr);
  }

  const qbody = el("queries");
  qbody.textContent = "";
  for (const q of queries) {
    const tr = document.createElement("tr");
    tr.innerHTML = `<td>${q.id}</td><td>${q.event_id}</td><td>${q.item_oid}</td><td>${q.status}</td>
      <td>${q.message}</td><td>${q.answer || ""}</td>`;
    const actions = document.createElement("td");
    actions.className = "row-actions";
    if (q.status === "open") {
      const input = document.createElement("input");
      input.placeholder = "Antwort";
      input.className = "small-input";
      const btn = document.createElement("button");
      btn.textContent = "Antworten";
      btn.onclick = async () => {
        await api(`/api/v1/queries/${q.id}/answer`, {
          method: "POST",
          body: JSON.stringify({ answer: input.value }),
        });
        refresh();
      };
      actions.append(input, btn);
    }
    if (q.status === "answered") {
      const btn = document.createElement("button");
      btn.textContent = "Schließen";
      btn.onclick = async () => {
        await api(`/api/v1/queries/${q.id}/close`, { method: "POST", body: "{}" });
        refresh();
      };
      actions.appendChild(btn);
    }
    tr.appendChild(actions);
    qbody.appendChild(tr);
  }
}

el("connect").addEventListener("click", connect);
el("logout").addEventListener("click", () => {
  sessionStorage.removeItem("studytech.admin");
  location.reload();
});

el("q-open").addEventListener("click", async () => {
  await api("/api/v1/queries", {
    method: "POST",
    body: JSON.stringify({
      event_id: el("q-event").value.trim(),
      item_oid: el("q-item").value.trim(),
      message: el("q-msg").value.trim(),
    }),
  });
  el("q-msg").value = "";
  refresh();
});

el("sdv-save").addEventListener("click", async () => {
  const res = await api("/api/v1/sdv", {
    method: "POST",
    body: JSON.stringify({
      event_id: el("sdv-event").value.trim(),
      item_oid: el("sdv-item").value.trim(),
      result: el("sdv-result").value,
    }),
  });
  el("sdv-out").textContent = res.ok ? "SDV gespeichert" : "Fehler";
});

el("monitor").addEventListener("click", async () => {
  const res = await api("/api/v1/monitor/links", { method: "POST", body: "{}" });
  const data = await res.json();
  const expires = new Date(Number(data.expires_at) * 1000).toLocaleString();
  el("monitor-out").textContent = `Token: ${data.token} · gültig bis ${expires}`;
});

el("export").addEventListener("click", async () => {
  const res = await api("/api/v1/export");
  const blob = await res.blob();
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `studytech-archive-${Date.now()}.tar`;
  a.click();
  URL.revokeObjectURL(url);
});

if (state.token) {
  el("admin").value = state.token;
  connect();
}
