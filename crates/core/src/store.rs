//! SQLite-Speicher: Subjekte, Schlüsselverzeichnis, Ereignisse, Audit.
//!
//! Kein Netzwerk-Listener; die Datei ist der einzige Zugang (REQ-OPS-01).

use crate::canonical;
use crate::crypto;
use crate::event::{now, Event, Source};
use crate::pseudonym;
use crate::schema::FormDef;
use crate::{Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct Store {
    conn: Connection,
    kek: [u8; 32],
    pub study_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEvent {
    pub event: Event,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
    pub prev_hash: String,
    pub hash: String,
}

impl StoredEvent {
    /// Kanonischer Record ohne Klartext-Items: bindet Ciphertext und Metadaten.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        let value = serde_json::json!({
            "id": self.event.id,
            "study_id": self.event.study_id,
            "subject": self.event.subject,
            "form_id": self.event.form_id,
            "form_version": self.event.form_version,
            "visit": self.event.visit,
            "source": self.event.source,
            "entered_by_role": self.event.entered_by_role,
            "device_time": self.event.device_time,
            "server_time": self.event.server_time,
            "knowledge_time": self.event.knowledge_time,
            "revises_event_id": self.event.revises_event_id,
            "prev_hash": self.prev_hash,
            "nonce": pseudonym::hex(&self.nonce),
            "ciphertext": pseudonym::hex(&self.ciphertext),
        });
        canonical::to_bytes(&value)
    }

    pub fn digest(&self) -> Result<String> {
        let mut h = Sha256::new();
        h.update(self.canonical_bytes()?);
        Ok(pseudonym::hex(&h.finalize()))
    }
}

