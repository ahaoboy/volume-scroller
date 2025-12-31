//! Core functionality for taskbar detection and volume control.

use anyhow::Result;
use rdev::{simulate, EventType, Key};
use std::thread::sleep;
use std::time::Duration;

// Platform-specific volume key codes
#[cfg(target_os = "windows")]
pub const VOLUME_UP_CODE: u32 = 0xAF;
#[cfg(target_os = "windows")]
pub const VOLUME_DOWN_CODE: u32 = 0xAE;

#[cfg(target_os = "linux")]
pub const VOLUME_UP_CODE: u32 = 0x1008FF13;
#[cfg(target_os = "linux")]
pub const VOLUME_DOWN_CODE: u32 = 0x1008FF11;

#[cfg(target_os = "macos")]
pub const VOLUME_UP_CODE: u32 = 0x48;
#[cfg(target_os = "macos")]
pub const VOLUME_DOWN_CODE: u32 = 0x49;

/// Simulate a key press and release to adjust volume.
pub fn send_volume_key(up: bool) -> Result<()> {
    let code = if up { VOLUME_UP_CODE } else { VOLUME_DOWN_CODE };
    let key = Key::Unknown(code);

    simulate(&EventType::KeyPress(key))
        .map_err(|e| anyhow::anyhow!("Failed to press key: {:?}", e))?;
    sleep(Duration::from_millis(10));
    simulate(&EventType::KeyRelease(key))
        .map_err(|e| anyhow::anyhow!("Failed to release key: {:?}", e))?;

    Ok(())
}


// Stub implementations for non-Windows platforms
#[cfg(not(target_os = "windows"))]
pub fn is_mouse_in_taskbar() -> bool {
    false
}
