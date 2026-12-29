//! Dedicated connections prevent network waits from stalling foreground SQLite reads.
use mise_core::{DeviceSyncReport, MiseError};
use mise_store::{LanQrSyncHost, MediaStore, MiseStore, join_lan_qr_sync_session};
use std::{net::Ipv4Addr, path::Path};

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
    host.accept_and_sync_once(&store, &media, &mut clock, now())
}

pub fn join(dir: &Path, uri: &str) -> Result<DeviceSyncReport, MiseError> {
    let store = MiseStore::open(dir.join("mise.db"))?;
    let media = MediaStore::open(dir.join("media"))?;
    let mut clock = store.restore_clock(now())?;
    join_lan_qr_sync_session(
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
    )
}
