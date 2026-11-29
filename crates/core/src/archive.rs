//! Archiv: tar + NDJSON-Metadaten + Manifest + Merkle-Baum.
//!
//! Der Container enthält nur Ciphertext und Metadaten, keine Items im Klartext.
//! Die Prüfung ist ohne Schlüssel möglich (Verifier).

use crate::pseudonym;
use crate::store::StoredEvent;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordMeta {
    pub id: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub study_id: String,
    pub created_at: String,
    pub event_count: usize,
    pub schema_version: String,
    pub merkle_root: String,
    pub records: Vec<RecordMeta>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub ok: bool,
    pub events: usize,
    pub merkle_root: String,
    pub problems: Vec<String>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    pseudonym::hex(&Sha256::digest(bytes))
}

fn leaf_hash(bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([0u8]);
    h.update(bytes);
    h.finalize().into()
}

fn node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([1u8]);
    h.update(left);
    h.update(right);
    h.finalize().into()
}

pub fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return [0u8; 32];
    }
    let mut level: Vec<[u8; 32]> = leaves.to_vec();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for pair in level.chunks(2) {
            if pair.len() == 2 {
                next.push(node_hash(&pair[0], &pair[1]));
            } else {
                next.push(pair[0]);
            }
        }
        level = next;
    }
    level[0]
}

/// Baut das Archiv. Gibt die tar-Bytes zurück.
pub fn build(study_id: &str, events: &[StoredEvent], created_at: &str) -> Result<Vec<u8>> {
    let mut records = Vec::new();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut leaves = Vec::new();

    for stored in events {
        let bytes = stored.canonical_bytes()?;
        let digest = sha256_hex(&bytes);
        leaves.push(leaf_hash(&bytes));
        records.push(RecordMeta {
            id: stored.event.id.clone(),
            sha256: digest,
        });
        entries.push((format!("records/{}.json", stored.event.id), bytes));
    }

    let root = merkle_root(&leaves);
    let manifest = Manifest {
        study_id: study_id.to_string(),
        created_at: created_at.to_string(),
        event_count: events.len(),
        schema_version: SCHEMA_VERSION.to_string(),
        merkle_root: pseudonym::hex(&root),
        records,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    let merkle = serde_json::json!({
        "root": pseudonym::hex(&root),
        "leaves": leaves.iter().map(|l| pseudonym::hex(l)).collect::<Vec<_>>(),
    });

    let mut builder = tar::Builder::new(Vec::new());
    builder.mode(tar::HeaderMode::Deterministic);
    append(&mut builder, "manifest.json", &manifest_bytes)?;
    append(
        &mut builder,
        "merkle.json",
        &serde_json::to_vec_pretty(&merkle)?,
    )?;
    for (name, bytes) in &entries {
        append(&mut builder, name, bytes)?;
    }
    Ok(builder.into_inner()?)
}

fn append(builder: &mut tar::Builder<Vec<u8>>, name: &str, bytes: &[u8]) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_size(bytes.len() as u64);
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_cksum();
    builder.append_data(&mut header, name, bytes)?;
    Ok(())
}

/// Prüft das Archiv ohne Schlüssel: Hashes, Merkle-Root, Vollständigkeit.
pub fn verify(bytes: &[u8]) -> Result<Report> {
    let mut archive = tar::Archive::new(bytes);
    let mut manifest: Option<Manifest> = None;
    let mut merkle: Option<serde_json::Value> = None;
    let mut records: Vec<(String, Vec<u8>)> = Vec::new();
    let mut problems = Vec::new();

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().to_string();
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf)?;
        match path.as_str() {
            "manifest.json" => manifest = Some(serde_json::from_slice(&buf)?),
            "merkle.json" => merkle = Some(serde_json::from_slice(&buf)?),
            p if p.starts_with("records/") => {
                let id = p.trim_start_matches("records/").trim_end_matches(".json");
                records.push((id.to_string(), buf));
            }
            _ => problems.push(format!("unerwarteter Eintrag: {path}")),
        }
    }

    let manifest = manifest.ok_or_else(|| Error::NotFound("manifest.json fehlt".into()))?;
    let merkle = merkle.ok_or_else(|| Error::NotFound("merkle.json fehlt".into()))?;

    if records.len() != manifest.event_count {
        problems.push(format!(
            "Ereigniszahl weicht ab: {} im Manifest, {} im Archiv",
            manifest.event_count,
            records.len()
        ));
    }

    let mut leaves = Vec::new();
    for (id, bytes) in &records {
        let digest = sha256_hex(bytes);
        match manifest.records.iter().find(|r| &r.id == id) {
            Some(meta) if meta.sha256 == digest => {
                leaves.push(leaf_hash(bytes));
            }
            Some(_) => problems.push(format!("Hash weicht ab: {id}")),
            None => problems.push(format!("Record nicht im Manifest: {id}")),
        }
    }
    for meta in &manifest.records {
        if !records.iter().any(|(id, _)| id == &meta.id) {
            problems.push(format!("Record fehlt im Archiv: {}", meta.id));
        }
    }

    let root = pseudonym::hex(&merkle_root(&leaves));
    if root != manifest.merkle_root {
        problems.push(format!(
            "Merkle-Root weicht ab: berechnet {root}, Manifest {}",
            manifest.merkle_root
        ));
    }
    if let Some(listed) = merkle.get("root").and_then(|v| v.as_str()) {
        if listed != root {
            problems.push("merkle.json passt nicht zum Manifest".into());
        }
    }

    Ok(Report {
        ok: problems.is_empty(),
        events: records.len(),
        merkle_root: root,
        problems,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{Event, Source};
    use crate::schema::demo_form;

    fn stored(id: &str, subject: &str) -> StoredEvent {
        let mut items = std::collections::BTreeMap::new();
        items.insert("VITAL.SYS".to_string(), "120".to_string());
        let event = Event {
            id: id.into(),
            study_id: "ST-1".into(),
            subject: subject.into(),
            form_id: demo_form().id,
            form_version: 1,
            visit: "V1".into(),
            source: Source::App,
            entered_by_role: "nurse".into(),
            device_time: Some("1".into()),
            server_time: "2".into(),
            knowledge_time: None,
            revises_event_id: None,
            items,
        };
        let mut s = StoredEvent {
            event,
            nonce: vec![0u8; 12],
            ciphertext: vec![1, 2, 3],
            prev_hash: "0".repeat(64),
            hash: String::new(),
            request_id: None,
        };
        s.hash = s.digest().unwrap();
        s
    }

    #[test]
    fn roundtrip_and_tamper_detection() {
        let events = vec![stored("e-1", "S-1"), stored("e-2", "S-2")];
        let bytes = build("ST-1", &events, "123").unwrap();
        let report = verify(&bytes).unwrap();
        assert!(report.ok, "{:?}", report.problems);
        assert_eq!(report.events, 2);

        let mut tampered = bytes.clone();
        let pos = tampered.len() / 2;
        tampered[pos] ^= 0xff;
        let report = verify(&tampered).unwrap();
        assert!(!report.ok || report.events == 0);
    }

    #[test]
    fn empty_archive_is_valid() {
        let bytes = build("ST-1", &[], "1").unwrap();
        let report = verify(&bytes).unwrap();
        assert!(report.ok);
        assert_eq!(report.events, 0);
    }
}
