//! Built-in editorial food photography assets embedded as compact JPEGs and uploaded uniformly
//! to `WinitHost` (`BitmapTextureRegistry`), Mobile `AppController`, and headless visual audit.

use ironside_core::scene::ImageId;
use ironside_engine::bitmap::{BitmapTextureRegistry, DecodedBitmap};
use mise_core::Recipe;

/// External-namespace bitmap IDs matching `BitmapTextureRegistry` allocation order (`1..=4`).
const BITMAP_NAMESPACE_BIT: u64 = 1u64 << 62;

pub const IMG_GINGER_NOODLES: ImageId = ImageId(BITMAP_NAMESPACE_BIT | 1);
pub const IMG_MISO_SALMON: ImageId = ImageId(BITMAP_NAMESPACE_BIT | 2);
pub const IMG_BEEF_RADISH: ImageId = ImageId(BITMAP_NAMESPACE_BIT | 3);
pub const IMG_STEAMED_EGG: ImageId = ImageId(BITMAP_NAMESPACE_BIT | 4);

const GINGER_NOODLES_JPG: &[u8] = include_bytes!("../assets/dishes/ginger_noodles.jpg");
const MISO_SALMON_JPG: &[u8] = include_bytes!("../assets/dishes/miso_salmon.jpg");
const BEEF_RADISH_JPG: &[u8] = include_bytes!("../assets/dishes/beef_radish.jpg");
const STEAMED_EGG_JPG: &[u8] = include_bytes!("../assets/dishes/steamed_egg.jpg");

