use bip39::{Language, Mnemonic};
use crate::i18n::Lang;

/// Parse a BIP39 mnemonic phrase (English or Simplified Chinese) and return entropy bytes.
pub fn parse_mnemonic(phrase: &str, lang: &Lang) -> Result<Vec<u8>, String> {
    let phrase = phrase.trim();
    if phrase.is_empty() {
        return Err(lang.err_mnemonic_empty.to_string());
    }
    for bip39_lang in [Language::English, Language::SimplifiedChinese] {
        if let Ok(mnemonic) = Mnemonic::parse_in(bip39_lang, phrase) {
            return Ok(mnemonic.to_entropy().to_vec());
        }
    }
    Err(lang.err_mnemonic_invalid.to_string())
}

/// Convert raw entropy bytes to a BIP39 mnemonic phrase in the specified language.
pub fn entropy_to_mnemonic(entropy: &[u8], bip39_lang: Language, lang: &Lang) -> Result<String, String> {
    Mnemonic::from_entropy_in(bip39_lang, entropy)
        .map(|m| m.to_string())
        .map_err(|e| format!("{}: {e}", lang.err_mnemonic_gen))
}
