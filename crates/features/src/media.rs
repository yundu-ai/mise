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
