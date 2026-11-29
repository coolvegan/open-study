//! HTTP-Schicht: Ingestion, Formular, Export, Admin. Kein DB-Port, nur Unix-Socket
//! oder Loopback (P1).

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use studytech_core::archive;
use studytech_core::event::{now, Event, Source};
use studytech_core::schema::{demo_form, FormDef};
use studytech_core::store::{load_or_create_kek, Store};
use tokio::sync::Mutex;
use tower_http::services::ServeDir;

#[derive(Clone)]
struct App {
    store: Arc<Mutex<Store>>,
    admin_token: String,
}

#[derive(Deserialize)]
struct EnrollBody {
    site: String,
}

#[derive(Serialize)]
struct EnrollResponse {
    subject: String,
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

#[derive(Serialize)]
struct AppendResponse {
    id: String,
    hash: String,
    server_time: String,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    code: &'static str,
}

fn error(status: StatusCode, code: &'static str, msg: impl Into<String>) -> Response {
    (
        status,
        Json(ErrorBody {
            error: msg.into(),
            code,
        }),
    )
        .into_response()
}

fn is_admin(app: &App, headers: &HeaderMap) -> bool {
    headers
        .get("x-admin-token")
        .and_then(|v| v.to_str().ok())
        .map(|v| v == app.admin_token)
        .unwrap_or(false)
}

async fn health() -> &'static str {
    "ok"
}

async fn form() -> Json<FormDef> {
    Json(demo_form())
}

async fn enroll(
    State(app): State<App>,
    headers: HeaderMap,
    Json(body): Json<EnrollBody>,
) -> Response {
    if !is_admin(&app, &headers) {
        return error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    match store.enroll(&body.site) {
        Ok(subject) => (StatusCode::CREATED, Json(EnrollResponse { subject })).into_response(),
        Err(e) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "enroll_failed",
            e.to_string(),
        ),
    }
}

async fn append(
    State(app): State<App>,
    headers: HeaderMap,
    Json(body): Json<AppendBody>,
) -> Response {
    let subject = match headers.get("x-subject-token").and_then(|v| v.to_str().ok()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => {
            return error(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Subjekt-Token fehlt",
            )
        }
    };

    let source = match body.source.as_deref() {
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
        visit: body.visit,
        source,
        entered_by_role: role.into(),
        device_time: body.device_time.or_else(|| Some(now())),
        server_time: String::new(),
        knowledge_time: body.knowledge_time,
        revises_event_id: body.revises_event_id,
        items: body.items,
    };

    let store = app.store.lock().await;
    match store.append_event(event) {
        Ok(stored) => (
            StatusCode::CREATED,
            Json(AppendResponse {
                id: stored.event.id,
                hash: stored.hash,
                server_time: stored.event.server_time,
            }),
        )
            .into_response(),
        Err(studytech_core::Error::Validation(errors)) => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            errors.join("; "),
        ),
        Err(studytech_core::Error::NotFound(e)) => error(StatusCode::NOT_FOUND, "not_found", e),
        Err(e) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "append_failed",
            e.to_string(),
        ),
    }
}

async fn export(State(app): State<App>, headers: HeaderMap) -> Response {
    if !is_admin(&app, &headers) {
        return error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Admin-Token fehlt",
        );
    }
    let store = app.store.lock().await;
    let events = match store.events() {
        Ok(e) => e,
        Err(e) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "export_failed",
                e.to_string(),
            )
        }
    };
    match archive::build(&store.study_id, &events, &now()) {
        Ok(bytes) => (
            StatusCode::OK,
            [("content-type", "application/x-tar")],
            bytes,
        )
            .into_response(),
        Err(e) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "export_failed",
            e.to_string(),
        ),
    }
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

    let app = Arc::new(App {
        store: Arc::new(Mutex::new(store)),
        admin_token,
    });

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/v1/form", get(form))
        .route("/api/v1/subjects", post(enroll))
        .route("/api/v1/events", post(append))
        .route("/api/v1/export", get(export))
        .fallback_service(ServeDir::new("web"))
        .with_state((*app).clone());

    println!("studytech-server auf http://{bind}");
    let listener = tokio::net::TcpListener::bind(bind).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
