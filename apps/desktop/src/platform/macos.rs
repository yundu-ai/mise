//! macOS desktop `PlatformCapabilities` slice (ready to bind into `MiseAppleKit` `.app` bundles).

use ironside_engine::bitmap::{BitmapTextureRegistry, DecodedBitmap};
use qrcodegen::{QrCode, QrCodeEcc};
use serde_json::{Value, json};

static TEXTURES: OnceLock<BitmapTextureRegistry> = OnceLock::new();

fn pair() -> Result<(), MiseError> {
    let registry = TEXTURES
        .get()
        .ok_or_else(|| MiseError::Storage("No renderer".into()))?;
    let address = if_addrs::get_if_addrs()
        .map_err(|e| MiseError::Storage(e.to_string()))?
        .into_iter()
        .filter(|i| i.name.starts_with("en"))
        .find_map(|i| match i.ip() {
            std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_link_local() => Some(ip),
            _ => None,
        })
        .ok_or_else(|| MiseError::Storage("No LAN".into()))?;
    let mut texture = None;
    let result = mise_runtime::pairing::host(&mise_runtime::default_data_dir(), address, |uri| {
        let qr = QrCode::encode_text(uri, QrCodeEcc::Medium)
            .map_err(|e| MiseError::Storage(e.to_string()))?;
        let size = (qr.size() + 8) * 6;
        let mut pixels = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let v = if qr.get_module(x / 6 - 4, y / 6 - 4) {
                    0
                } else {
                    255
                };
                pixels.extend([v, v, v, 255]);
            }
        }
        let image = DecodedBitmap::from_rgba(size as u32, size as u32, pixels)
            .map_err(|e| MiseError::Storage(e.to_string()))?;
        let id = registry.insert(image);
        texture = Some(id);
        if let Some(callback) = EVENTS.get() {
            callback(json!({"event":"pair-code","image":id.0}));
        }
        Ok(())
    });
    if let Some(id) = texture {
        registry.remove(id);
    }
    result.map(|_| ())
}

use std::{
    ffi::{CStr, CString, c_char},
    sync::OnceLock,
};

static EVENTS: OnceLock<Box<dyn Fn(Value) + Send + Sync>> = OnceLock::new();

pub fn connect(registry: BitmapTextureRegistry, callback: impl Fn(Value) + Send + Sync + 'static) {
    let _ = TEXTURES.set(registry);
    let _ = EVENTS.set(Box::new(callback));
}

#[allow(unsafe_code)]
unsafe extern "C" {
    fn mise_apple_request(raw: *const c_char, callback: extern "C" fn(*const c_char));
}

#[allow(unsafe_code)]
extern "C" fn receive(raw: *const c_char) {
    // SAFETY: Swift passes a non-null UTF-8 string inside withCString for the duration of this call.
    let data = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if let (Ok(value), Some(callback)) = (serde_json::from_slice(data), EVENTS.get()) {
        callback(value);
    }
}

#[allow(unsafe_code)]
fn send(value: Value) {
    if let Ok(raw) = CString::new(value.to_string()) {
        // SAFETY: The Swift bridge copies the string synchronously and retains only the static callback.
        unsafe {
            mise_apple_request(raw.as_ptr(), receive);
        }
    }
}

use mise_core::{
    CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement,
    PlatformCapabilities, ScheduledNotification,
};

#[derive(Debug, Default)]
pub struct MacOsPlatformCapabilities {
    entitlement: EntitlementTier,
}

impl PlatformCapabilities for MacOsPlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        send(json!({"action":"keep_awake","enabled":enabled}));
    }
    fn schedule_timer_notification(&mut self, n: ScheduledNotification) -> Result<(), MiseError> {
        send(
            json!({"action":"timer_schedule","timer_id":n.timer_id,"title":n.title,"fire_after_secs":n.fire_after_secs}),
        );
        Ok(())
    }
    fn cancel_timer_notification(&mut self, id: CookingTimerId) {
        send(json!({"action":"timer_cancel","timer_id":id}));
    }
    fn request_cloud_sync(&mut self, batch: &str) -> bool {
        if EVENTS.get().is_none() {
            return false;
        }
        send(json!({"action":"cloud_sync","batch":batch}));
        true
    }

    fn request_pairing(&mut self) -> bool {
        if EVENTS.get().is_none() {
            return false;
        }
        std::thread::spawn(|| {
            let ok = pair().is_ok();
            if let Some(callback) = EVENTS.get() {
                callback(json!({"event":"paired","ok":ok}));
            }
        });
        true
    }
    fn request_pro_purchase(&mut self, product: &str) {
        send(json!({"action":"purchase_pro","product_id":product}));
    }
    fn request_restore_purchases(&mut self) {
        send(json!({"action":"restore_purchases"}));
    }
    fn export_to_reminders(&mut self, title: &str, items: &[String]) -> Result<(), MiseError> {
        send(json!({"action":"reminders","title":title,"items":items}));
        Ok(())
    }
    fn export_recipe(&mut self, format: &str, data: &str) -> bool {
        send(json!({"action":"export_recipe","format":format,"data":data}));
        true
    }
    fn recipe_export_failed(&mut self) {
        if let Some(callback) = EVENTS.get() {
            callback(json!({"event":"recipe-export-error"}));
        }
    }
    fn share_text(&mut self, text: &str) -> Result<(), MiseError> {
        send(json!({"action":"share","text":text}));
        Ok(())
    }
    fn entitlement_tier(&self) -> EntitlementTier {
        self.entitlement
    }

    fn set_entitlement_tier(&mut self, tier: EntitlementTier) {
        self.entitlement = tier;
    }

    fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        (!self.entitlement.is_pro()).then(|| NativeAdCard::sponsored_sample(placement))
    }

    fn preferred_locales(&self) -> Vec<String> {
        sys_locale::get_locales().collect()
    }
}
