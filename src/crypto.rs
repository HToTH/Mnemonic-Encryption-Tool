use argon2::Argon2;
use chacha20::ChaCha20;
use chacha20::cipher::{KeyIvInit, StreamCipher};
use crate::i18n::Lang;

const KEY_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const KEY_MATERIAL_LEN: usize = KEY_LEN + NONCE_LEN; // 44 bytes

// Fixed domain-separation salt — not secret, just makes Argon2 input unique to this app.
const APP_SALT: &[u8] = b"mnemonic-tool-v1"; // 16 bytes

/// Encrypt entropy bytes with `password`. Returns encrypted entropy (same length as input).
pub fn encrypt_entropy(entropy: &[u8], password: &str, lang: &Lang) -> Result<Vec<u8>, String> {
    if password.is_empty() {
        return Err(lang.err_password_empty.to_string());
    }
    let key_material = derive_key(password, lang)?;
    apply_chacha20(entropy, &key_material, lang)
}

/// Decrypt encrypted entropy bytes with `password`. Returns original entropy (same length as input).
pub fn decrypt_entropy(encrypted: &[u8], password: &str, lang: &Lang) -> Result<Vec<u8>, String> {
    if password.is_empty() {
        return Err(lang.err_password_empty.to_string());
    }
    let key_material = derive_key(password, lang)?;
    apply_chacha20(encrypted, &key_material, lang)
}

/// Derive ChaCha20 key (32 bytes) + nonce (12 bytes) from password via Argon2id.
fn derive_key(password: &str, lang: &Lang) -> Result<[u8; KEY_MATERIAL_LEN], String> {
    let mut key_material = [0u8; KEY_MATERIAL_LEN];
    Argon2::default()
        .hash_password_into(password.as_bytes(), APP_SALT, &mut key_material)
        .map_err(|e| format!("{}: {e}", lang.err_key_derivation))?;
    Ok(key_material)
}

/// Apply ChaCha20 stream cipher (XOR) to `data`. Returns a new Vec with the result.
fn apply_chacha20(data: &[u8], key_material: &[u8; KEY_MATERIAL_LEN], lang: &Lang) -> Result<Vec<u8>, String> {
    let key: &[u8; KEY_LEN] = key_material[..KEY_LEN]
        .try_into()
        .map_err(|_| lang.err_key_len.to_string())?;
    let nonce: &[u8; NONCE_LEN] = key_material[KEY_LEN..]
        .try_into()
        .map_err(|_| lang.err_nonce_len.to_string())?;

    let mut output = data.to_vec();
    ChaCha20::new(key.into(), nonce.into()).apply_keystream(&mut output);
    Ok(output)
}
