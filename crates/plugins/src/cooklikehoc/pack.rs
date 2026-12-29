//! Deterministic directory scanner, image normalizer (<= 2048px), and `.mise` v2 packer for `CookLikeHOC`.

use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{GenericImageView, ImageFormat};
use mise_core::{
    BUNDLE_SCHEMA_VERSION, BundleMetadata, Collection, MAX_MEDIA_LONG_EDGE, MediaAsset, MediaId,
    MiseError, Recipe, RecipeBundleManifest, RecipeOrigin,
};
use mise_store::{compute_media_id, pack_manifest_to_zip};

use super::parser::parse_dish_markdown;
use super::{
    BASE_PREP_CATEGORY, COOKLIKEHOC_CATEGORIES, COOKLIKEHOC_SOURCE_LABEL, CookLikeHocPackStats,
};

/// Deterministically scans a local `CookLikeHOC` directory and packs all recognized category
/// recipes, `配料/` base preps, nutrition tables, and normalized local images into a validated
/// `.mise` v2 `RecipeBundle` ZIP archive.
pub fn pack_cooklikehoc_directory(
    source_dir: &Path,
    now_ms: i64,
) -> Result<(Vec<u8>, CookLikeHocPackStats), MiseError> {
    if !source_dir.is_dir() {
        return Err(MiseError::InvalidInput(format!(
            "CookLikeHOC source directory `{}` does not exist or is not a directory",
            source_dir.display()
        )));
    }

    let mut category_dirs: Vec<(&str, bool)> = COOKLIKEHOC_CATEGORIES
        .iter()
        .map(|&cat| (cat, false))
        .collect();
    category_dirs.push((BASE_PREP_CATEGORY, true));

    let mut collections: Vec<Collection> = Vec::new();
    let mut recipes: Vec<Recipe> = Vec::new();
    let mut media_assets: BTreeMap<MediaId, MediaAsset> = BTreeMap::new();
    let mut media_blobs: BTreeMap<MediaId, Vec<u8>> = BTreeMap::new();
    let mut base_prep_count = 0_usize;

    for (category, is_base_prep) in category_dirs {
        let dir = source_dir.join(category);
        if !dir.is_dir() {
            continue;
        }
        let md_files = collect_markdown_files(&dir)?;
        if md_files.is_empty() {
            continue;
        }

        let collection = Collection::new(category, now_ms)?;
        let collection_id = collection.id;
        collections.push(collection);

        for md_path in md_files {
            let raw = fs::read_to_string(&md_path).map_err(|e| {
                MiseError::Storage(format!("failed to read `{}`: {e}", md_path.display()))
            })?;
            let fallback_title = md_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("未命名菜谱");
            let parsed = parse_dish_markdown(&raw, fallback_title)?;

            let mut recipe = Recipe::new(parsed.title, parsed.base_servings, now_ms)?;
            recipe.subtitle = parsed.subtitle;
            recipe.collection_ids.push(collection_id);
            recipe.ingredients = parsed.ingredients;
            recipe.steps = parsed.steps;
            recipe.nutrition = parsed.nutrition;
            recipe.cook_duration_secs = parsed.cook_duration_secs;
            recipe.total_duration_secs = parsed.cook_duration_secs;

            let md_dir = md_path.parent().unwrap_or(source_dir);
            if let Some(ref rel_img) = parsed.cover_image {
                if let Some((asset, bytes)) =
                    load_normalized_image(source_dir, md_dir, rel_img, now_ms)?
                {
                    recipe.cover_media_id = Some(asset.id.clone());
                    media_blobs.entry(asset.id.clone()).or_insert(bytes);
                    media_assets.entry(asset.id.clone()).or_insert(asset);
                }
            }
            for (step_idx, rel_img) in &parsed.step_images {
                if let Some((asset, bytes)) =
                    load_normalized_image(source_dir, md_dir, rel_img, now_ms)?
                {
                    if let Some(step) = recipe.steps.get_mut(*step_idx) {
                        step.media_id = Some(asset.id.clone());
                    }
                    media_blobs.entry(asset.id.clone()).or_insert(bytes);
                    media_assets.entry(asset.id.clone()).or_insert(asset);
                }
            }

            // Deterministic POSIX relative source_recipe_id ensures cross-platform idempotent re-imports.
            let rel_id = normalize_relative_id(source_dir, &md_path);
            let fingerprint = recipe.content_fingerprint();
            recipe.origin = RecipeOrigin::Imported {
                source_label: COOKLIKEHOC_SOURCE_LABEL.to_string(),
                source_recipe_id: Some(rel_id),
                source_content_hash: Some(fingerprint),
            };

            if is_base_prep {
                base_prep_count += 1;
            }
            recipes.push(recipe);
        }
    }

    if recipes.is_empty() {
        return Err(MiseError::InvalidInput(format!(
            "no CookLikeHOC Markdown recipes found in `{}`",
            source_dir.display()
        )));
    }

    let stats = CookLikeHocPackStats {
        recipe_count: recipes.len(),
        collection_count: collections.len(),
        base_prep_count,
        media_asset_count: media_assets.len(),
    };

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: now_ms,
        bundle_meta: Some(BundleMetadata {
            name: "CookLikeHOC Recipe Bundle".to_string(),
            version: Some("1.0.0".to_string()),
            author: Some("CookLikeHOC Local Import".to_string()),
            license: None,
            description: Some(
                "Deterministic local .mise v2 bundle packed by Mise CookLikeHOC importer"
                    .to_string(),
            ),
            source_url: None,
        }),
        collections,
        recipes,
        cook_logs: Vec::new(),
        media_assets: media_assets.into_values().collect(),
    };

    let bytes = pack_manifest_to_zip(&manifest, &media_blobs)?;
    Ok((bytes, stats))
}

