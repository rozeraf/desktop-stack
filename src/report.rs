use crate::detect::{
    detect_compositor, detect_launchers, detect_locks, detect_notification, detect_portals,
    detect_shells, detect_wallpaper,
};
use crate::proc::Seen;
use crate::Options;

pub fn add_unique(parts: &mut Vec<String>, item: String) {
    if !item.is_empty() && !parts.iter().any(|p| p == &item) {
        parts.push(item);
    }
}

pub fn build_report(seen: &Seen, opts: &Options) -> String {
    if opts.full {
        return build_full_report(seen);
    }

    let mut parts: Vec<String> = Vec::new();

    add_unique(&mut parts, detect_compositor(seen));

    for shell in detect_shells(seen) {
        add_unique(&mut parts, shell);
    }

    if parts.len() == 1 {
        add_unique(&mut parts, "no shell/bar".to_string());
    }

    if let Some(n) = detect_notification(seen) {
        add_unique(&mut parts, n);
    }

    if let Some(w) = detect_wallpaper(seen) {
        add_unique(&mut parts, w);
    }

    let locks = detect_locks(seen);
    if !locks.is_empty() {
        add_unique(&mut parts, locks.join("/"));
    }

    parts.join(&opts.sep)
}

fn build_full_report(seen: &Seen) -> String {
    let shells = detect_shells(seen);
    let notification = detect_notification(seen).unwrap_or_else(|| "none".to_string());
    let wallpaper = detect_wallpaper(seen).unwrap_or_else(|| "none".to_string());
    let locks = detect_locks(seen);
    let launchers = detect_launchers(seen);
    let portals = detect_portals(seen);

    format!(
        "Compositor: {}\nUI shell/bar: {}\nNotifications: {}\nWallpaper: {}\nIdle/Lock: {}\nLauncher: {}\nPortal: {}",
        detect_compositor(seen),
        if shells.is_empty() { "none".to_string() } else { shells.join(", ") },
        notification,
        wallpaper,
        if locks.is_empty() { "none".to_string() } else { locks.join(", ") },
        if launchers.is_empty() { "none".to_string() } else { launchers.join(", ") },
        if portals.is_empty() { "none".to_string() } else { portals.join(", ") },
    )
}
