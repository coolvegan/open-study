//! HTTP-Schicht: signierte Erfassung, Consent, Queries, SDV, Export, Admin.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use studytech_core::archive;
use studytech_core::event::{now, Event, Source};
use studytech_core::identity::IdentityStore;
use studytech_core::pseudonym;
use studytech_core::schema::{demo_form, FormDef};
use studytech_core::sig;
use studytech_core::store::{load_or_create_kek, Store};
use tokio::sync::Mutex;
use tower_http::services::ServeDir;

#[derive(Clone)]
struct App {
    store: Arc<Mutex<Store>>,
    identity: Arc<Mutex<IdentityStore>>,
    admin_token: String,
}

#[derive(Serialize)]
struct ErrBody {
    error: String,
    code: &'static str,
}

fn err(status: StatusCode, code: &'static str, msg: impl Into<String>) -> Response {
    (
        status,
        Json(ErrBody {
            error: msg.into(),
            code,
        }),
    )
        .into_response()
}

fn admin(app: &App, h: &HeaderMap) -> bool {
    h.get("x-admin-token")
        .and_then(|v| v.to_str().ok())
        .map(|v| v == app.admin_token)
        .unwrap_or(false)
}

fn header<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(name).and_then(|v| v.to_str().ok())
}

/// Prüft Subjekt-Signatur und Zeitfenster. Gibt das Subjekt zurück.
#[allow(clippy::result_large_err)]
fn verify_subject(
    _app: &App,
    store: &Store,
    h: &HeaderMap,
    method: &str,
    path: &str,
    body: &[u8],
) -> Result<String, Response> {
    let subject = header(h, "x-subject")
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "unauthorized", "X-Subject fehlt"))?
        .to_string();
    let timestamp = header(h, "x-timestamp").ok_or_else(|| {
        err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "X-Timestamp fehlt",
        )
    })?;
    let request_id = header(h, "x-request-id").ok_or_else(|| {
        err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "X-Request-Id fehlt",
        )
    })?;
    let signature = header(h, "x-signature").ok_or_else(|| {
        err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "X-Signature fehlt",
        )
    })?;

    let ts: i64 = timestamp.parse().map_err(|_| {
        err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Zeitstempel ungültig",
        )
    })?;
    let now_secs: i64 = now().parse().unwrap_or(0);
    if (now_secs - ts).abs() > 300 {
        return Err(err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Zeitstempel außerhalb ±300 s",
        ));
    }

    let key = store
        .device_key(&subject)
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, "device", e.to_string()))?
        .ok_or_else(|| {
            err(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Gerät nicht aktiviert",
            )
        })?;

    let msg = sig::signing_message(method, path, timestamp, request_id, body);
    sig::verify(&key, &msg, signature).map_err(|_| {
        err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Signatur ungültig",
        )
    })?;
    Ok(subject)
}

async fn health() -> &'static str {
    "ok"
}

async fn metrics(State(app): State<App>) -> Response {
    let store = app.store.lock().await;
    let events = store.event_count().unwrap_or(-1);
    let subjects = store.list_subjects().map(|s| s.len()).unwrap_or(0);
    let audit = store.audit_count().unwrap_or(-1);
    let chain = store.audit_chain_valid().unwrap_or(false);
    Json(serde_json::json!({
        "events": events, "subjects": subjects, "audit_entries": audit,
        "audit_chain_valid": chain,
    }))
    .into_response()
}

async fn form() -> Json<FormDef> {
    Json(demo_form())
}

#[derive(Deserialize)]
struct EnrollBody {
    site: String,
}

#[derive(Serialize)]
struct EnrollOut {
    subject: String,
    recovery_code: String,
}

async fn enroll(State(app): State<App>, h: HeaderMap, Json(body): Json<EnrollBody>) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let subject = {
        let store = app.store.lock().await;
        match store.enroll(&body.site) {
            Ok(s) => s,
            Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "enroll", e.to_string()),
        }
    };
    let mut code = [0u8; 16];
    {
        use rand::RngCore;
        rand::rngs::OsRng.fill_bytes(&mut code);
    }
    let recovery = pseudonym::hex(&code);
    let hash = pseudonym::hex(&Sha256::digest(recovery.as_bytes()));
    let identity = app.identity.lock().await;
    if let Err(e) = identity.save_recovery(&subject, &hash) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "recovery", e.to_string());
    }
    (
        StatusCode::CREATED,
        Json(EnrollOut {
            subject,
            recovery_code: recovery,
        }),
    )
        .into_response()
}

