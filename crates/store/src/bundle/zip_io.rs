//! Minimal, safe PKZIP writer and reader with path-traversal and CRC-32 validation.

use std::collections::BTreeMap;
use std::io::{Read, Write};

use crc32fast::Hasher;
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use mise_core::MiseError;

const LFH_SIG: u32 = 0x0403_4b50;
const CDH_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;
const METHOD_STORE: u16 = 0;
const METHOD_DEFLATE: u16 = 8;
const MAX_ZIP_ENTRY_BYTES: u64 = 32 * 1024 * 1024;

/// Validates an archive entry path, rejecting absolute paths, backslashes, and `..` traversal.
pub(crate) fn validate_entry_path(name: &str) -> Result<(), MiseError> {
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(MiseError::InvalidInput(format!(
            "unsafe archive entry path: `{name}`"
        )));
    }
    Ok(())
}

/// Writes deterministic ZIP bytes from ordered `(entry_path, raw_bytes)` entries.
pub fn write_zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>, MiseError> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for &(name, data) in entries {
        validate_entry_path(name)?;
        let offset = out.len() as u32;
        let mut crc_hasher = Hasher::new();
        crc_hasher.update(data);
        let crc = crc_hasher.finalize();

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(data)
            .map_err(|e| MiseError::Storage(e.to_string()))?;
        let compressed = encoder
            .finish()
            .map_err(|e| MiseError::Storage(e.to_string()))?;

        let (method, payload) = if compressed.len() < data.len() {
            (METHOD_DEFLATE, compressed.as_slice())
        } else {
            (METHOD_STORE, data)
        };

        let name_bytes = name.as_bytes();
        // Local File Header
        push_u32(&mut out, LFH_SIG);
        push_u16(&mut out, 20); // version needed
        push_u16(&mut out, 0); // flags
        push_u16(&mut out, method);
        push_u16(&mut out, 0); // mod time
        push_u16(&mut out, 0); // mod date
        push_u32(&mut out, crc);
        push_u32(&mut out, payload.len() as u32);
        push_u32(&mut out, data.len() as u32);
        push_u16(&mut out, name_bytes.len() as u16);
        push_u16(&mut out, 0); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(payload);

        // Central Directory Header
        push_u32(&mut central, CDH_SIG);
        push_u16(&mut central, 20); // version made by
        push_u16(&mut central, 20); // version needed
        push_u16(&mut central, 0); // flags
        push_u16(&mut central, method);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, crc);
        push_u32(&mut central, payload.len() as u32);
        push_u32(&mut central, data.len() as u32);
        push_u16(&mut central, name_bytes.len() as u16);
        push_u16(&mut central, 0); // extra len
        push_u16(&mut central, 0); // comment len
        push_u16(&mut central, 0); // disk number
        push_u16(&mut central, 0); // internal attrs
        push_u32(&mut central, 0); // external attrs
        push_u32(&mut central, offset);
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);

    // End of Central Directory
    push_u32(&mut out, EOCD_SIG);
    push_u16(&mut out, 0);
    push_u16(&mut out, 0);
    push_u16(&mut out, entries.len() as u16);
    push_u16(&mut out, entries.len() as u16);
    push_u32(&mut out, cd_size);
    push_u32(&mut out, cd_offset);
    push_u16(&mut out, 0);
    Ok(out)
}

