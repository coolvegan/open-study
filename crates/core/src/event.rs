//! Ereignis: unveränderlich, kanonisch hashbar, mit Provenienz.

use crate::canonical;
use crate::schema::FormDef;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    App,
    Paper,
    Site,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub study_id: String,
    pub subject: String,
    pub form_id: String,
    pub form_version: u32,
    pub visit: String,
    pub source: Source,
    pub entered_by_role: String,
    pub device_time: Option<String>,
    pub server_time: String,
    pub knowledge_time: Option<String>,
    pub revises_event_id: Option<String>,
    pub items: BTreeMap<String, String>,
}

impl Event {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        let value = serde_json::to_value(self)?;
        canonical::to_bytes(&value)
    }

    pub fn digest(&self) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(self.canonical_bytes()?);
        Ok(crate::pseudonym::hex(&hasher.finalize()))
    }

    /// Validiert die Items gegen die Formulardefinition.
    pub fn validate(&self, form: &FormDef) -> Result<()> {
        if form.id != self.form_id || form.version != self.form_version {
            return Err(Error::Conflict(
                "Formularversion passt nicht zum Ereignis".into(),
            ));
        }
        form.validate(&self.items)
    }
}

/// Zeitstempel als Unix-Sekunden (P1). RFC-3339 folgt mit der Anzeige.
pub fn now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}
