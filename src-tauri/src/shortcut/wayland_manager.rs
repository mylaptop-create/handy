//! Wayland-specific shortcut registration manager.
//!
//! This module handles the registration of custom shortcuts in Wayland compositors
//! (GNOME, Hyprland) that trigger Handy via D-Bus.
//!
//! This bypasses Wayland's security restrictions on global key listeners by
//! moving the detection to the compositor and using D-Bus for communication.

use log::{info, warn, error};
use std::process::Command;
use tauri::{AppHandle, Manager};
use crate::settings::{get_settings, ShortcutBinding};

pub struct WaylandShortcutManager;

impl WaylandShortcutManager {
    /// Registers the main transcription shortcut in the current environment.
    pub fn register_main_shortcut(app: &AppHandle) -> Result<(), String> {
        let settings = get_settings(app);
        let binding = settings.bindings.get("transcribe")
            .cloned()
            .ok_or("Main transcription binding not found in settings")?;

        if is_gnome() {
            Self::register_gnome_shortcut(app, &binding)?;
        } else if is_hyprland() {
            Self::register_hyprland_shortcut(app, &binding)?;
        } else {
            info!("Current compositor not supported for native Wayland shortcuts (GNOME/Hyprland only)");
        }

        Ok(())
    }

    /// Unregisters the main transcription shortcut.
    pub fn unregister_main_shortcut(app: &AppHandle) -> Result<(), String> {
        if is_gnome() {
            Self::unregister_gnome_shortcut()?;
        } else if is_hyprland() {
            Self::unregister_hyprland_shortcut()?;
        }
        Ok(())
    }

    fn register_gnome_shortcut(app: &AppHandle, binding: &ShortcutBinding) -> Result<(), String> {
        info!("Registering GNOME shortcut: {}", binding.current_binding);

        // GNOME custom shortcuts are handled via gsettings
        // We set a custom keybinding that executes a dbus-send command
        let cmd = "dbus-send --type=method_call --dest=com.handy.App /com/handy/App com.handy.App.Toggle";

        // Note: This is a simplified version. In a real GNOME environment,
        // you often need to create a custom shortcut entry in the
        // org.gnome.settings-daemon.plugins.keyboard list.

        let status = Command::new("gsettings")
            .args([
                "set",
                "org.gnome.desktop.wm.keybindings",
                "custom-shortcut-handy",
                &format!("['{}']", binding.current_binding)
            ])
            .status()
            .map_err(|e| format!("Failed to execute gsettings: {}", e))?;

        if !status.success() {
            return Err("gsettings failed to register shortcut".into());
        }

        Ok(())
    }

    fn unregister_gnome_shortcut() -> Result<(), String> {
        Command::new("gsettings")
            .args(["reset", "org.gnome.desktop.wm.keybindings", "custom-shortcut-handy"])
            .status()
            .map_err(|e| format!("Failed to execute gsettings reset: {}", e))?;
        Ok(())
    }

    fn register_hyprland_shortcut(app: &AppHandle, binding: &ShortcutBinding) -> Result<(), String> {
        info!("Registering Hyprland shortcut: {}", binding.current_binding);

        // Hyprland allows runtime binding via hyprctl
        let cmd = format!("bind = {}, exec, dbus-send --type=method_call --dest=com.handy.App /com/handy/App com.handy.App.Toggle", binding.current_binding);

        let status = Command::new("hyprctl")
            .args(["keyword", &cmd])
            .status()
            .map_err(|e| format!("Failed to execute hyprctl: {}", e))?;

        if !status.success() {
            return Err("hyprctl failed to register shortcut".into());
        }

        Ok(())
    }

    fn unregister_hyprland_shortcut() -> Result<(), String> {
        // Hyprland doesn't have a simple "unregister" for runtime keywords
        // other than reloading the config or unbinding explicitly.
        let _ = Command::new("hyprctl")
            .args(["keyword", "unbind = , exec, dbus-send --type=method_call --dest=com.handy.App /com/handy/App com.handy.App.Toggle"])
            .status();
        Ok(())
    }
}

fn is_gnome() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").map(|v| v.contains("GNOME")).unwrap_or(false)
}

fn is_hyprland() -> bool {
    std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok()
}
