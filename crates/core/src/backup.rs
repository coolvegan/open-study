//! Verschlüsseltes Backup: AES-256-GCM mit eigenem Backup-Schlüssel.
//! Format: "STB1" || nonce(12) || ciphertext||tag.

use crate::crypto;
use crate::{Error, Result};
use rand::RngCore;

const MAGIC: &[u8; 4] = b"STB1";
const AAD: &[u8] = b"studytech-backup-v1";

pub fn seal(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>> {
    let mut nonce = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let ct = crypto::encrypt(key, &nonce, AAD, plaintext)?;
    let mut out = Vec::with_capacity(4 + 12 + ct.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

pub fn open(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 4 + 12 || &data[..4] != MAGIC {
        return Err(Error::Crypto("kein Studytech-Backup".into()));
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&data[4..16]);
    crypto::decrypt(key, &nonce, AAD, &data[16..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wrong_key() {
        let key = crypto::random_key();
        let other = crypto::random_key();
        let sealed = seal(&key, b"hello").unwrap();
        assert_eq!(open(&key, &sealed).unwrap(), b"hello");
        assert!(open(&other, &sealed).is_err());
    }
}
