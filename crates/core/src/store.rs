//! SQLite-Speicher: Subjekte, Schlüssel, Ereignisse, Queries, SDV, Audit.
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
    #[serde(default)]
    pub request_id: Option<String>,
}

impl StoredEvent {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectRow {
    pub pseudonym: String,
    pub site: String,
    pub status: String,
    pub enrolled_at: String,
    pub events: i64,
    pub device_bound: bool,
    pub consent_version: u32,
    pub consent_scopes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRow {
    pub id: i64,
    pub event_id: String,
    pub item_oid: String,
    pub status: String,
    pub message: String,
    pub opened_by: String,
    pub opened_at: String,
    pub answer: Option<String>,
    pub answered_at: Option<String>,
    pub closed_at: Option<String>,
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
                status TEXT NOT NULL, enrolled_at TEXT NOT NULL,
                consent_version INTEGER NOT NULL DEFAULT 0,
                scope_bits TEXT NOT NULL DEFAULT '',
                device_key TEXT, device_bound_at TEXT);
            CREATE TABLE IF NOT EXISTS keydir(
                subject TEXT PRIMARY KEY, nonce BLOB NOT NULL, wrapped BLOB NOT NULL,
                status TEXT NOT NULL, created_at TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS events(
                id TEXT PRIMARY KEY, subject TEXT NOT NULL, study_id TEXT NOT NULL,
                form_id TEXT NOT NULL, form_version INTEGER NOT NULL, visit TEXT NOT NULL,
                source TEXT NOT NULL, role TEXT NOT NULL, device_time TEXT,
                server_time TEXT NOT NULL, knowledge_time TEXT, revises TEXT,
                nonce BLOB NOT NULL, ciphertext BLOB NOT NULL,
                prev_hash TEXT NOT NULL, hash TEXT NOT NULL,
                request_id TEXT, signature TEXT);
            CREATE UNIQUE INDEX IF NOT EXISTS events_request ON events(subject, request_id)
                WHERE request_id IS NOT NULL;
            CREATE INDEX IF NOT EXISTS events_subject ON events(subject, server_time);
            CREATE TABLE IF NOT EXISTS audit(
                id INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL,
                actor TEXT NOT NULL, role TEXT NOT NULL, purpose TEXT NOT NULL,
                action TEXT NOT NULL, object TEXT NOT NULL, result TEXT NOT NULL,
                prev_hash TEXT, hash TEXT);
            CREATE TABLE IF NOT EXISTS queries(
                id INTEGER PRIMARY KEY AUTOINCREMENT, event_id TEXT NOT NULL,
                item_oid TEXT NOT NULL, status TEXT NOT NULL, message TEXT NOT NULL,
                opened_by TEXT NOT NULL, opened_at TEXT NOT NULL,
                answer TEXT, answered_at TEXT, closed_at TEXT);
            CREATE TABLE IF NOT EXISTS sdv(
                event_id TEXT NOT NULL, item_oid TEXT NOT NULL, reviewer TEXT NOT NULL,
                reviewed_at TEXT NOT NULL, result TEXT NOT NULL,
                PRIMARY KEY(event_id, item_oid));
            CREATE TABLE IF NOT EXISTS monitor_links(
                token_hash TEXT PRIMARY KEY, created_at TEXT NOT NULL,
                expires_at TEXT NOT NULL, revoked_at TEXT);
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

    pub fn reset_device(&self, subject: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE subjects SET device_key=NULL, device_bound_at=NULL WHERE pseudonym=?",
            params![subject],
        )?;
        self.audit("system", "admin", "device", "reset_device", subject, "ok")?;
        Ok(())
    }

    pub fn bind_device(&self, subject: &str, public_key: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE subjects SET device_key=?, device_bound_at=? WHERE pseudonym=?",
            params![public_key, now(), subject],
        )?;
        if n == 0 {
            return Err(Error::NotFound("Subjekt".into()));
        }
        self.audit(subject, "patient", "device", "bind_device", subject, "ok")?;
        Ok(())
    }