fn collect_markdown_files(dir: &Path) -> Result<Vec<PathBuf>, MiseError> {
    let mut out = Vec::new();
    walk_markdown_dir(dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_markdown_dir(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), MiseError> {
    let entries = fs::read_dir(dir).map_err(|e| {
        MiseError::Storage(format!("failed to read directory `{}`: {e}", dir.display()))
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| MiseError::Storage(e.to_string()))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk_markdown_dir(&path, out)?;
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            && !name.eq_ignore_ascii_case("readme.md")
        {
            out.push(path);
        }
    }
    Ok(())
}

fn normalize_relative_id(root: &Path, file: &Path) -> String {
    let rel = file.strip_prefix(root).unwrap_or(file);
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn load_normalized_image(
    source_root: &Path,
    md_dir: &Path,
    raw_link: &str,
    now_ms: i64,
) -> Result<Option<(MediaAsset, Vec<u8>)>, MiseError> {
    let link = raw_link.trim();
    if link.is_empty()
        || link.starts_with("http://")
        || link.starts_with("https://")
        || link.starts_with("data:")
    {
        return Ok(None);
    }

    let decoded_link = link.replace("%20", " ");
    let candidate = md_dir.join(&decoded_link);
    let resolved = if candidate.is_file() {
        candidate
    } else {
        let fallback = source_root.join(decoded_link.trim_start_matches(['/', '\\']));
        if fallback.is_file() {
            fallback
        } else {
            return Ok(None);
        }
    };

    // Guard against escaping outside source_root via crafted relative links.
    let canonical_root = source_root
        .canonicalize()
        .map_err(|e| MiseError::Storage(e.to_string()))?;
    let canonical_img = resolved
        .canonicalize()
        .map_err(|e| MiseError::Storage(e.to_string()))?;
    if !canonical_img.starts_with(&canonical_root) {
        return Ok(None);
    }

    let raw_bytes = fs::read(&canonical_img).map_err(|e| {
        MiseError::Storage(format!(
            "failed to read image `{}`: {e}",
            canonical_img.display()
        ))
    })?;
    let Ok(format) = image::guess_format(&raw_bytes) else {
        return Ok(None);
    };
    let Ok(decoded) = image::load_from_memory_with_format(&raw_bytes, format) else {
        return Ok(None);
    };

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
            resized
                .write_to(&mut buf, out_fmt)
                .map_err(|e| MiseError::Storage(format!("failed to encode resized image: {e}")))?;
            (resized, buf.into_inner(), mime_for(out_fmt))
        } else {
            (decoded, raw_bytes, mime_for(format))
        };

    let (width, height) = final_img.dimensions();
    let tiny = final_img.resize_exact(1, 1, FilterType::Triangle).to_rgb8();
    let px = tiny.get_pixel(0, 0);
    let placeholder_hex = Some(format!("#{:02X}{:02X}{:02X}", px[0], px[1], px[2]));
    let id = compute_media_id(&final_bytes);

    let asset = MediaAsset {
        id,
        width,
        height,
        mime_type: mime_type.to_string(),
        byte_len: final_bytes.len() as u64,
        placeholder_hex,
        created_at_ms: now_ms,
    };
    Ok(Some((asset, final_bytes)))
}

fn mime_for(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Png => "image/png",
        _ => "application/octet-stream",
    }
}
