use std::env;

use crate::proc::Seen;
use crate::report::add_unique;

pub fn detect_compositor(seen: &Seen) -> String {
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
        || seen.has_name("hyprland")
        || seen.has_text("hyprland")
    {
        "Hyprland".to_string()
    } else if seen.has_name("sway") {
        "Sway".to_string()
    } else if seen.has_name("niri") {
        "Niri".to_string()
    } else if seen.has_name("river") {
        "River".to_string()
    } else if seen.has_name("wayfire") {
        "Wayfire".to_string()
    } else if seen.has_name("labwc") {
        "Labwc".to_string()
    } else if seen.has_name("dwl") {
        "DWL".to_string()
    } else if seen.has_name("kwin_wayland") {
        "KDE Plasma".to_string()
    } else if seen.has_name("gnome-shell") {
        "GNOME Shell".to_string()
    } else if let Ok(xdg) = env::var("XDG_CURRENT_DESKTOP") {
        if xdg.trim().is_empty() {
            "Unknown Session".to_string()
        } else {
            xdg
        }
    } else if let Ok(session) = env::var("DESKTOP_SESSION") {
        if session.trim().is_empty() {
            "Unknown Session".to_string()
        } else {
            session
        }
    } else {
        "Unknown Session".to_string()
    }
}

pub fn detect_shells(seen: &Seen) -> Vec<String> {
    let mut out = Vec::new();

    // v5 is a native C++/OpenGL binary; check it before quickshell so the two
    // variants are mutually exclusive and labelled correctly.
    if let Some(v5) = detect_noctalia_v5(seen) {
        add_unique(&mut out, v5);
    } else if let Some(qs) = detect_quickshell(seen) {
        add_unique(&mut out, qs);
    }

    for (name, label) in [
        ("waybar", "Waybar"),
        ("hyprpanel", "HyprPanel"),
        ("ags", "AGS"),
        ("astal", "Astal"),
        ("eww", "Eww"),
        ("yambar", "Yambar"),
        ("ironbar", "Ironbar"),
        ("polybar", "Polybar"),
        ("conky", "Conky"),
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            add_unique(&mut out, label.to_string());
        }
    }

    out
}

/// Detect Noctalia Shell v5 - native C++/OpenGL ES rewrite, no Quickshell/Qt dependency.
/// The Meson build installs a single `noctalia` binary to /usr/local/bin/noctalia.
/// Config lives in $XDG_CONFIG_HOME/noctalia/ (TOML files), not in quickshell's config tree.
fn detect_noctalia_v5(seen: &Seen) -> Option<String> {
    if seen.has_name("noctalia") {
        return Some("Noctalia Shell v5".to_string());
    }
    None
}

fn detect_quickshell(seen: &Seen) -> Option<String> {
    let mut saw_qs =
        seen.has_name("qs") || seen.has_name("quickshell") || seen.has_text("quickshell");

    for cfg in &seen.quickshell_configs {
        saw_qs = true;
        let c = cfg.as_str();

        if c.contains("noctalia") {
            return Some("Noctalia Shell (Quickshell)".to_string());
        }
        if c == "ii"
            || c.contains("illogical")
            || c.contains("end-4")
            || c.contains("dots-hyprland")
        {
            return Some("end-4 / Illogical Impulse (Quickshell)".to_string());
        }
        if c.contains("caelestia") {
            return Some("Caelestia Shell (Quickshell)".to_string());
        }
        if c == "dms" || c.contains("dankmaterial") || c.contains("dank-material") {
            return Some("DankMaterialShell (Quickshell)".to_string());
        }
    }

    // Text-based noctalia detection only applies to v4 (Quickshell-based).
    // Guard against v5's `noctalia` binary showing up in has_text results.
    if !seen.has_name("noctalia") {
        if seen.has_text("noctalia-shell") || seen.has_text("noctalia") {
            return Some("Noctalia Shell (Quickshell)".to_string());
        }
    }

    if seen.has_text("caelestia-shell") || seen.has_text("caelestia") {
        return Some("Caelestia Shell (Quickshell)".to_string());
    }
    if seen.has_text("dankmaterial") || seen.has_text("dank-material") {
        return Some("DankMaterialShell (Quickshell)".to_string());
    }
    if seen.has_text("illogical") || seen.has_text("end-4") {
        return Some("end-4 / Illogical Impulse (Quickshell)".to_string());
    }

    if saw_qs {
        if let Some(cfg) = seen.quickshell_configs.first() {
            return Some(format!("Quickshell ({cfg})"));
        }
        return Some("Quickshell".to_string());
    }

    None
}

pub fn detect_notification(seen: &Seen) -> Option<String> {
    for (name, label) in [
        ("swaync", "swaync"),
        ("mako", "mako"),
        ("dunst", "dunst"),
        ("fnott", "fnott"),
        ("xfce4-notifyd", "xfce4-notifyd"),
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            return Some(label.to_string());
        }
    }
    None
}

pub fn detect_wallpaper(seen: &Seen) -> Option<String> {
    for (name, label) in [
        ("swww-daemon", "swww"),
        ("swww", "swww"),
        ("hyprpaper", "hyprpaper"),
        ("waypaper", "waypaper"),
        ("swaybg", "swaybg"),
        ("mpvpaper", "mpvpaper"),
        ("wpaperd", "wpaperd"),
        ("feh", "feh"),
        ("nitrogen", "nitrogen"),
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            return Some(label.to_string());
        }
    }
    None
}

pub fn detect_locks(seen: &Seen) -> Vec<String> {
    let mut out = Vec::new();
    for (name, label) in [
        ("hypridle", "hypridle"),
        ("hyprlock", "hyprlock"),
        ("swayidle", "swayidle"),
        ("swaylock", "swaylock"),
        ("gtklock", "gtklock"),
        ("waylock", "waylock"),
        ("xss-lock", "xss-lock"),
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            add_unique(&mut out, label.to_string());
        }
    }
    out
}

pub fn detect_launchers(seen: &Seen) -> Vec<String> {
    let mut out = Vec::new();
    for name in [
        "walker", "rofi", "wofi", "fuzzel", "anyrun", "bemenu", "tofi", "dmenu",
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            add_unique(&mut out, name.to_string());
        }
    }
    out
}

pub fn detect_portals(seen: &Seen) -> Vec<String> {
    let mut out = Vec::new();
    for (name, label) in [
        ("xdg-desktop-portal-hyprland", "portal-hyprland"),
        ("xdg-desktop-portal-wlr", "portal-wlr"),
        ("xdg-desktop-portal-gtk", "portal-gtk"),
        ("xdg-desktop-portal-kde", "portal-kde"),
        ("xdg-desktop-portal-gnome", "portal-gnome"),
    ] {
        if seen.has_name(name) || seen.has_text(name) {
            add_unique(&mut out, label.to_string());
        }
    }
    out
}
