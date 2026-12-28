//! Authenticated stream encryption for ephemeral LAN `DeviceSyncSession` frames
//! using SHA-256 CTR keystream + HMAC-SHA256 tag (zero extra crypto crate bloat).

use std::io::{Read, Write};

use mise_core::MiseError;
use sha2::{Digest, Sha256};

const MAX_FRAME_BYTES: usize = 32 * 1024 * 1024;
const TAG_LEN: usize = 32;

pub(crate) fn seal_frame(key: &[u8; 32], nonce: u64, plaintext: &[u8]) -> Vec<u8> {
    let mut ciphertext = xor_keystream(key, nonce, plaintext);
    let tag = hmac_sha256(key, nonce, &ciphertext);
    let mut out = Vec::with_capacity(TAG_LEN + ciphertext.len());
    out.extend_from_slice(&tag);
    out.append(&mut ciphertext);
    out
}

pub(crate) fn open_frame(key: &[u8; 32], nonce: u64, sealed: &[u8]) -> Result<Vec<u8>, MiseError> {
    if sealed.len() < TAG_LEN {
        return Err(MiseError::PermissionDenied(
            "encrypted sync frame truncated".into(),
        ));
    }
    let (tag, ciphertext) = sealed.split_at(TAG_LEN);
    let expected = hmac_sha256(key, nonce, ciphertext);
    let mut diff = 0u8;
    for (&a, &b) in tag.iter().zip(expected.iter()) {
        diff |= a ^ b;
    }
    if diff != 0 {
        return Err(MiseError::PermissionDenied(
            "encrypted sync frame authentication failed".into(),
        ));
    }
    Ok(xor_keystream(key, nonce, ciphertext))
}

pub(crate) fn write_sealed_frame<W: Write>(
    writer: &mut W,
    key: &[u8; 32],
    nonce: u64,
    plaintext: &[u8],
) -> Result<(), MiseError> {
    let sealed = seal_frame(key, nonce, plaintext);
    let len = u32::try_from(sealed.len())
        .map_err(|_| MiseError::InvalidInput("sync frame exceeds 4 GiB".into()))?;
    writer
        .write_all(&len.to_be_bytes())
        .and_then(|()| writer.write_all(&sealed))
        .and_then(|()| writer.flush())
        .map_err(|e| MiseError::Storage(format!("LAN sync write failed: {e}")))
}

pub(crate) fn read_sealed_frame<R: Read>(
    reader: &mut R,
    key: &[u8; 32],
    nonce: u64,
) -> Result<Vec<u8>, MiseError> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .map_err(|e| MiseError::Storage(format!("LAN sync read length failed: {e}")))?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(MiseError::InvalidInput(
            "LAN sync frame exceeds safety limit".into(),
        ));
    }
    let mut sealed = vec![0u8; len];
    reader
        .read_exact(&mut sealed)
        .map_err(|e| MiseError::Storage(format!("LAN sync read payload failed: {e}")))?;
    open_frame(key, nonce, &sealed)
}

fn xor_keystream(key: &[u8; 32], nonce: u64, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (block_idx, chunk) in data.chunks(32).enumerate() {
        let mut h = Sha256::new();
        h.update(b"mise-lan-qr-ctr-v1");
        h.update(key);
        h.update(nonce.to_be_bytes());
        h.update((block_idx as u64).to_be_bytes());
        let mask = h.finalize();
        for (b, m) in chunk.iter().zip(mask.iter()) {
            out.push(b ^ m);
        }
    }
    out
}

fn hmac_sha256(key: &[u8; 32], nonce: u64, data: &[u8]) -> [u8; 32] {
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for (i, &k) in key.iter().enumerate() {
        ipad[i] ^= k;
        opad[i] ^= k;
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(b"mise-lan-qr-mac-v1");
    inner.update(nonce.to_be_bytes());
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let digest = outer.finalize();
    let mut tag = [0u8; 32];
    tag.copy_from_slice(&digest);
    tag
}