#[derive(Deserialize)]
struct ActivateBody {
    subject: String,
    recovery_code: String,
    public_key: String,
}

async fn activate(State(app): State<App>, Json(body): Json<ActivateBody>) -> Response {
    let hash = pseudonym::hex(&Sha256::digest(body.recovery_code.as_bytes()));
    {
        let identity = app.identity.lock().await;
        match identity.take_recovery(&body.subject, &hash) {
            Ok(true) => {}
            Ok(false) => {
                return err(
                    StatusCode::UNAUTHORIZED,
                    "unauthorized",
                    "Recovery-Code ungültig",
                )
            }
            Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "recovery", e.to_string()),
        }
    }
    let store = app.store.lock().await;
    match store.bind_device(&body.subject, &body.public_key) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "device", e.to_string()),
    }
}

#[derive(Deserialize)]
struct ConsentBody {
    version: u32,
    scopes: Vec<String>,
}

async fn consent(State(app): State<App>, h: HeaderMap, body: Bytes) -> Response {
    let store = app.store.lock().await;
    let subject = match verify_subject(&app, &store, &h, "POST", "/api/v1/consent", &body) {
        Ok(s) => s,
        Err(r) => return r,
    };
    let parsed: ConsentBody = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return err(StatusCode::BAD_REQUEST, "bad_request", "JSON ungültig"),
    };
    if !parsed.scopes.iter().any(|s| s == "core") {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "Scope 'core' fehlt",
        );
    }
    let identity = app.identity.lock().await;
    if let Err(e) = identity.grant(&subject, parsed.version, &parsed.scopes) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "consent", e.to_string());
    }
    if let Err(e) = store.set_consent(&subject, parsed.version, &parsed.scopes) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "consent", e.to_string());
    }
    (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response()
}

async fn withdraw(State(app): State<App>, h: HeaderMap) -> Response {
    let store = app.store.lock().await;
    let subject = match verify_subject(&app, &store, &h, "POST", "/api/v1/withdraw", b"") {
        Ok(s) => s,
        Err(r) => return r,
    };
    let identity = app.identity.lock().await;
    let _ = identity.withdraw(&subject);
    match store.withdraw(&subject) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "withdraw", e.to_string()),
    }
}

#[derive(Deserialize)]
struct AppendBody {
    visit: String,
    #[serde(default)]
    items: BTreeMap<String, String>,
    #[serde(default)]
    device_time: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    knowledge_time: Option<String>,
    #[serde(default)]
    revises_event_id: Option<String>,
}