impl Store {
    pub fn open(path: impl AsRef<Path>, kek: [u8; 32], study_id: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let store = Store {
            conn,
            kek,
            study_id: study_id.to_string(),
        };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS forms(
                study_id TEXT NOT NULL, id TEXT NOT NULL, version INTEGER NOT NULL,
                json TEXT NOT NULL, published_at TEXT NOT NULL,
                PRIMARY KEY(study_id, id, version));
            CREATE TABLE IF NOT EXISTS subjects(
                pseudonym TEXT PRIMARY KEY, study_id TEXT NOT NULL, site TEXT NOT NULL,
                status TEXT NOT NULL, enrolled_at TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS keydir(
                subject TEXT PRIMARY KEY, nonce BLOB NOT NULL, wrapped BLOB NOT NULL,
                status TEXT NOT NULL, created_at TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS events(
                id TEXT PRIMARY KEY, subject TEXT NOT NULL, study_id TEXT NOT NULL,
                form_id TEXT NOT NULL, form_version INTEGER NOT NULL, visit TEXT NOT NULL,
                source TEXT NOT NULL, role TEXT NOT NULL, device_time TEXT,
                server_time TEXT NOT NULL, knowledge_time TEXT, revises TEXT,
                nonce BLOB NOT NULL, ciphertext BLOB NOT NULL,
                prev_hash TEXT NOT NULL, hash TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS events_subject ON events(subject, server_time);
            CREATE TABLE IF NOT EXISTS audit(
                id INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL,
                actor TEXT NOT NULL, role TEXT NOT NULL, purpose TEXT NOT NULL,
                action TEXT NOT NULL, object TEXT NOT NULL, result TEXT NOT NULL);
            "#,
        )?;
        Ok(())
    }

    pub fn put_form(&self, form: &FormDef) -> Result<()> {
        let json = serde_json::to_string(form)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO forms(study_id,id,version,json,published_at) VALUES(?,?,?,?,?)",
            params![self.study_id, form.id, form.version, json, now()],
        )?;
        self.audit("system", "system", "schema", "publish_form", &form.id, "ok")?;
        Ok(())
    }

    pub fn get_form(&self, id: &str, version: u32) -> Result<FormDef> {
        let json: Option<String> = self
            .conn
            .query_row(
                "SELECT json FROM forms WHERE study_id=? AND id=? AND version=?",
                params![self.study_id, id, version],
                |r| r.get(0),
            )
            .optional()?;
        match json {
            Some(j) => Ok(serde_json::from_str(&j)?),
            None => Err(Error::NotFound(format!("Formular {id} v{version}"))),
        }
    }

    pub fn enroll(&self, site: &str) -> Result<String> {
        let subject = pseudonym::new_pseudonym();
        self.conn.execute(
            "INSERT INTO subjects(pseudonym,study_id,site,status,enrolled_at) VALUES(?,?,?,?,?)",
            params![subject, self.study_id, site, "enrolled", now()],
        )?;
        let dek = crypto::random_key();
        let (nonce, wrapped) = crypto::wrap_dek(&self.kek, &dek, &subject)?;
        self.conn.execute(
            "INSERT INTO keydir(subject,nonce,wrapped,status,created_at) VALUES(?,?,?,?,?)",
            params![subject, nonce, wrapped, "active", now()],
        )?;
        self.audit("system", "site", "enrollment", "enroll", &subject, "ok")?;
        Ok(subject)
    }

    pub fn subject_status(&self, subject: &str) -> Result<String> {
        let s: Option<String> = self
            .conn
            .query_row(
                "SELECT status FROM subjects WHERE pseudonym=?",
                params![subject],
                |r| r.get(0),
            )
            .optional()?;
        s.ok_or_else(|| Error::NotFound(format!("Subjekt {subject}")))
    }

    fn subject_dek(&self, subject: &str) -> Result<[u8; 32]> {
        let (nonce, wrapped): (Vec<u8>, Vec<u8>) = self
            .conn
            .query_row(
                "SELECT nonce,wrapped FROM keydir WHERE subject=? AND status='active'",
                params![subject],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| Error::NotFound("Schlüssel (geschreddert oder unbekannt)".into()))?;
        crypto::unwrap_dek(&self.kek, &nonce, &wrapped, subject)
    }

    pub fn append_event(&self, mut event: Event) -> Result<StoredEvent> {
        let form = self.get_form(&event.form_id, event.form_version)?;
        event.validate(&form)?;
        if event.id.is_empty() {
            event.id = pseudonym::new_event_id();
        }
        if event.study_id.is_empty() {
            event.study_id = self.study_id.clone();
        }
        if event.server_time.is_empty() {
            event.server_time = now();
        }

        let prev_hash: String = self
            .conn
            .query_row(
                "SELECT hash FROM events WHERE subject=? ORDER BY server_time DESC, id DESC LIMIT 1",
                params![event.subject],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_else(|| "0".repeat(64));

        let dek = self.subject_dek(&event.subject)?;
        let nonce = crypto::event_nonce(&dek, &event.id);
        let aad = crypto::event_aad(&event.subject, &event.id, event.form_version);
        let plaintext = canonical::to_bytes(&serde_json::to_value(&event)?)?;
        let ciphertext = crypto::encrypt(&dek, &nonce, &aad, &plaintext)?;

        let mut stored = StoredEvent {
            event,
            nonce: nonce.to_vec(),
            ciphertext,
            prev_hash,
            hash: String::new(),
        };
        stored.hash = stored.digest()?;

        self.conn.execute(
            "INSERT INTO events(id,subject,study_id,form_id,form_version,visit,source,role,
             device_time,server_time,knowledge_time,revises,nonce,ciphertext,prev_hash,hash)
             VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                stored.event.id,
                stored.event.subject,
                stored.event.study_id,
                stored.event.form_id,
                stored.event.form_version,
                stored.event.visit,
                match stored.event.source {
                    Source::App => "app",
                    Source::Paper => "paper",
                    Source::Site => "site",
                },
                stored.event.entered_by_role,
                stored.event.device_time,
                stored.event.server_time,
                stored.event.knowledge_time,
                stored.event.revises_event_id,
                stored.nonce,
                stored.ciphertext,
                stored.prev_hash,
                stored.hash
            ],
        )?;
        self.audit(
            &stored.event.subject,
            &stored.event.entered_by_role,
            "capture",
            "append_event",
            &stored.event.id,
            "ok",
        )?;
        Ok(stored)
    }

