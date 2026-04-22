// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Persistence layer for the mobile example wallet.
//!
//! Two artifacts live side by side in the app's local data directory:
//!
//! 1. `keys.dat` — an XChaCha20-Poly1305 AEAD blob holding the view/spend
//!    secrets, hybrid KEM keypair, and PQC (ML-DSA-65) secret key.  Secrets
//!    are zeroized on drop.  The AEAD key (KEK) is derived from the user's
//!    PIN in this reference implementation.
//!
//!    FOLLOWUP: on Android, unwrap the KEK through `tauri-plugin-biometric`
//!    (Android Keystore) instead of deriving it from the PIN.  The
//!    [`derive_kek`] function is the single swap-in point.
//!
//! 2. `cache.sqlite` — output/transfer cache so sync can resume across app
//!    restarts without re-scanning from genesis.  Built on `rusqlite`
//!    (`bundled` feature, which builds fine for Android NDK targets).

use std::path::{Path, PathBuf};

use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    XChaCha20Poly1305, XNonce,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const MAGIC: &[u8; 8] = b"SHEKWAL1";
const VERSION: u8 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("aead error: {0}")]
    Aead(String),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("corrupt keyfile: {0}")]
    Corrupt(&'static str),
}

/// The plaintext secret bundle persisted by the wallet.
///
/// All `Vec<u8>` fields here are secret key material and must be kept in
/// memory only when the wallet is unlocked.  The struct derives
/// [`ZeroizeOnDrop`] so secrets are wiped whenever a loaded bundle is
/// dropped.
#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct SecretBundle {
    /// Private view key (32 bytes, canonical little-endian scalar).
    pub view_sec: [u8; 32],
    /// Private spend key (32 bytes).
    pub spend_sec: [u8; 32],
    /// X25519 secret key (32 bytes).
    pub x25519_sk: [u8; 32],
    /// ML-KEM-768 decapsulation key (2400 bytes).
    pub ml_kem_dk: Vec<u8>,
    /// ML-KEM-768 encapsulation key (1184 bytes).  Kept alongside the dk so
    /// the wallet can render its full address without re-deriving.
    pub ml_kem_ek: Vec<u8>,
    /// Hybrid Ed25519+ML-DSA-65 secret key (canonical bytes from
    /// `HybridSecretKey::to_canonical_bytes` or an equivalent serialization).
    pub pqc_sk: Vec<u8>,
    /// Network this wallet belongs to (mainnet/testnet/stagenet).
    pub network: u8,
    /// Height up to which the cache is known to be consistent.  `0` means
    /// "scan from genesis".
    pub primary_height: u64,
}

/// Derive a 32-byte AEAD key from a PIN.
///
/// SECURITY NOTE: this reference implementation uses SHA-256(pin) as a
/// placeholder KDF.  It is NOT suitable for production — a brute-force of a
/// short PIN against the keyfile is trivial.  Two upgrade paths, in
/// increasing order of security:
///
/// - Desktop / dev builds: replace with `argon2::Argon2` using a
///   per-wallet random salt stored next to the keyfile.
/// - Mobile builds: derive the KEK randomly, wrap it with a key held in
///   Android Keystore (released only after a biometric prompt via
///   `tauri-plugin-biometric`), and discard the in-memory copy on lock.
///
/// FOLLOWUP: track this in `docs/ARCHITECTURE.md` §Non-goals.
pub fn derive_kek(pin: &str) -> Zeroizing<[u8; 32]> {
    let mut h = Sha256::new();
    h.update(b"shekyl-mobile-kek-v1\0");
    h.update(pin.as_bytes());
    let out = h.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&out);
    Zeroizing::new(key)
}

fn keyfile_path(dir: &Path) -> PathBuf {
    dir.join("keys.dat")
}

pub fn keyfile_exists(dir: &Path) -> bool {
    keyfile_path(dir).is_file()
}

/// Encrypt and write the secret bundle to `dir/keys.dat`.
pub fn save_secrets(
    dir: &Path,
    kek: &[u8; 32],
    bundle: &SecretBundle,
) -> Result<(), StorageError> {
    std::fs::create_dir_all(dir)?;
    let cipher = XChaCha20Poly1305::new(kek.into());
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);

    let plaintext = serde_json::to_vec(bundle)?;
    let ct = cipher
        .encrypt(&nonce, plaintext.as_ref())
        .map_err(|e| StorageError::Aead(e.to_string()))?;

    let mut out = Vec::with_capacity(8 + 1 + nonce.len() + ct.len());
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(nonce.as_slice());
    out.extend_from_slice(&ct);

    let tmp = keyfile_path(dir).with_extension("dat.tmp");
    std::fs::write(&tmp, &out)?;
    std::fs::rename(&tmp, keyfile_path(dir))?;

    // Zeroize the serialized plaintext buffer that sat in RAM briefly.
    let mut plaintext = plaintext;
    plaintext.zeroize();
    Ok(())
}

/// Read and decrypt the secret bundle from `dir/keys.dat`.
pub fn load_secrets(dir: &Path, kek: &[u8; 32]) -> Result<SecretBundle, StorageError> {
    let bytes = std::fs::read(keyfile_path(dir))?;
    if bytes.len() < 8 + 1 + 24 + 16 {
        return Err(StorageError::Corrupt("truncated keyfile"));
    }
    if &bytes[..8] != MAGIC {
        return Err(StorageError::Corrupt("bad magic"));
    }
    if bytes[8] != VERSION {
        return Err(StorageError::Corrupt("unsupported keyfile version"));
    }
    let nonce = XNonce::from_slice(&bytes[9..9 + 24]);
    let ct = &bytes[9 + 24..];

    let cipher = XChaCha20Poly1305::new(kek.into());
    let pt = cipher
        .decrypt(nonce, ct)
        .map_err(|e| StorageError::Aead(e.to_string()))?;
    let bundle: SecretBundle = serde_json::from_slice(&pt)?;
    let mut pt = pt;
    pt.zeroize();
    Ok(bundle)
}

/// Open (or create) the SQLite wallet cache and apply the minimal schema
/// the mobile example needs.
pub fn open_cache(dir: &Path) -> Result<Connection, StorageError> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join("cache.sqlite");
    let conn = Connection::open(path)?;
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS kv (
            k TEXT PRIMARY KEY,
            v BLOB NOT NULL
        );
        CREATE TABLE IF NOT EXISTS transfers (
            tx_hash    BLOB NOT NULL,
            out_index  INTEGER NOT NULL,
            height     INTEGER NOT NULL,
            amount     INTEGER NOT NULL,
            spent      INTEGER NOT NULL DEFAULT 0,
            spent_at   INTEGER,
            PRIMARY KEY (tx_hash, out_index)
        );
        CREATE INDEX IF NOT EXISTS ix_transfers_height ON transfers (height);
        "#,
    )?;
    Ok(conn)
}

pub fn cache_height(conn: &Connection) -> Result<u64, StorageError> {
    let h: Option<i64> = conn
        .query_row(
            "SELECT CAST(v AS INTEGER) FROM kv WHERE k = 'height'",
            params![],
            |r| r.get(0),
        )
        .ok();
    Ok(h.unwrap_or(0).max(0) as u64)
}

pub fn set_cache_height(conn: &Connection, h: u64) -> Result<(), StorageError> {
    conn.execute(
        "INSERT INTO kv (k, v) VALUES ('height', ?1)
         ON CONFLICT (k) DO UPDATE SET v = excluded.v",
        params![h as i64],
    )?;
    Ok(())
}
