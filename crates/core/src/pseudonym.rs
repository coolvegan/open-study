//! Zufällige, nicht ableitbare Identifikatoren.

use rand::RngCore;

pub fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 0x0f) as usize] as char);
    }
    s
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}

pub fn new_pseudonym() -> String {
    let mut b = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut b);
    format!("S-{}", hex(&b))
}

pub fn new_event_id() -> String {
    let mut b = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut b);
    format!("e-{}", hex(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pseudonyms_are_unique_and_prefixed() {
        let a = new_pseudonym();
        let b = new_pseudonym();
        assert!(a.starts_with("S-"));
        assert_ne!(a, b);
    }

    #[test]
    fn hex_roundtrip() {
        let data = [0u8, 1, 15, 16, 255];
        assert_eq!(unhex(&hex(&data)).unwrap(), data);
    }
}