    pub fn decrypt_event(&self, stored: &StoredEvent) -> Result<Event> {
        let dek = self.subject_dek(&stored.event.subject)?;
        let mut nonce = [0u8; 12];
        if stored.nonce.len() != 12 {
            return Err(Error::Crypto("ungültige Nonce".into()));
        }
        nonce.copy_from_slice(&stored.nonce);
        let aad = crypto::event_aad(
            &stored.event.subject,
            &stored.event.id,
            stored.event.form_version,
        );
        let plain = crypto::decrypt(&dek, &nonce, &aad, &stored.ciphertext)?;
        Ok(serde_json::from_slice(&plain)?)
    }

    pub fn events(&self) -> Result<Vec<StoredEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,subject,study_id,form_id,form_version,visit,source,role,device_time,
                    server_time,knowledge_time,revises,nonce,ciphertext,prev_hash,hash
             FROM events ORDER BY server_time, id",
        )?;
        let rows = stmt.query_map([], |r| {
            let source = match r.get::<_, String>(6)?.as_str() {
                "paper" => Source::Paper,
                "site" => Source::Site,
                _ => Source::App,
            };
            Ok(StoredEvent {
                event: Event {
                    id: r.get(0)?,
                    subject: r.get(1)?,
                    study_id: r.get(2)?,
                    form_id: r.get(3)?,
                    form_version: r.get(4)?,
                    visit: r.get(5)?,
                    source,
                    entered_by_role: r.get(7)?,
                    device_time: r.get(8)?,
                    server_time: r.get(9)?,
                    knowledge_time: r.get(10)?,
                    revises_event_id: r.get(11)?,
                    items: Default::default(),
                },
                nonce: r.get(12)?,
                ciphertext: r.get(13)?,
                prev_hash: r.get(14)?,
                hash: r.get(15)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn event_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?)
    }

    /// Crypto-Shredding: Schlüssel zerstören, Daten unlesbar machen.
    pub fn shred(&self, subject: &str) -> Result<()> {
        let n = self
            .conn
            .execute("DELETE FROM keydir WHERE subject=?", params![subject])?;
        if n == 0 {
            return Err(Error::NotFound("kein Schlüssel für Subjekt".into()));
        }
        self.conn.execute(
            "UPDATE subjects SET status='withdrawn' WHERE pseudonym=?",
            params![subject],
        )?;
        self.audit("system", "site", "withdrawal", "shred", subject, "ok")?;
        Ok(())
    }

    pub fn audit(
        &self,
        actor: &str,
        role: &str,
        purpose: &str,
        action: &str,
        object: &str,
        result: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO audit(at,actor,role,purpose,action,object,result) VALUES(?,?,?,?,?,?,?)",
            params![now(), actor, role, purpose, action, object, result],
        )?;
        Ok(())
    }

    /// Konsistenter Snapshot der Datenbank (SQLite `VACUUM INTO`).
    pub fn vacuum_into(&self, path: impl AsRef<Path>) -> Result<()> {
        let p = path.as_ref().to_string_lossy().to_string();
        self.conn.execute("VACUUM INTO ?1", params![p])?;
        Ok(())
    }

    pub fn audit_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM audit", [], |r| r.get(0))?)
    }
}

/// Lädt oder erzeugt den KEK aus einer Datei (0600).
pub fn load_or_create_kek(path: impl AsRef<Path>) -> Result<[u8; 32]> {
    let path = path.as_ref();
    if path.exists() {
        let bytes = std::fs::read(path)?;
        if bytes.len() != 32 {
            return Err(Error::Crypto("KEK-Datei hat falsche Länge".into()));
        }
        let mut k = [0u8; 32];
        k.copy_from_slice(&bytes);
        return Ok(k);
    }
    let kek = crypto::random_key();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, kek)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(kek)
}
