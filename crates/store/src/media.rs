//! Content-addressed `MediaAsset` file storage, image normalization, and reachability GC.

use std::collections::HashSet;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{GenericImageView, ImageFormat};
use mise_core::{MAX_MEDIA_LONG_EDGE, MediaAsset, MediaId, MiseError};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::{MiseStore, storage_err};

/// Summary of a garbage collection pass over unreferenced media blobs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaGcReport {
    pub removed_files: usize,
    pub removed_metadata_rows: usize,
    pub retained_assets: usize,
}

/// Content-addressed local directory storing immutable image binaries outside SQLite.
pub struct MediaStore {
    root: PathBuf,
}

impl MediaStore {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, MiseError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(storage_err)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Computes the on-disk path for `id` using a 2-character hex shard prefix.
    pub fn blob_path(&self, id: &MediaId) -> PathBuf {
        let hex = id.as_str();
        self.root.join(&hex[..2]).join(hex)
    }

    /// Normalizes raw image bytes (long edge <= 2048px), writes them content-addressed by SHA-256,
    /// deduplicates identical normalized bytes, and records metadata in `store`.
    pub fn ingest_image(
        &self,
        store: &MiseStore,
        raw_bytes: &[u8],
        now_ms: i64,
    ) -> Result<MediaAsset, MiseError> {
        let format = image::guess_format(raw_bytes)
            .map_err(|e| MiseError::InvalidInput(format!("unsupported image format: {e}")))?;
        let decoded = image::load_from_memory_with_format(raw_bytes, format)
            .map_err(|e| MiseError::InvalidInput(format!("corrupt image data: {e}")))?;

        let (orig_w, orig_h) = decoded.dimensions();
        let (final_img, final_bytes, mime_type) =
            if orig_w > MAX_MEDIA_LONG_EDGE || orig_h > MAX_MEDIA_LONG_EDGE {
                let resized = decoded.resize(
                    MAX_MEDIA_LONG_EDGE,
                    MAX_MEDIA_LONG_EDGE,
                    FilterType::Lanczos3,
                );
                let mut buf = Cursor::new(Vec::new());
                let out_fmt = match format {
                    ImageFormat::Jpeg => ImageFormat::Jpeg,
                    _ => ImageFormat::Png,
                };
                resized.write_to(&mut buf, out_fmt).map_err(storage_err)?;
                let mime = mime_for(out_fmt);
                (resized, buf.into_inner(), mime)
            } else {
                (decoded, raw_bytes.to_vec(), mime_for(format))
            };

        let (width, height) = final_img.dimensions();
        let placeholder_hex = Some(compute_placeholder_hex(&final_img));
        let id = compute_media_id(&final_bytes);
        self.write_blob_if_missing(&id, &final_bytes)?;

        let asset = MediaAsset {
            id,
            width,
            height,
            mime_type: mime_type.to_string(),
            byte_len: final_bytes.len() as u64,
            placeholder_hex,
            created_at_ms: now_ms,
        };
        store.upsert_media_asset(&asset)?;
        Ok(asset)
    }

    /// Writes already-verified raw bytes under their SHA-256 `MediaId` (used by bundle import/sync).
    pub fn put_verified_blob(
        &self,
        store: &MiseStore,
        asset: &MediaAsset,
        bytes: &[u8],
    ) -> Result<(), MiseError> {
        let actual = compute_media_id(bytes);
        if actual != asset.id {
            return Err(MiseError::InvalidInput(format!(
                "media hash mismatch: expected {}, got {}",
                asset.id, actual
            )));
        }
        self.write_blob_if_missing(&asset.id, bytes)?;
        store.upsert_media_asset(asset)?;
        Ok(())
    }

    pub fn read_blob(&self, id: &MediaId) -> Result<Option<Vec<u8>>, MiseError> {
        let path = self.blob_path(id);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(path).map_err(storage_err)?;
        Ok(Some(bytes))
    }

    /// Removes only unreferenced media blobs and metadata rows.
    /// Never deletes any `MediaAsset` referenced by a live `Recipe`, `CookStep`, or `CookLog`.
    pub fn collect_garbage(&self, store: &MiseStore) -> Result<MediaGcReport, MiseError> {
        let live = store.collect_referenced_media_ids()?;
        let mut report = MediaGcReport {
            retained_assets: live.len(),
            ..MediaGcReport::default()
        };

        // 1. Remove orphaned metadata rows in SQLite.
        let all_meta = store.list_media_assets()?;
        for asset in all_meta {
            if !live.contains(&asset.id) && store.delete_media_asset(&asset.id)? {
                report.removed_metadata_rows += 1;
            }
        }

        // 2. Remove orphaned files from content-addressed shard directories.
        if self.root.exists() {
            for shard in fs::read_dir(&self.root).map_err(storage_err)? {
                let shard = shard.map_err(storage_err)?;
                if !shard.path().is_dir() {
                    continue;
                }
                for entry in fs::read_dir(shard.path()).map_err(storage_err)? {
                    let entry = entry.map_err(storage_err)?;
                    let name = entry.file_name().to_string_lossy().to_string();
                    let keep = MediaId::parse(&name).is_ok_and(|id| live.contains(&id));
                    if !keep && entry.path().is_file() {
                        fs::remove_file(entry.path()).map_err(storage_err)?;
                        report.removed_files += 1;
                    }
                }
            }
        }

        Ok(report)
    }

