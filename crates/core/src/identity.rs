//! Identitätsseite: Einwilligungen, getrennt von den Forschungsdaten.
//!
//! Eigene Datenbank, eigene Datei, kein gemeinsamer Join-Schlüssel außer dem
//! Pseudonym (P1). Die Forschungs-DB speichert nur Status und Scope-Bits.

use crate::event::now;
use crate::{Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Consent {
    pub subject: String,
    pub version: u32,
    pub scopes: Vec<String>,
    pub granted_at: String,
    pub withdrawn_at: Option<String>,
}

pub struct IdentityStore {
    conn: Connection,
}

impl IdentityStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS consents(
                subject TEXT PRIMARY KEY,
                version INTEGER NOT NULL,
                scopes TEXT NOT NULL,
                granted_at TEXT NOT NULL,
                withdrawn_at TEXT
            );
            CREATE TABLE IF NOT EXISTS recovery(
                subject TEXT PRIMARY KEY,
                hash TEXT NOT NULL,
                created_at TEXT NOT NULL,
                used_at TEXT
            );
            "#,
        )?;
        Ok(Self { conn })
    }

    pub fn save_recovery(&self, subject: &str, hash: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO recovery(subject,hash,created_at,used_at) VALUES(?,?,?,NULL)",
            params![subject, hash, now()],
        )?;
        Ok(())
    }

    pub fn take_recovery(&self, subject: &str, hash: &str) -> Result<bool> {
        let stored: Option<String> = self
            .conn
            .query_row(
                "SELECT hash FROM recovery WHERE subject=? AND used_at IS NULL",
                params![subject],
                |r| r.get(0),
            )
            .optional()?;
        let Some(stored) = stored else {
            return Ok(false);
        };
        if stored != hash {
            return Ok(false);
        }
        self.conn.execute(
            "UPDATE recovery SET used_at=? WHERE subject=?",
            params![now(), subject],
        )?;
        Ok(true)
    }

    pub fn grant(&self, subject: &str, version: u32, scopes: &[String]) -> Result<()> {
        let scopes_json = serde_json::to_string(scopes)?;
        self.conn.execute(
            "INSERT INTO consents(subject,version,scopes,granted_at,withdrawn_at)
             VALUES(?,?,?,?,NULL)
             ON CONFLICT(subject) DO UPDATE SET version=excluded.version,
               scopes=excluded.scopes, granted_at=excluded.granted_at, withdrawn_at=NULL",
            params![subject, version, scopes_json, now()],
        )?;
        Ok(())
    }

    pub fn withdraw(&self, subject: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE consents SET withdrawn_at=? WHERE subject=? AND withdrawn_at IS NULL",
            params![now(), subject],
        )?;
        if n == 0 {
            return Err(Error::NotFound("keine aktive Einwilligung".into()));
        }
        Ok(())
    }

    pub fn consent(&self, subject: &str) -> Result<Option<Consent>> {
        let row: Option<(u32, String, String, Option<String>)> = self
            .conn
            .query_row(
                "SELECT version,scopes,granted_at,withdrawn_at FROM consents WHERE subject=?",
                params![subject],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        Ok(
            row.map(|(version, scopes, granted_at, withdrawn_at)| Consent {
                subject: subject.to_string(),
                version,
                scopes: serde_json::from_str(&scopes).unwrap_or_default(),
                granted_at,
                withdrawn_at,
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_withdraw_and_recovery_single_use() {
        let dir = std::env::temp_dir().join(format!("st-id-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let id = IdentityStore::open(dir.join("identity.db")).unwrap();

        id.save_recovery("S-1", "hash").unwrap();
        assert!(id.take_recovery("S-1", "hash").unwrap());
        assert!(!id.take_recovery("S-1", "hash").unwrap());
        assert!(!id.take_recovery("S-1", "wrong").unwrap());

        id.grant("S-1", 2, &["core".to_string(), "recontact".to_string()])
            .unwrap();
        let c = id.consent("S-1").unwrap().unwrap();
        assert_eq!(c.version, 2);
        assert!(c.withdrawn_at.is_none());

        id.withdraw("S-1").unwrap();
        assert!(id.consent("S-1").unwrap().unwrap().withdrawn_at.is_some());
    }
}
