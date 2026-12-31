//! Dedicated connections prevent network waits from stalling foreground SQLite reads.
use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use mise_core::{DeviceSyncReport, MiseError};
use mise_kernel::{LAST_QR, MiseKernelApp, mise_default_kernel_config};
use mise_store::LanQrSyncHost;
use serde_json::{Value, json};
use std::{net::Ipv4Addr, path::Path};

/// Opt-in builds for isolated hardware verification only, pending a two-device signoff.
pub fn enabled() -> bool {
    cfg!(debug_assertions) && option_env!("MISE_QR_DEVICE_TEST") == Some("1")
}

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
    let app = MiseKernelApp::open(dir.join("mise.db"))?;
    let host = LanQrSyncHost::bind(&format!("{ip}:0"), "Mac", now())?;
    ready(&host.payload().encode_uri()?)?;
    transfer(
        app.with_qr_listener(host),
        "mise.host_qr_sync_session",
        json!({}),
    )
}

pub fn join(dir: &Path, uri: &str) -> Result<DeviceSyncReport, MiseError> {
    let app = MiseKernelApp::open(dir.join("mise.db"))?;
    let device = if cfg!(target_env = "ohos") {
        "HarmonyOS"
    } else {
        "iOS"
    };
    transfer(
        app,
        "mise.join_qr_sync_session",
        json!({"device_name":device,"qr_uri":uri}),
    )
}

fn transfer(
    app: MiseKernelApp,
    action: &str,
    params: Value,
) -> Result<DeviceSyncReport, MiseError> {
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .map_err(|err| MiseError::Storage(err.to_string()))?;
    let outcome = kernel
        .dispatch(ActionRequest::new(Actor::system("sync"), action, params))
        .map_err(|err| MiseError::Storage(err.to_string()))?;
    let DispatchOutcome::Applied(mut out) = outcome else {
        return Err(MiseError::PermissionDenied("QR sync not applied".into()));
    };
    serde_json::from_value(out.output["report"].take())
        .map_err(|err| MiseError::Storage(err.to_string()))
}