async fn append(State(app): State<App>, h: HeaderMap, body: Bytes) -> Response {
    let store = app.store.lock().await;
    let subject = match verify_subject(&app, &store, &h, "POST", "/api/v1/events", &body) {
        Ok(s) => s,
        Err(r) => return r,
    };
    let request_id = header(&h, "x-request-id").unwrap_or_default().to_string();

    if let Ok(Some(existing)) = store.request_exists(&subject, &request_id) {
        return (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": existing.event.id,
                "hash": existing.hash,
                "server_time": existing.event.server_time,
                "idempotent": true,
            })),
        )
            .into_response();
    }

    let parsed: AppendBody = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return err(StatusCode::BAD_REQUEST, "bad_request", "JSON ungültig"),
    };

    // Consent-Gate: ohne aktive Einwilligung keine Erfassung.
    {
        let identity = app.identity.lock().await;
        match identity.consent(&subject) {
            Ok(Some(c)) if c.withdrawn_at.is_none() && c.scopes.iter().any(|s| s == "core") => {}
            Ok(_) => {
                return err(
                    StatusCode::FORBIDDEN,
                    "consent_required",
                    "keine aktive Einwilligung",
                )
            }
            Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "consent", e.to_string()),
        }
    }

    let source = match parsed.source.as_deref() {
        Some("paper") => Source::Paper,
        Some("site") => Source::Site,
        _ => Source::App,
    };
    let role = if source == Source::App {
        "patient"
    } else {
        "nurse"
    };
    let event = Event {
        id: String::new(),
        study_id: String::new(),
        subject: subject.clone(),
        form_id: demo_form().id,
        form_version: demo_form().version,
        visit: parsed.visit,
        source,
        entered_by_role: role.into(),
        device_time: parsed.device_time.or_else(|| Some(now())),
        server_time: String::new(),
        knowledge_time: parsed.knowledge_time,
        revises_event_id: parsed.revises_event_id,
        items: parsed.items,
    };

    let signature = header(&h, "x-signature").map(|s| s.to_string());
    match store.append_event_meta(event, Some(request_id), signature) {
        Ok(stored) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "id": stored.event.id,
                "hash": stored.hash,
                "server_time": stored.event.server_time,
            })),
        )
            .into_response(),
        Err(studytech_core::Error::Validation(v)) => {
            err(StatusCode::UNPROCESSABLE_ENTITY, "validation", v.join("; "))
        }
        Err(studytech_core::Error::NotFound(e)) => err(StatusCode::NOT_FOUND, "not_found", e),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "append", e.to_string()),
    }
}

async fn my_events(State(app): State<App>, h: HeaderMap) -> Response {
    let store = app.store.lock().await;
    let subject = match verify_subject(&app, &store, &h, "GET", "/api/v1/me/events", b"") {
        Ok(s) => s,
        Err(r) => return r,
    };
    let stored = match store.events_for_subject(&subject) {
        Ok(v) => v,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "events", e.to_string()),
    };
    let mut out = Vec::new();
    for s in stored {
        match store.decrypt_event(&s) {
            Ok(event) => out.push(serde_json::json!({
                "id": event.id,
                "visit": event.visit,
                "server_time": event.server_time,
                "items": event.items,
                "revises": event.revises_event_id,
            })),
            Err(_) => out.push(serde_json::json!({"id": s.event.id, "unreadable": true})),
        }
    }
    Json(out).into_response()
}

async fn list_subjects(State(app): State<App>, h: HeaderMap) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.list_subjects() {
        Ok(v) => Json(v).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "subjects", e.to_string()),
    }
}

#[derive(Deserialize)]
struct ResetBody {
    subject: String,
}

async fn reset_device(
    State(app): State<App>,
    h: HeaderMap,
    Json(body): Json<ResetBody>,
) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.reset_device(&body.subject) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "reset", e.to_string()),
    }
}

#[derive(Deserialize)]
struct QueryBody {
    event_id: String,
    item_oid: String,
    message: String,
}

async fn open_query(State(app): State<App>, h: HeaderMap, Json(body): Json<QueryBody>) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.open_query(&body.event_id, &body.item_oid, &body.message, "admin") {
        Ok(id) => (StatusCode::CREATED, Json(serde_json::json!({"id": id}))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "query", e.to_string()),
    }
}

async fn list_queries(State(app): State<App>, h: HeaderMap) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.queries() {
        Ok(v) => Json(v).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "queries", e.to_string()),
    }
}

#[derive(Deserialize)]
struct AnswerBody {
    answer: String,
}

async fn answer_query(
    State(app): State<App>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<AnswerBody>,
) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.answer_query(id, &body.answer, "site") {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::CONFLICT, "query", e.to_string()),
    }
}

async fn close_query(State(app): State<App>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.close_query(id, "monitor") {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::CONFLICT, "query", e.to_string()),
    }
}

#[derive(Deserialize)]
struct SdvBody {
    event_id: String,
    item_oid: String,
    result: String,
}

async fn set_sdv(State(app): State<App>, h: HeaderMap, Json(body): Json<SdvBody>) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.set_sdv(&body.event_id, &body.item_oid, "admin", &body.result) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "sdv", e.to_string()),
    }
}

#[derive(Serialize)]
struct MonitorLink {
    token: String,
    expires_at: String,
}

