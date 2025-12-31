//! Volume Scroller - Adjust system volume by scrolling on the taskbar.

mod core;
mod platform;
use platform::*;
use anyhow::Result;
use rdev::{listen, Event, EventType};
use std::sync::mpsc;
use std::thread;
pub use core::send_volume_key;

/// Start the volume scroller event loop.
/// Listens for mouse wheel events and adjusts volume when mouse is over taskbar.
pub fn run() -> Result<()> {
    println!("Volume Scroller started. Scroll on taskbar to adjust volume.");
    println!("Press Ctrl+C to exit.");

    // Use channel to handle events from the listener callback
    let (tx, rx) = mpsc::channel::<i64>();

    // Spawn listener in a separate thread
    thread::spawn(move || {
        let tx = tx;
        if let Err(e) = listen(move |event: Event| {
            if let EventType::Wheel { delta_y, .. } = event.event_type {
                if delta_y != 0 {
                    let _ = tx.send(delta_y);
                }
            }
        }) {
            eprintln!("Listener error: {:?}", e);
        }
    });

    // Main loop: process wheel events
    for delta_y in rx {
        if is_mouse_in_taskbar() {
            let volume_up = delta_y > 0;
            if let Err(e) = send_volume_key(volume_up) {
                eprintln!("Failed to adjust volume: {}", e);
            }
        }
    }

    Ok(())
}
