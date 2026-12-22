//! The exam's key pair comes from a passphrase the teacher keeps: only its public half goes in
//! the .cbitexam, so anyone can encrypt the log but only the passphrase can read it.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use crypto_box::aead::OsRng;
use crypto_box::aead::rand_core::RngCore;
use crypto_box::{PublicKey, SecretKey};
use sha2::{Digest, Sha256};

const KEY_PREFIX: &str = "cbitkey-";
/// Crockford's base32: no I, L, O or U, so a code read aloud can't be mistyped.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Fixed on purpose: the passphrase is random (55 bits, slowed down by Argon2), so a per-exam
/// salt adds nothing.
const SALT: &[u8] = b"cbit exam key v1";
const PASSPHRASE_WORDS: usize = 5;
/// The BIP-39 lists (MIT): 2048 common words each, easy to dictate, and no two share their
/// first four letters.
const ENGLISH: &str = include_str!("words/english.txt");
const SPANISH: &str = include_str!("words/spanish.txt");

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

/// Five words in the interface language: "abeja grano techo vuelo ancla".
pub fn new_passphrase(language: &str) -> String {
    let list = if language.starts_with("es") { SPANISH } else { ENGLISH };
    let words: Vec<&str> = list.lines().map(str::trim).filter(|w| !w.is_empty()).collect();
    (0..PASSPHRASE_WORDS)
        // 2048 divides 2^32, so the remainder picks every word equally.
        .map(|_| words[OsRng.next_u32() as usize % words.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

/// Accents and "ñ" as plain letters, so a passphrase typed without them still works.
pub fn fold_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'A',
        'É' | 'È' | 'Ë' | 'Ê' => 'E',
        'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
        'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
        'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ç' => 'c',
        'Ç' => 'C',
        c => c,
    }
}

/// Case, accents and what separates the words don't matter.
fn normalize(passphrase: &str) -> String {
    let folded: String = passphrase
        .chars()
        // An accent typed or pasted as a separate mark (é as e + ´) is dropped, not a separator.
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| fold_accent(c).to_ascii_lowercase())
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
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

    /// Every listed word, typed without accents or with them as separate marks, gives the same key.
    #[test]
    fn every_listed_word_can_be_typed_without_accents() {
        let marks = |c: char| match c {
            'á' | 'é' | 'í' | 'ó' | 'ú' => vec![fold_accent(c), '\u{301}'],
            'ñ' => vec!['n', '\u{303}'],
            c => vec![c],
        };
        for word in SPANISH.lines().chain(ENGLISH.lines()) {
            let plain: String = word.chars().map(fold_accent).collect();
            let separate: String = word.chars().flat_map(marks).collect();
            assert_eq!(normalize(word), normalize(&plain), "{word}");
            assert_eq!(normalize(word), normalize(&separate), "{word}");
            assert!(!normalize(word).contains(' '), "{word}");
        }
    }

    #[test]
    fn passphrases_are_five_words_from_the_list() {
        let passphrase = new_passphrase("es");
        let words: Vec<&str> = passphrase.split(' ').collect();
        assert_eq!(words.len(), 5);
        assert!(words.iter().all(|w| SPANISH.lines().any(|line| line == *w)));
        assert!(new_passphrase("en").split(' ').all(|w| ENGLISH.lines().any(|line| line == w)));
        assert_ne!(passphrase, new_passphrase("es"));
    }

    #[test]
    fn the_same_passphrase_gives_the_same_key_however_it_is_typed() {
        let a = secret_key("ábaco grúa niño techo vuelo").public_key();
        let b = secret_key("  Abaco-GRUA nino,techo   vuelo ").public_key();
        let c = secret_key("ábaco grúa niño techo vuela").public_key();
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
