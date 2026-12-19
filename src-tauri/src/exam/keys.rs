//! The exam's key pair comes from a passphrase the teacher keeps: only its public half goes in
//! the .cbitexam, so anyone can encrypt the log but only the passphrase can read it.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use crypto_box::aead::OsRng;
use crypto_box::aead::rand_core::RngCore;
use crypto_box::{PublicKey, SecretKey};
use sha2::{Digest, Sha256};

const KEY_PREFIX: &str = "cbitkey-";
/// Crockford's base32: no I, L, O or U, so a passphrase or code read aloud can't be mistyped.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Fixed on purpose: the passphrase is random (80 bits), so a per-exam salt adds nothing.
const SALT: &[u8] = b"cbit exam key v1";

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// `bits` bits of `bytes` in base32, grouped by four: "K7QD-2MXF-9HRA".
fn base32_groups(bytes: &[u8], chars: usize) -> String {
    let mut out = String::new();
    let (mut buffer, mut bits) = (0u32, 0);
    let mut bytes = bytes.iter();
    while out.chars().filter(|c| *c != '-').count() < chars {
        if bits < 5 {
            buffer = (buffer << 8) | u32::from(*bytes.next().unwrap_or(&0));
            bits += 8;
        }
        bits -= 5;
        if !out.is_empty() && out.len() % 5 == 4 {
            out.push('-');
        }
        out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
    }
    out
}

/// 16 characters, 80 random bits: "7KQD-M2XF-9HRA-P4TW".
pub fn new_passphrase() -> String {
    let mut bytes = [0u8; 10];
    OsRng.fill_bytes(&mut bytes);
    base32_groups(&bytes, 16)
}

/// Case, dashes and spaces don't matter, and the letters base32 leaves out read as what they look like.
fn normalize(passphrase: &str) -> String {
    passphrase
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

pub fn secret_key(passphrase: &str) -> SecretKey {
    // Slow on purpose: trying passphrases against the public key costs a lot per guess.
    let params = argon2::Params::new(64 * 1024, 3, 1, Some(32)).expect("valid Argon2 parameters");
    let argon = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut bytes = [0u8; 32];
    argon
        .hash_password_into(normalize(passphrase).as_bytes(), SALT, &mut bytes)
        .expect("valid Argon2 output length");
    SecretKey::from_bytes(bytes)
}

pub fn public_key_text(key: &PublicKey) -> String {
    format!("{KEY_PREFIX}{}", URL_SAFE_NO_PAD.encode(key.as_bytes()))
}

pub fn parse_public_key(text: &str) -> Option<PublicKey> {
    let bytes = URL_SAFE_NO_PAD.decode(text.trim().strip_prefix(KEY_PREFIX)?).ok()?;
    Some(PublicKey::from_bytes(bytes.try_into().ok()?))
}

/// The delivery code: 12 characters (60 bits) of a hash.
pub fn delivery_code(hash_hex: &str) -> String {
    let bytes: Vec<u8> = (0..hash_hex.len().min(16))
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&hash_hex[i..i + 2], 16).ok())
        .collect();
    base32_groups(&bytes, 12)
}

pub fn seal(key: &PublicKey, plaintext: &[u8]) -> Vec<u8> {
    key.seal(&mut OsRng, plaintext).expect("sealing in memory doesn't fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passphrases_are_four_groups_of_four() {
        let passphrase = new_passphrase();
        assert_eq!(passphrase.len(), 19);
        assert_eq!(passphrase.split('-').count(), 4);
        assert_ne!(passphrase, new_passphrase());
    }

    #[test]
    fn the_same_passphrase_gives_the_same_key_however_it_is_typed() {
        let a = secret_key("7KQD-M2XF-9HRA-P4TW").public_key();
        let b = secret_key("7kqd m2xf 9hra p4tw").public_key();
        let c = secret_key("7KQD-M2XF-9HRA-P4TV").public_key();
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn public_keys_round_trip_through_text() {
        let key = secret_key("ABCD-EFGH-JKMN-PQRS").public_key();
        assert_eq!(parse_public_key(&public_key_text(&key)), Some(key));
        assert_eq!(parse_public_key("cbitkey-short"), None);
        assert_eq!(parse_public_key("something else"), None);
    }

    #[test]
    fn only_the_passphrase_opens_what_was_sealed() {
        let secret = secret_key("ABCD-EFGH-JKMN-PQRS");
        let sealed = seal(&secret.public_key(), b"chrome.exe");
        assert_eq!(secret.unseal(&sealed).unwrap(), b"chrome.exe");
        assert!(secret_key("ABCD-EFGH-JKMN-PQRT").unseal(&sealed).is_err());
    }

    #[test]
    fn delivery_codes_are_three_groups() {
        let code = delivery_code(&sha256_hex(b"x"));
        assert_eq!(code.len(), 14);
        assert_eq!(code, delivery_code(&sha256_hex(b"x")));
        assert_ne!(code, delivery_code(&sha256_hex(b"y")));
    }
}