/// Reads and validates every entry of a ZIP archive, returning a map of validated paths to bytes.
pub fn read_zip(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, MiseError> {
    if bytes.len() < 22 {
        return Err(MiseError::InvalidInput("truncated zip archive".into()));
    }
    let eocd_pos = find_eocd(bytes)
        .ok_or_else(|| MiseError::InvalidInput("missing zip EOCD signature".into()))?;
    let entry_count = read_u16(bytes, eocd_pos + 10)? as usize;
    let cd_size = read_u32(bytes, eocd_pos + 12)? as usize;
    let cd_offset = read_u32(bytes, eocd_pos + 16)? as usize;

    if cd_offset.saturating_add(cd_size) > bytes.len() {
        return Err(MiseError::InvalidInput(
            "corrupt zip central directory bounds".into(),
        ));
    }

    let mut map = BTreeMap::new();
    let mut pos = cd_offset;
    for _ in 0..entry_count {
        if read_u32(bytes, pos)? != CDH_SIG {
            return Err(MiseError::InvalidInput(
                "invalid central directory signature".into(),
            ));
        }
        let method = read_u16(bytes, pos + 10)?;
        let expected_crc = read_u32(bytes, pos + 16)?;
        let comp_size = read_u32(bytes, pos + 20)? as usize;
        let uncomp_size = read_u32(bytes, pos + 24)? as usize;
        let name_len = read_u16(bytes, pos + 28)? as usize;
        let extra_len = read_u16(bytes, pos + 30)? as usize;
        let comment_len = read_u16(bytes, pos + 32)? as usize;
        let lfh_offset = read_u32(bytes, pos + 42)? as usize;

        let name_start = pos + 46;
        let name_end = name_start + name_len;
        if name_end > bytes.len() {
            return Err(MiseError::InvalidInput("truncated zip entry name".into()));
        }
        let name = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| MiseError::InvalidInput("non-UTF8 zip entry name".into()))?
            .to_string();
        validate_entry_path(&name)?;

        if read_u32(bytes, lfh_offset)? != LFH_SIG {
            return Err(MiseError::InvalidInput(
                "invalid local file header signature".into(),
            ));
        }
        let lfh_crc = read_u32(bytes, lfh_offset + 14)?;
        if lfh_crc != 0 && lfh_crc != expected_crc {
            return Err(MiseError::InvalidInput(format!(
                "local header CRC-32 mismatch for zip entry `{name}`"
            )));
        }
        let lfh_name_len = read_u16(bytes, lfh_offset + 26)? as usize;
        let lfh_extra_len = read_u16(bytes, lfh_offset + 28)? as usize;
        let data_start = lfh_offset + 30 + lfh_name_len + lfh_extra_len;
        let data_end = data_start.saturating_add(comp_size);
        if data_end > bytes.len() {
            return Err(MiseError::InvalidInput(
                "truncated zip entry payload".into(),
            ));
        }
        let raw_payload = &bytes[data_start..data_end];

        let decoded = match method {
            METHOD_STORE => {
                if raw_payload.len() as u64 > MAX_ZIP_ENTRY_BYTES {
                    return Err(MiseError::InvalidInput(format!(
                        "zip entry `{name}` exceeds max size"
                    )));
                }
                raw_payload.to_vec()
            }
            METHOD_DEFLATE => {
                let mut dec = DeflateDecoder::new(raw_payload).take(MAX_ZIP_ENTRY_BYTES + 1);
                let mut buf = Vec::with_capacity(uncomp_size.min(64 * 1024));
                dec.read_to_end(&mut buf)
                    .map_err(|e| MiseError::InvalidInput(format!("deflate decode failed: {e}")))?;
                if buf.len() as u64 > MAX_ZIP_ENTRY_BYTES {
                    return Err(MiseError::InvalidInput(format!(
                        "zip entry `{name}` exceeds max decompressed size"
                    )));
                }
                buf
            }
            other => {
                return Err(MiseError::InvalidInput(format!(
                    "unsupported zip compression method {other}"
                )));
            }
        };

        let mut hasher = Hasher::new();
        hasher.update(&decoded);
        if hasher.finalize() != expected_crc {
            return Err(MiseError::InvalidInput(format!(
                "CRC-32 mismatch for zip entry `{name}`"
            )));
        }

        if map.insert(name.clone(), decoded).is_some() {
            return Err(MiseError::InvalidInput(format!(
                "duplicate zip entry `{name}`"
            )));
        }
        pos = name_end + extra_len + comment_len;
    }

    Ok(map)
}

fn find_eocd(bytes: &[u8]) -> Option<usize> {
    let min_start = bytes.len().saturating_sub(65_557);
    (min_start..=bytes.len() - 22)
        .rev()
        .find(|&i| bytes[i..i + 4] == EOCD_SIG.to_le_bytes())
}

fn push_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, MiseError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| MiseError::InvalidInput("unexpected EOF reading u16".into()))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, MiseError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| MiseError::InvalidInput("unexpected EOF reading u32".into()))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