    fn write_blob_if_missing(&self, id: &MediaId, bytes: &[u8]) -> Result<(), MiseError> {
        let path = self.blob_path(id);
        if path.exists() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(storage_err)?;
        }
        fs::write(path, bytes).map_err(storage_err)?;
        Ok(())
    }
}

pub fn compute_media_id(bytes: &[u8]) -> MediaId {
    let digest = Sha256::digest(bytes);
    let hex_str = hex::encode(digest);
    MediaId::parse(hex_str).expect("sha256 hex digest is always 64 lowercase hex chars")
}

fn mime_for(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Png => "image/png",
        _ => "application/octet-stream",
    }
}

fn compute_placeholder_hex(img: &image::DynamicImage) -> String {
    let tiny = img.resize_exact(1, 1, FilterType::Triangle).to_rgb8();
    let p = tiny.get_pixel(0, 0);
    format!("#{:02X}{:02X}{:02X}", p[0], p[1], p[2])
}

impl MiseStore {
    pub fn upsert_media_asset(&self, asset: &MediaAsset) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT INTO media_assets (
                    id, width, height, mime_type, byte_len, placeholder_hex, created_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO NOTHING",
                params![
                    asset.id.as_str(),
                    asset.width,
                    asset.height,
                    asset.mime_type,
                    asset.byte_len as i64,
                    asset.placeholder_hex,
                    asset.created_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn get_media_asset(&self, id: &MediaId) -> Result<Option<MediaAsset>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, width, height, mime_type, byte_len, placeholder_hex, created_at_ms
                 FROM media_assets WHERE id = ?1",
                params![id.as_str()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, u32>(1)?,
                        row.get::<_, u32>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, i64>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;

        match row {
            Some((raw_id, width, height, mime_type, byte_len, placeholder_hex, created_at_ms)) => {
                Ok(Some(MediaAsset {
                    id: MediaId::parse(raw_id)?,
                    width,
                    height,
                    mime_type,
                    byte_len: byte_len.max(0) as u64,
                    placeholder_hex,
                    created_at_ms,
                }))
            }
            None => Ok(None),
        }
    }

    pub fn list_media_assets(&self) -> Result<Vec<MediaAsset>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, width, height, mime_type, byte_len, placeholder_hex, created_at_ms
                 FROM media_assets ORDER BY created_at_ms DESC",
            )
            .map_err(storage_err)?;
        let rows: Vec<_> = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, u32>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(
                |(raw_id, width, height, mime_type, byte_len, placeholder_hex, created_at_ms)| {
                    Ok(MediaAsset {
                        id: MediaId::parse(raw_id)?,
                        width,
                        height,
                        mime_type,
                        byte_len: byte_len.max(0) as u64,
                        placeholder_hex,
                        created_at_ms,
                    })
                },
            )
            .collect()
    }

    pub fn delete_media_asset(&self, id: &MediaId) -> Result<bool, MiseError> {
        let rows = self
            .conn()
            .execute(
                "DELETE FROM media_assets WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(storage_err)?;
        Ok(rows > 0)
    }

    /// Scans all live `Recipe`, `CookStep`, and `CookLog` references to compute reachable `MediaId`s.
    pub fn collect_referenced_media_ids(&self) -> Result<HashSet<MediaId>, MiseError> {
        let mut live = HashSet::new();

        for sql in [
            "SELECT cover_media_id FROM recipes WHERE cover_media_id IS NOT NULL",
            "SELECT media_id FROM cook_steps WHERE media_id IS NOT NULL",
        ] {
            let mut stmt = self.conn().prepare(sql).map_err(storage_err)?;
            let ids: Vec<String> = stmt
                .query_map([], |row| row.get(0))
                .map_err(storage_err)?
                .collect::<Result<_, _>>()
                .map_err(storage_err)?;
            for raw in ids {
                if let Ok(id) = MediaId::parse(raw) {
                    live.insert(id);
                }
            }
        }

        let mut stmt = self
            .conn()
            .prepare("SELECT media_ids_json FROM cook_logs")
            .map_err(storage_err)?;
        let rows: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;
        for json_str in rows {
            if let Ok(ids) = serde_json::from_str::<Vec<MediaId>>(&json_str) {
                live.extend(ids);
            }
        }

        Ok(live)
    }
}
