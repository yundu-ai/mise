//! Compile-time desktop OS Platform Slice boundary (Ironside ADR-0043).

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::connect;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod other;
#[cfg(test)]
mod tests;
#[cfg(target_os = "windows")]
mod windows;

use mise_core::PlatformCapabilities;

/// Instantiates the compile-time active desktop OS capability adapter.
pub fn create_platform_capabilities() -> Box<dyn PlatformCapabilities> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsPlatformCapabilities::default())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsPlatformCapabilities::default())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Box::new(other::FallbackDesktopCapabilities::default())
    }
}
