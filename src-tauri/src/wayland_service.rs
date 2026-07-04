//! Wayland D-Bus service for Handy.
//!
//! This service allows external triggers (like compositor-level shortcuts)
//! to invoke transcription and other actions in Handy without needing
//! global key listeners.

use zbus::dbus_interface;
use tauri::AppHandle;
use crate::signal_handle;
use log::info;

#[derive(zbus::dbus_interface)]
pub struct HandyDbusService {
    app_handle: tauri::AppHandle,
}

impl HandyDbusService {
    pub fn new(app_handle: tauri::AppHandle) -> Self {
        Self { app_handle }
    }

    /// Registers the D-Bus service on the session bus.
    pub async fn run(&self) -> zbus::Result<()> {
        let conn = zbus::Connection::session().await?;

        // Export the interface. zbus handles the interface name based on the
        // struct name or the attribute.
        zbus::wire::export_interface(&conn, self).await?;

        info!("Handy D-Bus service registered on com.handy.App");

        // Keep the service alive indefinitely
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        }
    }
}

impl HandyDbusService {
    // The macro generates the actual method implementations.
    // We define the logic here.

    async fn toggle(&self) {
        info!("D-Bus trigger: Toggle transcription");
        signal_handle::send_transcription_input(&self.app_handle, "transcribe", "D-Bus");
    }

    async fn toggle_post_process(&self) {
        info!("D-Bus trigger: Toggle transcription with post-processing");
        signal_handle::send_transcription_input(&self.app_handle, "transcribe_with_post_process", "D-Bus");
    }
}