/// Decoded RGBA8 texture ready for GPU or software renderer upload.
pub struct DecodedDishTexture {
    pub id: ImageId,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decodes all built-in dish cover photos into RGBA8 buffers once at host startup.
pub fn decode_builtin_dish_textures() -> Vec<DecodedDishTexture> {
    let sources: [(ImageId, &[u8]); 4] = [
        (IMG_GINGER_NOODLES, GINGER_NOODLES_JPG),
        (IMG_MISO_SALMON, MISO_SALMON_JPG),
        (IMG_BEEF_RADISH, BEEF_RADISH_JPG),
        (IMG_STEAMED_EGG, STEAMED_EGG_JPG),
    ];

    sources
        .into_iter()
        .filter_map(|(id, bytes)| {
            let img = image::load_from_memory(bytes).ok()?.to_rgba8();
            let (width, height) = img.dimensions();
            Some(DecodedDishTexture {
                id,
                width,
                height,
                rgba: img.into_raw(),
            })
        })
        .collect()
}

/// Builds a ready-to-sync `BitmapTextureRegistry` for `WinitHost` so Desktop GPU windows
/// automatically upload every built-in dish photograph using the exact `IMG_*` IDs.
pub fn build_builtin_bitmap_registry() -> BitmapTextureRegistry {
    let registry = BitmapTextureRegistry::new();
    for tex in decode_builtin_dish_textures() {
        if let Ok(bitmap) = DecodedBitmap::from_rgba(tex.width, tex.height, tex.rgba) {
            let allocated = registry.insert(bitmap);
            debug_assert_eq!(allocated, tex.id);
        }
    }
    registry
}

/// Deterministically resolves the best matching editorial cover photo for a recipe.
pub fn cover_image_for_recipe(recipe: &Recipe) -> ImageId {
    let title = recipe.title.as_str();
    if title.contains("面") || title.contains("Noodle") {
        IMG_GINGER_NOODLES
    } else if title.contains("三文鱼") || title.contains("鱼") || title.contains("Salmon") {
        IMG_MISO_SALMON
    } else if title.contains("牛") || title.contains("炖") || title.contains("Beef") {
        IMG_BEEF_RADISH
    } else if title.contains("蛋") || title.contains("Egg") || title.contains("巴斯克") {
        IMG_STEAMED_EGG
    } else {
        let hash = recipe
            .title
            .bytes()
            .fold(0usize, |acc, b| acc.wrapping_add(usize::from(b)));
        match hash % 4 {
            0 => IMG_GINGER_NOODLES,
            1 => IMG_MISO_SALMON,
            2 => IMG_BEEF_RADISH,
            _ => IMG_STEAMED_EGG,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverKey {
    Stored(mise_core::MediaId),
    Illustration(&'static str),
}

pub fn illustration(recipe: &Recipe) -> Option<&'static str> {
    let ("cooklikehoc", path) = recipe.origin.external_source()? else {
        return None;
    };
    match (path, recipe.title.as_str()) {
        ("蒸菜/三色虾仁.md", "三色虾仁") => Some("shrimp"),
        ("炒菜/什锦蛋炒饭.md", "什锦蛋炒饭") => Some("rice"),
        ("主食/Q 弹虾滑馄饨.md", "Q 弹虾滑馄饨") => Some("wontons"),
        _ => None,
    }
}

impl crate::state::MiseUiState {
    pub fn cover_key(&self, recipe: &Recipe) -> Option<CoverKey> {
        if !self.cover_widths.is_empty()
            && recipe
                .cover_media_id
                .as_ref()
                .and_then(|id| self.cover_widths.get(id))
                .is_none_or(|&width| width < 720)
        {
            if let Some(name) = illustration(recipe) {
                return Some(CoverKey::Illustration(name));
            }
        }
        recipe.cover_media_id.clone().map(CoverKey::Stored)
    }

    pub fn illustrated(&self, recipe: &Recipe) -> bool {
        matches!(self.cover_key(recipe), Some(CoverKey::Illustration(_)))
    }

    /// Read dimensions without loading image blobs. Width is measured after the 4:3 crop.
    pub fn index_cover_widths(&mut self) {
        let Some(runtime) = &self.runtime else { return };
        let handle = runtime.kernel_handle();
        let Ok(kernel) = handle.lock() else { return };
        if let Ok(assets) = kernel.app().store().list_media_assets() {
            self.cover_widths = assets
                .into_iter()
                .map(|a| (a.id, a.width.min(a.height * 4 / 3)))
                .collect();
        }
    }

    pub fn thumbnail_only(&self, recipe: &Recipe) -> bool {
        let layout = self.layout_metrics();
        let available = layout.viewport_width - layout.page_margin * 2.0;
        layout.is_compact()
            && !self.illustrated(recipe)
            && recipe
                .cover_media_id
                .as_ref()
                .and_then(|id| self.cover_widths.get(id))
                .is_some_and(|&width| (width as f32) < available * 2.0)
    }

    pub fn missing_covers(&self, limit: usize) -> Vec<CoverKey> {
        let mut ids = Vec::new();
        let recipes = match self.screen {
            crate::MiseScreen::RecipeDetail => self.selected_recipe().into_iter().collect(),
            crate::MiseScreen::MealPlan => {
                let mut planned: Vec<_> = self
                    .meal_plan
                    .iter()
                    .filter_map(|entry| self.recipes.iter().find(|r| r.id == entry.recipe_id))
                    .take(limit)
                    .collect();
                if planned.is_empty() {
                    planned.extend(self.recipes.first());
                }
                planned
            }
            _ => self.library_recipes().into_iter().take(limit).collect(),
        };
        for recipe in recipes {
            if let Some(id) = self.cover_key(recipe) {
                if !self.loaded_covers.contains_key(&id) && !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        ids
    }

    pub fn library_cover(&self, recipe: &Recipe) -> Option<ImageId> {
        if let Some(id) = self.cover_key(recipe) {
            return self.loaded_covers.get(&id).copied();
        }
        (self
            .runtime
            .as_ref()
            .is_none_or(mise_runtime::MiseRuntime::is_demo)
            || is_builtin(recipe))
        .then(|| cover_image_for_recipe(recipe))
    }
}

fn is_builtin(recipe: &Recipe) -> bool {
    matches!(
        recipe.origin.external_source(),
        Some(("mise.starter_pack", _))
    )
}

pub fn decode_covers(
    runtime: &mise_runtime::MiseRuntime,
    ids: Vec<CoverKey>,
    start: usize,
) -> Vec<(CoverKey, DecodedDishTexture)> {
    let handle = runtime.kernel_handle();
    ids.into_iter()
        .filter_map(|id| {
            let bytes = match &id {
                CoverKey::Stored(id) => handle.lock().ok()?.app().media().read_blob(id).ok()??,
                CoverKey::Illustration("shrimp") => {
                    include_bytes!("../assets/dishes/shrimp.jpg").to_vec()
                }
                CoverKey::Illustration("rice") => {
                    include_bytes!("../assets/dishes/fried_rice.jpg").to_vec()
                }
                CoverKey::Illustration("wontons") => {
                    include_bytes!("../assets/dishes/wontons.jpg").to_vec()
                }
                _ => return None,
            };
            let image = image::load_from_memory(&bytes).ok()?;
            let unit = (image.width() / 4).min(image.height() / 3).clamp(1, 300);
            let bitmap = image
                .resize_to_fill(unit * 4, unit * 3, image::imageops::FilterType::Lanczos3)
                .into_rgba8();
            Some((id, bitmap))
        })
        .enumerate()
        .map(|(index, (id, bitmap))| {
            (
                id,
                DecodedDishTexture {
                    id: ImageId(BITMAP_NAMESPACE_BIT | (5 + (start + index) as u64)),
                    width: bitmap.width(),
                    height: bitmap.height(),
                    rgba: bitmap.into_raw(),
                },
            )
        })
        .collect()
}