    pub fn device_key(&self, subject: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT device_key FROM subjects WHERE pseudonym=?",
                params![subject],
                |r| r.get(0),
            )
            .optional()?
            .flatten())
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

    pub fn list_subjects(&self) -> Result<Vec<SubjectRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.pseudonym, s.site, s.status, s.enrolled_at, s.consent_version, s.scope_bits,
                    s.device_key IS NOT NULL,
                    (SELECT COUNT(*) FROM events e WHERE e.subject=s.pseudonym)
             FROM subjects s ORDER BY s.enrolled_at, s.pseudonym",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SubjectRow {
                pseudonym: r.get(0)?,
                site: r.get(1)?,
                status: r.get(2)?,
                enrolled_at: r.get(3)?,
                events: r.get(7)?,
                device_bound: r.get(6)?,
                consent_version: r.get(4)?,
                consent_scopes: r.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn set_consent(&self, subject: &str, version: u32, scopes: &[String]) -> Result<()> {
        self.conn.execute(
            "UPDATE subjects SET consent_version=?, scope_bits=? WHERE pseudonym=?",
            params![version, scopes.join(","), subject],
        )?;
        self.audit(subject, "patient", "consent", "grant", subject, "ok")?;
        Ok(())
    }

    pub fn withdraw(&self, subject: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE subjects SET status='withdrawn' WHERE pseudonym=?",
            params![subject],
        )?;
        self.audit(subject, "patient", "consent", "withdraw", subject, "ok")?;
        Ok(())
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

    pub fn request_exists(&self, subject: &str, request_id: &str) -> Result<Option<StoredEvent>> {
        let id: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM events WHERE subject=? AND request_id=?",
                params![subject, request_id],
                |r| r.get(0),
            )
            .optional()?;
        match id {
            Some(id) => self.get_event(&id).map(Some),
            None => Ok(None),
        }
    }

    pub fn append_event(&self, event: Event) -> Result<StoredEvent> {
        self.append_event_meta(event, None, None)
    }

    pub fn append_event_meta(
        &self,
        mut event: Event,
        request_id: Option<String>,
        signature: Option<String>,
    ) -> Result<StoredEvent> {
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
            request_id,
        };
        stored.hash = stored.digest()?;

        self.conn.execute(
            "INSERT INTO events(id,subject,study_id,form_id,form_version,visit,source,role,
             device_time,server_time,knowledge_time,revises,nonce,ciphertext,prev_hash,hash,
             request_id,signature)
             VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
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
                stored.hash,
                stored.request_id,
                signature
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

    pub fn get_event(&self, id: &str) -> Result<StoredEvent> {
        let mut stmt = self.conn.prepare(
            "SELECT id,subject,study_id,form_id,form_version,visit,source,role,device_time,
                    server_time,knowledge_time,revises,nonce,ciphertext,prev_hash,hash,request_id
             FROM events WHERE id=?",
        )?;
        let stored = stmt
            .query_row(params![id], |r| {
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
                    request_id: r.get(16)?,
                })
            })
            .optional()?;
        stored.ok_or_else(|| Error::NotFound(format!("Ereignis {id}")))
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
                    server_time,knowledge_time,revises,nonce,ciphertext,prev_hash,hash,request_id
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
                request_id: r.get(16)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn events_for_subject(&self, subject: &str) -> Result<Vec<StoredEvent>> {
        Ok(self
            .events()?
            .into_iter()
            .filter(|e| e.event.subject == subject)
            .collect())
    }

    pub fn event_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?)
    }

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

    pub fn open_query(
        &self,
        event_id: &str,
        item_oid: &str,
        message: &str,
        by: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO queries(event_id,item_oid,status,message,opened_by,opened_at)
             VALUES(?,?,?,?,?,?)",
            params![event_id, item_oid, "open", message, by, now()],
        )?;
        let id = self.conn.last_insert_rowid();
        self.audit(by, "monitor", "sdv", "open_query", &id.to_string(), "ok")?;
        Ok(id)
    }

    pub fn answer_query(&self, id: i64, answer: &str, by: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE queries SET answer=?, answered_at=?, status='answered'
             WHERE id=? AND status='open'",
            params![answer, now(), id],
        )?;
        if n == 0 {
            return Err(Error::Conflict("Query nicht offen".into()));
        }
        self.audit(by, "site", "query", "answer_query", &id.to_string(), "ok")?;
        Ok(())
    }

    pub fn close_query(&self, id: i64, by: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE queries SET status='closed', closed_at=? WHERE id=? AND status='answered'",
            params![now(), id],
        )?;
        if n == 0 {
            return Err(Error::Conflict("Query nicht beantwortet".into()));
        }
        self.audit(by, "monitor", "query", "close_query", &id.to_string(), "ok")?;
        Ok(())
    }

    pub fn queries(&self) -> Result<Vec<QueryRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,event_id,item_oid,status,message,opened_by,opened_at,answer,
                    answered_at,closed_at FROM queries ORDER BY id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(QueryRow {
                id: r.get(0)?,
                event_id: r.get(1)?,
                item_oid: r.get(2)?,
                status: r.get(3)?,
                message: r.get(4)?,
                opened_by: r.get(5)?,
                opened_at: r.get(6)?,
                answer: r.get(7)?,
                answered_at: r.get(8)?,
                closed_at: r.get(9)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn set_sdv(
        &self,
        event_id: &str,
        item_oid: &str,
        reviewer: &str,
        result: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO sdv(event_id,item_oid,reviewer,reviewed_at,result) VALUES(?,?,?,?,?)
             ON CONFLICT(event_id,item_oid) DO UPDATE SET reviewer=excluded.reviewer,
               reviewed_at=excluded.reviewed_at, result=excluded.result",
            params![event_id, item_oid, reviewer, now(), result],
        )?;
        self.audit(reviewer, "monitor", "sdv", "set_sdv", event_id, result)?;
        Ok(())
    }

    pub fn sdv_for(&self, event_id: &str) -> Result<Vec<(String, String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT item_oid,reviewer,reviewed_at,result FROM sdv WHERE event_id=? ORDER BY item_oid",
        )?;
        let rows = stmt.query_map(params![event_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn create_monitor_link(&self, token: &str, expires_at: &str) -> Result<()> {
        let hash = pseudonym::hex(&Sha256::digest(token.as_bytes()));
        self.conn.execute(
            "INSERT INTO monitor_links(token_hash,created_at,expires_at) VALUES(?,?,?)",
            params![hash, now(), expires_at],
        )?;
        self.audit("system", "admin", "monitor", "create_link", "monitor", "ok")?;
        Ok(())
    }

    pub fn monitor_link_valid(&self, token: &str) -> Result<bool> {
        let hash = pseudonym::hex(&Sha256::digest(token.as_bytes()));
        let row: Option<(String, Option<String>)> = self
            .conn
            .query_row(
                "SELECT expires_at,revoked_at FROM monitor_links WHERE token_hash=?",
                params![hash],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((expires_at, revoked_at)) = row else {
            return Ok(false);
        };
        if revoked_at.is_some() {
            return Ok(false);
        }
        let expires: i64 = expires_at.parse().unwrap_or(0);
        let now_secs: i64 = now().parse().unwrap_or(0);
        Ok(expires > now_secs)
    }

    pub fn revoke_monitor_links(&self) -> Result<()> {
        self.conn.execute(
            "UPDATE monitor_links SET revoked_at=? WHERE revoked_at IS NULL",
            params![now()],
        )?;
        Ok(())
    }

    /// Audit mit Hash-Kette (prev_hash + hash).
    pub fn audit(
        &self,
        actor: &str,
        role: &str,
        purpose: &str,
        action: &str,
        object: &str,
        result: &str,
    ) -> Result<()> {
        let prev: String = self
            .conn
            .query_row(
                "SELECT hash FROM audit WHERE hash IS NOT NULL ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_else(|| "0".repeat(64));
        let at = now();
        let mut h = Sha256::new();
        h.update(prev.as_bytes());
        h.update(at.as_bytes());
        h.update(actor.as_bytes());
        h.update(role.as_bytes());
        h.update(purpose.as_bytes());
        h.update(action.as_bytes());
        h.update(object.as_bytes());
        h.update(result.as_bytes());
        let hash = pseudonym::hex(&h.finalize());
        self.conn.execute(
            "INSERT INTO audit(at,actor,role,purpose,action,object,result,prev_hash,hash)
             VALUES(?,?,?,?,?,?,?,?,?)",
            params![at, actor, role, purpose, action, object, result, prev, hash],
        )?;
        Ok(())
    }

    pub fn audit_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM audit", [], |r| r.get(0))?)
    }

    pub fn audit_chain_valid(&self) -> Result<bool> {
        let mut stmt = self.conn.prepare(
            "SELECT at,actor,role,purpose,action,object,result,prev_hash,hash
             FROM audit WHERE hash IS NOT NULL ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        })?;
        let mut expected_prev = "0".repeat(64);
        for row in rows {
            let (at, actor, role, purpose, action, object, result, prev, hash) = row?;
            if prev != expected_prev {
                return Ok(false);
            }
            let mut h = Sha256::new();
            h.update(prev.as_bytes());
            h.update(at.as_bytes());
            h.update(actor.as_bytes());
            h.update(role.as_bytes());
            h.update(purpose.as_bytes());
            h.update(action.as_bytes());
            h.update(object.as_bytes());
            h.update(result.as_bytes());
            if pseudonym::hex(&h.finalize()) != hash {
                return Ok(false);
            }
            expected_prev = hash;
        }
        Ok(true)
    }

    /// KEK-Rotation: alle DEKs neu verpacken, additive Version, kein Zeiger-Rollback.
    pub fn rotate_kek(&mut self, new_kek: [u8; 32]) -> Result<usize> {
        let mut stmt = self
            .conn
            .prepare("SELECT subject,nonce,wrapped FROM keydir WHERE status='active'")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, Vec<u8>>(2)?,
            ))
        })?;
        let mut rewrapped = Vec::new();
        for row in rows {
            let (subject, nonce, wrapped) = row?;
            let dek = crypto::unwrap_dek(&self.kek, &nonce, &wrapped, &subject)?;
            let (n2, w2) = crypto::wrap_dek(&new_kek, &dek, &subject)?;
            rewrapped.push((subject, n2, w2));
        }
        for (subject, n2, w2) in &rewrapped {
            self.conn.execute(
                "UPDATE keydir SET nonce=?, wrapped=? WHERE subject=?",
                params![n2, w2, subject],
            )?;
        }
        self.kek = new_kek;
        self.audit("system", "admin", "keys", "rotate_kek", "study", "ok")?;
        Ok(rewrapped.len())
    }

    pub fn kek(&self) -> [u8; 32] {
        self.kek
    }

    pub fn vacuum_into(&self, path: impl AsRef<Path>) -> Result<()> {
        let p = path.as_ref().to_string_lossy().to_string();
        self.conn.execute("VACUUM INTO ?1", params![p])?;
        Ok(())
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
