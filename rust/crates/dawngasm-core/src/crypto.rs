use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::{Read, Write};
use thiserror::Error;
use zeroize::Zeroize;

#[derive(Debug, Error)]
pub enum BackupCryptoError {
    #[error("Password cannot be empty")]
    EmptyPassword,
    #[error("{0}")]
    InvalidFormat(String),
    #[error("Incorrect password or corrupted encrypted backup")]
    DecryptionFailed,
    #[error("Compression error: {0}")]
    Compression(String),
    #[error("Key derivation failed: {0}")]
    Kdf(String),
    #[error("Random number generation failed")]
    Rng,
}

/// Argon2id parameters matching the Kotlin `BackupKdfParams` defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupKdfParams {
    pub memory_kib: u32,
    pub iterations: u16,
    pub parallelism: u8,
}

impl Default for BackupKdfParams {
    fn default() -> Self {
        Self {
            memory_kib: 19_456, // 19 MiB OWASP recommendation
            iterations: 2,
            parallelism: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEnvelopeHeader {
    pub flags: u8,
    pub kdf_params: BackupKdfParams,
    pub salt: [u8; BackupCrypto::SALT_SIZE],
    pub nonce: [u8; BackupCrypto::NONCE_SIZE],
    pub header_bytes: [u8; BackupCrypto::HEADER_SIZE],
}

pub struct DecryptedBackupPayload {
    pub plaintext_json: String,
    pub header: BackupEnvelopeHeader,
    pub derived_key: [u8; BackupCrypto::KEY_SIZE],
}

impl Drop for DecryptedBackupPayload {
    fn drop(&mut self) {
        self.derived_key.zeroize();
    }
}

/// End-to-end backup encryption pipeline, byte-compatible with the Kotlin
/// `BackupCrypto.kt` implementation (`DAWNGASM-ENC-V1:` + 52-byte `DGE1` header
/// + XChaCha20-Poly1305 AEAD over DEFLATE-compressed JSON).
pub struct BackupCrypto;

impl BackupCrypto {
    pub const PREFIX: &'static str = "DAWNGASM-ENC-V1:";
    pub const SALT_SIZE: usize = 16;
    pub const NONCE_SIZE: usize = 24;
    pub const KEY_SIZE: usize = 32;
    pub const TAG_SIZE: usize = 16;
    pub const HEADER_SIZE: usize = 52;
    const MAGIC: [u8; 4] = [0x44, 0x47, 0x45, 0x31]; // "DGE1"
    const FLAG_RAW: u8 = 0x00;
    const FLAG_DEFLATE: u8 = 0x01;

    pub fn is_encrypted_backup(text: &str) -> bool {
        text.trim().starts_with(Self::PREFIX)
    }

    pub fn derive_key(
        password: &str,
        salt: &[u8; Self::SALT_SIZE],
        params: BackupKdfParams,
    ) -> Result<[u8; Self::KEY_SIZE], BackupCryptoError> {
        if password.is_empty() {
            return Err(BackupCryptoError::EmptyPassword);
        }
        let argon_params = Params::new(
            params.memory_kib,
            params.iterations as u32,
            params.parallelism as u32,
            Some(Self::KEY_SIZE),
        )
        .map_err(|e| BackupCryptoError::Kdf(e.to_string()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);
        let mut key = [0u8; Self::KEY_SIZE];
        argon2
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .map_err(|e| BackupCryptoError::Kdf(e.to_string()))?;
        Ok(key)
    }

    pub fn encrypt(
        json_text: &str,
        password: &str,
        params: BackupKdfParams,
    ) -> Result<String, BackupCryptoError> {
        let mut salt = [0u8; Self::SALT_SIZE];
        getrandom::getrandom(&mut salt).map_err(|_| BackupCryptoError::Rng)?;
        let mut key = Self::derive_key(password, &salt, params)?;
        let result = Self::encrypt_with_key(json_text, &key, &salt, params);
        key.zeroize();
        result
    }

    pub fn encrypt_with_key(
        json_text: &str,
        derived_key: &[u8; Self::KEY_SIZE],
        salt: &[u8; Self::SALT_SIZE],
        params: BackupKdfParams,
    ) -> Result<String, BackupCryptoError> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(json_text.as_bytes())
            .map_err(|e| BackupCryptoError::Compression(e.to_string()))?;
        let compressed = encoder
            .finish()
            .map_err(|e| BackupCryptoError::Compression(e.to_string()))?;

        let mut nonce = [0u8; Self::NONCE_SIZE];
        getrandom::getrandom(&mut nonce).map_err(|_| BackupCryptoError::Rng)?;

        let header = Self::build_header(Self::FLAG_DEFLATE, params, salt, &nonce);
        let cipher = XChaCha20Poly1305::new(derived_key.into());
        let ciphertext = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: &compressed,
                    aad: &header,
                },
            )
            .map_err(|_| BackupCryptoError::DecryptionFailed)?;

        let mut envelope = Vec::with_capacity(Self::HEADER_SIZE + ciphertext.len());
        envelope.extend_from_slice(&header);
        envelope.extend_from_slice(&ciphertext);
        Ok(format!("{}{}", Self::PREFIX, URL_SAFE_NO_PAD.encode(envelope)))
    }

    pub fn decrypt(
        encrypted_text: &str,
        password: &str,
    ) -> Result<DecryptedBackupPayload, BackupCryptoError> {
        if password.is_empty() {
            return Err(BackupCryptoError::EmptyPassword);
        }
        let (header, ciphertext) = Self::decode_envelope(encrypted_text)?;
        let key = Self::derive_key(password, &header.salt, header.kdf_params)?;
        let plaintext_json = Self::decrypt_with_key_inner(&header, &ciphertext, &key)?;
        Ok(DecryptedBackupPayload {
            plaintext_json,
            header,
            derived_key: key,
        })
    }

    fn decrypt_with_key_inner(
        header: &BackupEnvelopeHeader,
        ciphertext: &[u8],
        key: &[u8; Self::KEY_SIZE],
    ) -> Result<String, BackupCryptoError> {
        let cipher = XChaCha20Poly1305::new(key.into());
        let compressed = cipher
            .decrypt(
                XNonce::from_slice(&header.nonce),
                Payload {
                    msg: ciphertext,
                    aad: &header.header_bytes,
                },
            )
            .map_err(|_| BackupCryptoError::DecryptionFailed)?;

        let raw_bytes = match header.flags {
            Self::FLAG_DEFLATE => {
                let mut decoder = DeflateDecoder::new(compressed.as_slice());
                let mut out = Vec::new();
                decoder
                    .read_to_end(&mut out)
                    .map_err(|e| BackupCryptoError::Compression(e.to_string()))?;
                out
            }
            Self::FLAG_RAW => compressed,
            other => {
                return Err(BackupCryptoError::InvalidFormat(format!(
                    "Unsupported compression flag: {other}"
                )))
            }
        };

        String::from_utf8(raw_bytes)
            .map_err(|e| BackupCryptoError::InvalidFormat(format!("Invalid UTF-8 payload: {e}")))
    }

    fn build_header(
        flags: u8,
        params: BackupKdfParams,
        salt: &[u8; Self::SALT_SIZE],
        nonce: &[u8; Self::NONCE_SIZE],
    ) -> [u8; Self::HEADER_SIZE] {
        let mut h = [0u8; Self::HEADER_SIZE];
        h[0..4].copy_from_slice(&Self::MAGIC);
        h[4] = flags;
        h[5..9].copy_from_slice(&params.memory_kib.to_be_bytes());
        h[9..11].copy_from_slice(&params.iterations.to_be_bytes());
        h[11] = params.parallelism;
        h[12..28].copy_from_slice(salt);
        h[28..52].copy_from_slice(nonce);
        h
    }

    fn decode_envelope(
        encrypted_text: &str,
    ) -> Result<(BackupEnvelopeHeader, Vec<u8>), BackupCryptoError> {
        let trimmed = encrypted_text.trim();
        let body: String = trimmed
            .strip_prefix(Self::PREFIX)
            .ok_or_else(|| {
                BackupCryptoError::InvalidFormat(format!(
                    "Invalid backup format: missing {} prefix",
                    Self::PREFIX
                ))
            })?
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        if body.is_empty() {
            return Err(BackupCryptoError::InvalidFormat(
                "Empty encrypted backup payload".to_string(),
            ));
        }
        let body_no_pad = body.trim_end_matches('=');
        let raw = URL_SAFE_NO_PAD
            .decode(body_no_pad)
            .map_err(|e| BackupCryptoError::InvalidFormat(format!("Invalid Base64: {e}")))?;
        if raw.len() < Self::HEADER_SIZE + Self::TAG_SIZE {
            return Err(BackupCryptoError::InvalidFormat(
                "Encrypted backup is truncated".to_string(),
            ));
        }
        if raw[0..4] != Self::MAGIC {
            return Err(BackupCryptoError::InvalidFormat(
                "Unrecognized encrypted backup header".to_string(),
            ));
        }
        let flags = raw[4];
        if flags != Self::FLAG_DEFLATE && flags != Self::FLAG_RAW {
            return Err(BackupCryptoError::InvalidFormat(format!(
                "Unsupported backup flags: {flags}"
            )));
        }
        let memory_kib = u32::from_be_bytes([raw[5], raw[6], raw[7], raw[8]]);
        let iterations = u16::from_be_bytes([raw[9], raw[10]]);
        let parallelism = raw[11];
        let mut salt = [0u8; Self::SALT_SIZE];
        salt.copy_from_slice(&raw[12..28]);
        let mut nonce = [0u8; Self::NONCE_SIZE];
        nonce.copy_from_slice(&raw[28..52]);
        let mut header_bytes = [0u8; Self::HEADER_SIZE];
        header_bytes.copy_from_slice(&raw[0..52]);

        let header = BackupEnvelopeHeader {
            flags,
            kdf_params: BackupKdfParams {
                memory_kib,
                iterations,
                parallelism,
            },
            salt,
            nonce,
            header_bytes,
        };
        Ok((header, raw[52..].to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_encrypted_backup_dge1() {
        let json = r#"{"saved":[{"id":"1","title":"[F4M] Test"}],"history":[]}"#;
        let params = BackupKdfParams {
            memory_kib: 64,
            iterations: 1,
            parallelism: 1,
        };
        let encrypted = BackupCrypto::encrypt(json, "hunter2", params).unwrap();
        assert!(BackupCrypto::is_encrypted_backup(&encrypted));

        let decrypted = BackupCrypto::decrypt(&encrypted, "hunter2").unwrap();
        assert_eq!(decrypted.plaintext_json, json);
        assert_eq!(decrypted.header.kdf_params, params);

        assert!(BackupCrypto::decrypt(&encrypted, "wrong").is_err());
    }
}
