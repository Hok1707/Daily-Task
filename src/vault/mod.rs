mod screen;

pub use screen::VaultScreen;

use crate::storage::store::{Result, write_atomic};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};
use zeroize::{Zeroize, Zeroizing};

const MAGIC: &[u8; 8] = b"DWTvlt01";
const SALT_BYTES: usize = 16;
const NONCE_BYTES: usize = 24;
const HEADER_BYTES: usize = MAGIC.len() + SALT_BYTES + NONCE_BYTES;
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Default, Clone, Deserialize, Serialize)]
struct Credential {
    environment: String,
    username: String,
    password: String,
}

impl Drop for Credential {
    fn drop(&mut self) {
        self.environment.zeroize();
        self.username.zeroize();
        self.password.zeroize();
    }
}

struct Unlocked {
    salt: [u8; SALT_BYTES],
    key: Zeroizing<[u8; 32]>,
    credentials: Vec<Credential>,
}

impl Unlocked {
    fn key(password: &str, salt: &[u8; SALT_BYTES]) -> Result<Zeroizing<[u8; 32]>> {
        let mut key = Zeroizing::new([0; 32]);
        // These parameters are part of the v1 file format.
        let params = Params::new(65_536, 3, 1, Some(32)).map_err(|_| "Invalid vault settings.")?;
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(password.as_bytes(), salt, &mut *key)
            .map_err(|_| "Could not derive the vault key.")?;
        Ok(key)
    }

    fn create(path: &Path, password: &str) -> Result<Self> {
        if password.chars().count() < 15 || password.trim().is_empty() {
            return Err("Choose a master password with at least 15 characters.".into());
        }
        let salt = random()?;
        let vault = Self {
            salt,
            key: Self::key(password, &salt)?,
            credentials: Vec::new(),
        };
        let parent = path.parent().ok_or("The vault folder is unavailable.")?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        vault.write(&mut temp, &vault.credentials)?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path)?;
        Ok(vault)
    }

    fn open(path: &Path, password: &str) -> Result<Self> {
        let mut bytes = Vec::new();
        let file = File::open(path)?;
        if !file.metadata()?.is_file() {
            return Err("The vault must be a regular file.".into());
        }
        file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > MAX_BYTES || bytes.len() < HEADER_BYTES + 16 || !bytes.starts_with(MAGIC) {
            return Err("This vault file is damaged or uses an unsupported format.".into());
        }
        let salt = bytes[MAGIC.len()..MAGIC.len() + SALT_BYTES].try_into()?;
        let key = Self::key(password, &salt)?;
        let nonce = XNonce::from_slice(&bytes[MAGIC.len() + SALT_BYTES..HEADER_BYTES]);
        let decrypted = XChaCha20Poly1305::new((&*key).into())
            .decrypt(
                nonce,
                Payload {
                    msg: &bytes[HEADER_BYTES..],
                    aad: MAGIC,
                },
            )
            .map_err(|_| "Wrong master password or damaged vault file.")?;
        let plaintext = Zeroizing::new(decrypted);
        let credentials = serde_json::from_slice(&plaintext)
            .map_err(|_| "The decrypted vault data is invalid.")?;
        Ok(Self {
            salt,
            key,
            credentials,
        })
    }

    fn write(&self, mut file: impl Write, credentials: &[Credential]) -> Result<()> {
        let mut plaintext = Zeroizing::new(Vec::new());
        serde_json::to_writer(&mut *plaintext, credentials)
            .map_err(|_| "Could not encode vault data.")?;
        if plaintext.len() > MAX_BYTES - HEADER_BYTES - 16 {
            return Err("The credential vault has reached its 1 MiB limit.".into());
        }
        let nonce = random::<NONCE_BYTES>()?;
        let ciphertext = XChaCha20Poly1305::new((&*self.key).into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: plaintext.as_slice(),
                    aad: MAGIC,
                },
            )
            .map_err(|_| "Could not encrypt vault data.")?;
        file.write_all(MAGIC)?;
        file.write_all(&self.salt)?;
        file.write_all(&nonce)?;
        file.write_all(&ciphertext)?;
        Ok(())
    }

    fn save(&mut self, path: &Path, credentials: Vec<Credential>) -> Result<()> {
        write_atomic(path, |file| self.write(file, &credentials))?;
        self.credentials = credentials;
        Ok(())
    }
}

#[cfg(any(windows, test))]
fn generated_password() -> Result<String> {
    const SYMBOLS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = Zeroizing::new(random::<24>()?);
    Ok(bytes
        .iter()
        .map(|byte| SYMBOLS[usize::from(byte & 63)] as char)
        .collect())
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| "Secure random generation is unavailable.")?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn generated_password_uses_requested_entropy() {
        let value = generated_password().unwrap();
        assert_eq!(value.len(), 24);
        assert!(
            value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        );
    }

    #[test]
    fn vault_round_trip_wrong_password_and_tampering() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("credentials.vault");
        let master = "synthetic master phrase for testing";
        let mut vault = Unlocked::create(&path, master).unwrap();
        let entry = Credential {
            environment: "synthetic env".into(),
            username: "synthetic user".into(),
            password: " synthetic password ".into(),
        };
        vault.save(&path, vec![entry]).unwrap();
        let first = fs::read(&path).unwrap();
        for value in [
            "synthetic env",
            "synthetic user",
            "synthetic password",
            master,
        ] {
            assert!(
                !first
                    .windows(value.len())
                    .any(|bytes| bytes == value.as_bytes())
            );
        }
        assert!(Unlocked::create(&path, master).is_err());
        assert_eq!(fs::read(&path).unwrap(), first);
        assert!(Unlocked::open(&path, "wrong password").is_err());
        let mut reopened = Unlocked::open(&path, master).unwrap();
        assert_eq!(reopened.credentials[0].password, " synthetic password ");
        reopened.save(&path, reopened.credentials.clone()).unwrap();
        let mut next = fs::read(&path).unwrap();
        assert_ne!(
            &first[MAGIC.len() + SALT_BYTES..HEADER_BYTES],
            &next[MAGIC.len() + SALT_BYTES..HEADER_BYTES]
        );
        *next.last_mut().unwrap() ^= 1;
        fs::write(&path, next).unwrap();
        assert!(Unlocked::open(&path, master).is_err());
    }
}
