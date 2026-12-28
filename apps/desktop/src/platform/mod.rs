//! Compile-time desktop OS Platform Slice boundary (Ironside ADR-0043).

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

use mise_core::PlatformCapabilities;

/// Instantiates the compile-time active desktop OS capability adapter.
pub fn create_platform_capabilities() -> Box<dyn PlatformCapabilities> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsPlatformCapabilities::default())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Box::new(other::FallbackDesktopCapabilities::default())
    }
}
