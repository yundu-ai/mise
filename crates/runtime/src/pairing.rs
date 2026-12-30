//! Dedicated connections prevent network waits from stalling foreground SQLite reads.
use mise_core::{DeviceSyncReport, MiseError};
use mise_store::{LanQrSyncHost, MediaStore, MiseStore, join_lan_qr_sync_session};
use std::{net::Ipv4Addr, path::Path};

/// Opt-in builds for isolated hardware verification only, pending a two-device signoff.
pub fn enabled() -> bool {
    cfg!(debug_assertions) && option_env!("MISE_QR_DEVICE_TEST") == Some("1")
}

const LAST_QR: &str = "last_qr_success_ms";

impl crate::MiseRuntime {
    pub fn last_qr_transfer(&self) -> Option<String> {
        let handle = self.kernel_handle();
        let kernel = handle.lock().ok()?;
        let ms = kernel
            .app()
            .store()
            .get_app_meta(LAST_QR)
            .ok()??
            .parse()
            .ok()?;
        Some(
            chrono::DateTime::from_timestamp_millis(ms)?
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string(),
        )
    }
}

fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn host(
    dir: &Path,
    ip: Ipv4Addr,
    ready: impl FnOnce(&str) -> Result<(), MiseError>,
) -> Result<DeviceSyncReport, MiseError> {
    let store = MiseStore::open(dir.join("mise.db"))?;
    let media = MediaStore::open(dir.join("media"))?;
    let mut clock = store.restore_clock(now())?;
    let host = LanQrSyncHost::bind(&format!("{ip}:0"), "Mac", now())?;
    ready(&host.payload().encode_uri()?)?;
    let receipt = host.accept_and_sync_once(&store, &media, &mut clock, now())?;
    store.set_app_meta(LAST_QR, &now().to_string())?;
    Ok(receipt)
}

pub fn join(dir: &Path, uri: &str) -> Result<DeviceSyncReport, MiseError> {
    let store = MiseStore::open(dir.join("mise.db"))?;
    let media = MediaStore::open(dir.join("media"))?;
    let mut clock = store.restore_clock(now())?;
    let receipt = join_lan_qr_sync_session(
        uri,
        if cfg!(target_env = "ohos") {
            "HarmonyOS"
        } else {
            "iOS"
        },
        &store,
        &media,
        &mut clock,
        now(),
    )?;
    store.set_app_meta(LAST_QR, &now().to_string())?;
    Ok(receipt)
}
