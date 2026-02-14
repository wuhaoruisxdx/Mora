use crate::errors::MoraError;
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use ring::pbkdf2;
use std::num::NonZeroU32;

const PBKDF2_ITERATIONS: u32 = 100_000;
const NONCE_SIZE: usize = 12; // 96-bit
const KEY_SIZE: usize = 32; // 256-bit
const APP_SALT: &[u8] = b"mora-app-v1-credential-salt";

pub struct CryptoService {
    key: [u8; KEY_SIZE],
}

impl CryptoService {
    /// Initialize crypto service by deriving key from machine ID
    pub fn init() -> Result<Self, MoraError> {
        let machine_id = get_machine_id()?;
        let mut salt = Vec::with_capacity(machine_id.len() + APP_SALT.len());
        salt.extend_from_slice(machine_id.as_bytes());
        salt.extend_from_slice(APP_SALT);

        let mut key = [0u8; KEY_SIZE];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            NonZeroU32::new(PBKDF2_ITERATIONS).unwrap(),
            &salt,
            machine_id.as_bytes(),
            &mut key,
        );

        Ok(CryptoService { key })
    }

    /// Encrypt plaintext -> Base64(nonce + ciphertext)
    pub fn encrypt(&self, plaintext: &str) -> Result<String, MoraError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| MoraError::Crypto(format!("Failed to create cipher: {}", e)))?;

        // Generate random nonce
        let nonce_bytes: [u8; NONCE_SIZE] = {
            use aes_gcm::aead::rand_core::RngCore;
            let mut buf = [0u8; NONCE_SIZE];
            OsRng.fill_bytes(&mut buf);
            buf
        };
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| MoraError::Crypto(format!("Encryption failed: {}", e)))?;

        // Prepend nonce to ciphertext
        let mut combined = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ciphertext);

        Ok(BASE64.encode(&combined))
    }

    /// Decrypt Base64(nonce + ciphertext) -> plaintext
    pub fn decrypt(&self, ciphertext_b64: &str) -> Result<String, MoraError> {
        let combined = BASE64
            .decode(ciphertext_b64)
            .map_err(|e| MoraError::Crypto(format!("Base64 decode failed: {}", e)))?;

        if combined.len() < NONCE_SIZE {
            return Err(MoraError::Crypto("Ciphertext too short".into()));
        }

        let (nonce_bytes, ciphertext) = combined.split_at(NONCE_SIZE);
        let nonce = Nonce::from_slice(nonce_bytes);

        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| MoraError::Crypto(format!("Failed to create cipher: {}", e)))?;

        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| MoraError::Crypto(format!("Decryption failed: {}", e)))?;

        String::from_utf8(plaintext)
            .map_err(|e| MoraError::Crypto(format!("UTF-8 decode failed: {}", e)))
    }
}

/// Get a machine-specific unique identifier
fn get_machine_id() -> Result<String, MoraError> {
    #[cfg(target_os = "windows")]
    {
        // Read MachineGuid from Windows registry
        use std::process::Command;
        let output = Command::new("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Cryptography",
                "/v",
                "MachineGuid",
            ])
            .output()
            .map_err(|e| MoraError::Crypto(format!("Failed to read MachineGuid: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        // Parse the REG_SZ value from reg query output
        for line in stdout.lines() {
            if line.contains("MachineGuid") {
                if let Some(guid) = line.split_whitespace().last() {
                    return Ok(guid.to_string());
                }
            }
        }
        // Fallback
        Ok("mora-default-machine-id".to_string())
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .map_err(|e| {
                MoraError::Crypto(format!(
                    "Failed to read IOPlatformSerialNumber: {}",
                    e
                ))
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("IOPlatformSerialNumber") {
                if let Some(serial) = line.split('"').nth(3) {
                    return Ok(serial.to_string());
                }
            }
        }
        Ok("mora-default-machine-id".to_string())
    }

    #[cfg(target_os = "linux")]
    {
        // Try /etc/machine-id first, then /var/lib/dbus/machine-id
        if let Ok(id) = std::fs::read_to_string("/etc/machine-id") {
            let id = id.trim().to_string();
            if !id.is_empty() {
                return Ok(id);
            }
        }
        if let Ok(id) = std::fs::read_to_string("/var/lib/dbus/machine-id") {
            let id = id.trim().to_string();
            if !id.is_empty() {
                return Ok(id);
            }
        }
        Ok("mora-default-machine-id".to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Ok("mora-default-machine-id".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_roundtrip() {
        let crypto = CryptoService::init().unwrap();
        let plaintext = "my-secret-access-key-12345";
        let encrypted = crypto.encrypt(plaintext).unwrap();
        assert_ne!(encrypted, plaintext);
        let decrypted = crypto.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_different_plaintext_different_ciphertext() {
        let crypto = CryptoService::init().unwrap();
        let enc1 = crypto.encrypt("text-a").unwrap();
        let enc2 = crypto.encrypt("text-b").unwrap();
        assert_ne!(enc1, enc2);
    }

    #[test]
    fn test_same_plaintext_different_nonce() {
        let crypto = CryptoService::init().unwrap();
        let enc1 = crypto.encrypt("same-text").unwrap();
        let enc2 = crypto.encrypt("same-text").unwrap();
        // Different nonces mean different ciphertexts
        assert_ne!(enc1, enc2);
        // But both decrypt to the same plaintext
        assert_eq!(
            crypto.decrypt(&enc1).unwrap(),
            crypto.decrypt(&enc2).unwrap()
        );
    }

    #[test]
    fn test_decrypt_invalid_base64() {
        let crypto = CryptoService::init().unwrap();
        let result = crypto.decrypt("not-valid-base64!!!");
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_too_short() {
        let crypto = CryptoService::init().unwrap();
        // Encode less than NONCE_SIZE bytes
        let short = BASE64.encode(&[0u8; 5]);
        let result = crypto.decrypt(&short);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_tampered_ciphertext() {
        let crypto = CryptoService::init().unwrap();
        let encrypted = crypto.encrypt("secret-data").unwrap();
        let mut combined = BASE64.decode(&encrypted).unwrap();
        // Tamper with the ciphertext (after the nonce)
        if let Some(byte) = combined.get_mut(NONCE_SIZE + 1) {
            *byte ^= 0xFF;
        }
        let tampered = BASE64.encode(&combined);
        let result = crypto.decrypt(&tampered);
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_plaintext() {
        let crypto = CryptoService::init().unwrap();
        let encrypted = crypto.encrypt("").unwrap();
        let decrypted = crypto.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, "");
    }

    #[test]
    fn test_long_plaintext() {
        let crypto = CryptoService::init().unwrap();
        let long_text = "a]".repeat(10_000);
        let encrypted = crypto.encrypt(&long_text).unwrap();
        let decrypted = crypto.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, long_text);
    }
}