async fn create_monitor(State(app): State<App>, h: HeaderMap) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let mut b = [0u8; 24];
    {
        use rand::RngCore;
        rand::rngs::OsRng.fill_bytes(&mut b);
    }
    let token = pseudonym::hex(&b);
    let expires: i64 = now().parse::<i64>().unwrap_or(0) + 8 * 3600;
    let expires_at = expires.to_string();
    let store = app.store.lock().await;
    match store.create_monitor_link(&token, &expires_at) {
        Ok(()) => (StatusCode::CREATED, Json(MonitorLink { token, expires_at })).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "monitor", e.to_string()),
    }
}

async fn monitor_subjects(State(app): State<App>, h: HeaderMap) -> Response {
    let token = match header(&h, "x-monitor-token") {
        Some(t) => t.to_string(),
        None => {
            return err(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Monitor-Token fehlt",
            )
        }
    };
    let store = app.store.lock().await;
    match store.monitor_link_valid(&token) {
        Ok(true) => {}
        Ok(false) => {
            return err(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Link ungültig oder abgelaufen",
            )
        }
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "monitor", e.to_string()),
    }
    let subjects = match store.list_subjects() {
        Ok(v) => v,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "subjects", e.to_string()),
    };
    let queries = store.queries().unwrap_or_default();
    Json(serde_json::json!({
        "subjects": subjects.iter().map(|s| serde_json::json!({
            "subject": s.pseudonym, "site": s.site, "events": s.events,
            "open_queries": queries.iter().filter(|q| q.status == "open").count(),
        })).collect::<Vec<_>>(),
    }))
    .into_response()
}

async fn export(State(app): State<App>, h: HeaderMap) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    let events = match store.events() {
        Ok(e) => e,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, "export", e.to_string()),
    };
    match archive::build(&store.study_id, &events, &now()) {
        Ok(bytes) => (
            StatusCode::OK,
            [("content-type", "application/x-tar")],
            bytes,
        )
            .into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, "export", e.to_string()),
    }
}

async fn audit(State(app): State<App>, h: HeaderMap) -> Response {
    if !admin(&app, &h) {
        return err(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    Json(serde_json::json!({
        "entries": store.audit_count().unwrap_or(-1),
        "chain_valid": store.audit_chain_valid().unwrap_or(false),
    }))
    .into_response()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::var("STUDY_DIR").unwrap_or_else(|_| "./data".into()));
    let bind: SocketAddr = std::env::var("BIND")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()?;
    let admin_token = std::env::var("ADMIN_TOKEN").unwrap_or_else(|_| "dev-admin".into());

    std::fs::create_dir_all(&dir)?;
    let kek = load_or_create_kek(dir.join("kek.bin"))?;
    let store = Store::open(dir.join("study.db"), kek, "ST-DEMO")?;
    store.put_form(&demo_form())?;
    let identity = IdentityStore::open(dir.join("identity.db"))?;

    let app = App {
        store: Arc::new(Mutex::new(store)),
        identity: Arc::new(Mutex::new(identity)),
        admin_token,
    };

    let router = Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics))
        .route("/api/v1/form", get(form))
        .route("/api/v1/subjects", get(list_subjects).post(enroll))
        .route("/api/v1/activate", post(activate))
        .route("/api/v1/consent", post(consent))
        .route("/api/v1/withdraw", post(withdraw))
        .route("/api/v1/events", post(append))
        .route("/api/v1/me/events", get(my_events))
        .route("/api/v1/device/reset", post(reset_device))
        .route("/api/v1/queries", get(list_queries).post(open_query))
        .route("/api/v1/queries/{id}/answer", post(answer_query))
        .route("/api/v1/queries/{id}/close", post(close_query))
        .route("/api/v1/sdv", post(set_sdv))
        .route("/api/v1/monitor/links", post(create_monitor))
        .route("/api/v1/monitor/subjects", get(monitor_subjects))
        .route("/api/v1/export", get(export))
        .route("/api/v1/audit", get(audit))
        .fallback_service(ServeDir::new("web"))
        .with_state(app);

    println!("studytech-server auf http://{bind}");
    let listener = tokio::net::TcpListener::bind(bind).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
