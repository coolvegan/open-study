//! AES-256-GCM, abgeleitete Nonces, Schlüsselverpackung, Crypto-Shredding.

use crate::{Error, Result};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;

pub const KEY_LEN: usize = 32;

pub fn random_key() -> [u8; KEY_LEN] {
    let mut key = [0u8; KEY_LEN];
    rand::rngs::OsRng.fill_bytes(&mut key);
    key
}

fn cipher(key: &[u8; KEY_LEN]) -> Aes256Gcm {
    let k = Key::<Aes256Gcm>::from_slice(key);
    Aes256Gcm::new(k)
}

/// Nonce für ein Ereignis: deterministisch aus DEK und Ereignis-ID.
/// Ein Ereignis wird nie neu verschlüsselt, damit ist (DEK, Nonce) eindeutig.
pub fn event_nonce(dek: &[u8; KEY_LEN], event_id: &str) -> [u8; 12] {
    let hk = Hkdf::<Sha256>::new(None, dek);
    let mut out = [0u8; 12];
    let info = format!("event-nonce:{event_id}");
    hk.expand(info.as_bytes(), &mut out)
        .expect("12 Bytes sind gültige HKDF-Ausgabelänge");
    out
}

pub fn encrypt(
    dek: &[u8; KEY_LEN],
    nonce: &[u8; 12],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>> {
    cipher(dek)
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| Error::Crypto("Verschlüsselung fehlgeschlagen".into()))
}

pub fn decrypt(
    dek: &[u8; KEY_LEN],
    nonce: &[u8; 12],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>> {
    cipher(dek)
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| {
            Error::Crypto("Entschlüsselung fehlgeschlagen (Schlüssel oder AAD falsch)".into())
        })
}

/// Verpackt einen DEK mit dem KEK (AES-256-GCM, AAD bindet das Subjekt).
pub fn wrap_dek(
    kek: &[u8; KEY_LEN],
    dek: &[u8; KEY_LEN],
    subject: &str,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut nonce = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let ct = encrypt(kek, &nonce, subject.as_bytes(), dek)?;
    Ok((nonce.to_vec(), ct))
}

pub fn unwrap_dek(
    kek: &[u8; KEY_LEN],
    nonce: &[u8],
    ct: &[u8],
    subject: &str,
) -> Result<[u8; KEY_LEN]> {
    if nonce.len() != 12 {
        return Err(Error::Crypto("ungültige Nonce-Länge".into()));
    }
    let mut n = [0u8; 12];
    n.copy_from_slice(nonce);
    let plain = decrypt(kek, &n, subject.as_bytes(), ct)?;
    if plain.len() != KEY_LEN {
        return Err(Error::Crypto("ungültige DEK-Länge".into()));
    }
    let mut dek = [0u8; KEY_LEN];
    dek.copy_from_slice(&plain);
    Ok(dek)
}

/// AAD für ein Ereignis: bindet Subjekt, Ereignis-ID und Formularversion.
pub fn event_aad(subject: &str, event_id: &str, form_version: u32) -> Vec<u8> {
    format!("v1|{subject}|{event_id}|{form_version}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_aad_binding() {
        let dek = random_key();
        let nonce = event_nonce(&dek, "evt-1");
        let aad = event_aad("S-1", "evt-1", 1);
        let ct = encrypt(&dek, &nonce, &aad, b"{\"a\":1}").unwrap();
        let pt = decrypt(&dek, &nonce, &aad, &ct).unwrap();
        assert_eq!(pt, b"{\"a\":1}");

        let other = event_aad("S-2", "evt-1", 1);
        assert!(decrypt(&dek, &nonce, &other, &ct).is_err());
    }

    #[test]
    fn nonce_is_unique_per_event() {
        let dek = random_key();
        assert_ne!(event_nonce(&dek, "a"), event_nonce(&dek, "b"));
    }

    #[test]
    fn wrap_roundtrip_is_subject_bound() {
        let kek = random_key();
        let dek = random_key();
        let (n, ct) = wrap_dek(&kek, &dek, "S-1").unwrap();
        assert_eq!(unwrap_dek(&kek, &n, &ct, "S-1").unwrap(), dek);
        assert!(unwrap_dek(&kek, &n, &ct, "S-2").is_err());
    }
}
