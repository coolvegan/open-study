//! ECDSA P-256 (WebCrypto-kompatibel): Signaturprüfung für Geräte-Anfragen.

use crate::pseudonym;
use crate::{Error, Result};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

/// Nachricht, die ein Gerät signiert: Methode, Pfad, Zeit, Request-ID, Body.
pub fn signing_message(
    method: &str,
    path: &str,
    timestamp: &str,
    request_id: &str,
    body: &[u8],
) -> Vec<u8> {
    let mut msg = Vec::new();
    msg.extend_from_slice(method.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(path.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(timestamp.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(request_id.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(body);
    msg
}

pub fn verify(public_key_hex: &str, message: &[u8], signature_hex: &str) -> Result<()> {
    let key_bytes = pseudonym::unhex(public_key_hex)
        .ok_or_else(|| Error::Crypto("Public-Key ist kein Hex".into()))?;
    let sig_bytes = pseudonym::unhex(signature_hex)
        .ok_or_else(|| Error::Crypto("Signatur ist kein Hex".into()))?;
    let key = VerifyingKey::from_sec1_bytes(&key_bytes)
        .map_err(|_| Error::Crypto("Public-Key ungültig".into()))?;
    let sig = Signature::from_slice(&sig_bytes)
        .map_err(|_| Error::Crypto("Signaturformat ungültig".into()))?;
    key.verify(message, &sig)
        .map_err(|_| Error::Crypto("Signatur falsch".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::{SigningKey, VerifyingKey};

    fn keypair() -> (SigningKey, String) {
        let sk = SigningKey::from_bytes(&[7u8; 32].into()).unwrap();
        let vk = VerifyingKey::from(&sk);
        let point = vk.to_encoded_point(false);
        (sk, pseudonym::hex(point.as_bytes()))
    }

    #[test]
    fn verifies_valid_and_rejects_tampered() {
        let (sk, pk) = keypair();
        let msg = signing_message("POST", "/api/v1/events", "123", "req-1", b"{\"a\":1}");
        let sig: Signature = sk.sign(&msg);
        let sig_hex = pseudonym::hex(&sig.to_bytes());
        assert!(verify(&pk, &msg, &sig_hex).is_ok());

        let mut changed = msg.clone();
        changed.push(b' ');
        assert!(verify(&pk, &changed, &sig_hex).is_err());
    }
}
