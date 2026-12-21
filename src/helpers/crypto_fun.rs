use actix_web::cookie::time::format_description::modifier::YearRange::Standard;
use aes_gcm::aead::AeadMut;
use aes_gcm::{Aes128Gcm, KeyInit, Nonce};
use anyhow::anyhow;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

const IV: &str = "012023102027";
const KEY: &str = "jkckgmsn24102025";

pub fn aes_gcm_encypt(plain_text: &str) -> Result<String, anyhow::Error> {
    if plain_text.is_empty() {
        return Ok(String::new());
    }
    let nonce = Nonce::from_slice(IV.as_bytes());
    let key_bytes = KEY.as_bytes();
    let mut cipher = Aes128Gcm::new_from_slice(key_bytes)?;
    let cipher_text = cipher
        .encrypt(nonce, plain_text.as_bytes())
        .map_err(|e| anyhow!("Encryption failed: {}", e))?;
    let result = STANDARD.encode(&cipher_text);
    Ok(result)
}

pub fn aes_gcm_decrypt(cipher_text: &str) -> anyhow::Result<String> {
    if cipher_text.is_empty() {
        return Ok(String::new());
    }
    let nonce = Nonce::from_slice(IV.as_bytes());
    let key_bytes = KEY.as_bytes();
    let mut cipher = Aes128Gcm::new_from_slice(key_bytes)?;
    let cipher_text_raw = STANDARD.decode(&cipher_text)?;
    let plain_text = cipher
        .decrypt(nonce, cipher_text_raw.as_ref())
        .map_err(|e| anyhow!("{}", e))?;
    Ok(String::from_utf8(plain_text)?)
}
