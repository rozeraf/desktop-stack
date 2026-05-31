use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Default)]
struct Options {
    no_cache: bool,
    debug: bool,
    full: bool,
    ttl: u64,
    sep: String,
}

#[derive(Debug, Clone)]
struct ProcInfo {
    comm: String,
    args: Vec<String>,
    joined: String,
}

#[derive(Debug, Default)]
struct Seen {
    process_names: HashSet<String>,
    text: String,
    quickshell_configs: Vec<String>,
}

fn main() {
    let opts = parse_options();

    if !opts.no_cache && !opts.debug && !opts.full {
        if let Some(cached) = read_cache(opts.ttl) {
            print!("{cached}");
            return;
        }
    }

    let uid = current_uid().unwrap_or_else(|| fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0));
    let procs = read_processes(uid).unwrap_or_default();
    let seen = Seen::from_processes(&procs);
    let report = build_report(&seen, &opts);

    if opts.debug {
        println!("uid: {uid}");
        println!("processes read: {}", procs.len());
        println!("quickshell configs: {:?}", seen.quickshell_configs);
        println!();
        println!("{report}");
        return;
    }

    println!("{report}");

    if !opts.no_cache && !opts.full {
        let _ = write_cache(&(report + "\n"));
    }
}

impl Seen {
    fn from_processes(procs: &[ProcInfo]) -> Self {
        let mut process_names = HashSet::new();
        let mut text = String::with_capacity(procs.len() * 48);
        let mut quickshell_configs = Vec::new();

        for p in procs {
            process_names.insert(p.comm.clone());
            text.push_str(&p.comm);
            text.push('\n');
            text.push_str(&p.joined);
            text.push('\n');

            if is_quickshell_process(p) {
                if let Some(cfg) = quickshell_config(p) {
                    quickshell_configs.push(cfg);
                }
            }
        }

        Self {
            process_names,
            text,
            quickshell_configs,
        }
    }

    fn has_name(&self, name: &str) -> bool {
        self.process_names.contains(&name.to_ascii_lowercase())
    }

    fn has_text(&self, needle: &str) -> bool {
        self.text.contains(&needle.to_ascii_lowercase())
    }
}

fn parse_options() -> Options {
    let mut opts = Options {
        ttl: env::var("DESKTOP_STACK_CACHE_TTL")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(15),
        sep: env::var("DESKTOP_STACK_SEPARATOR").unwrap_or_else(|_| " · ".to_string()),
        ..Default::default()
    };

    let mut args = env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-cache" => opts.no_cache = true,
            "--debug" => opts.debug = true,
            "--full" => opts.full = true,
            "--ttl" => {
                if let Some(v) = args.next() {
                    opts.ttl = v.parse::<u64>().unwrap_or(opts.ttl);
                }
            }
            "--separator" | "--sep" => {
                if let Some(v) = args.next() {
                    opts.sep = v;
                }
            }
            _ if arg.starts_with("--ttl=") => {
                opts.ttl = arg[6..].parse::<u64>().unwrap_or(opts.ttl);
            }
            _ if arg.starts_with("--separator=") => {
                opts.sep = arg[12..].to_string();
            }
            _ if arg.starts_with("--sep=") => {
                opts.sep = arg[6..].to_string();
            }
            _ => {}
        }
    }

    opts
}

fn current_uid() -> Option<u32> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().next()?.parse::<u32>().ok();
        }
    }
    None
}

fn read_processes(uid: u32) -> io::Result<Vec<ProcInfo>> {
    let mut out = Vec::new();

    for entry in fs::read_dir("/proc")? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        if parse_pid(&name).is_none() {
            continue;
        }

        // On Linux, /proc/<pid> is owned by the process owner.
        let Ok(meta) = entry.metadata() else { continue };
        if meta.uid() != uid {
            continue;
        }

        let base = entry.path();
        let comm = read_comm(&base).unwrap_or_default();
        let args = read_cmdline(&base).unwrap_or_default();

        if comm.is_empty() && args.is_empty() {
            continue;
        }

        let joined = if args.is_empty() {
            comm.clone()
        } else {
            args.join(" ")
        };

        out.push(ProcInfo { comm, args, joined });
    }

    Ok(out)
}

fn parse_pid(s: &OsStr) -> Option<u32> {
    let s = s.to_string_lossy();
    if s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse::<u32>().ok()
    } else {
        None
    }
}

fn read_comm(base: &Path) -> io::Result<String> {
    let raw = fs::read_to_string(base.join("comm"))?;
    Ok(raw.trim().to_ascii_lowercase())
}

fn read_cmdline(base: &Path) -> io::Result<Vec<String>> {
    let raw = fs::read(base.join("cmdline"))?;
    if raw.is_empty() {
        return Ok(Vec::new());
    }

    let args = raw
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_ascii_lowercase())
        .collect();

    Ok(args)
}

fn basename(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}

fn is_quickshell_process(p: &ProcInfo) -> bool {
    if matches!(
        p.comm.as_str(),
        "qs" | "quickshell" | "caelestia-shell" | "noctalia-shell"
    ) {
        return true;
    }

    if let Some(first) = p.args.first() {
        let b = basename(first);
        if matches!(b, "qs" | "quickshell" | "caelestia-shell" | "noctalia-shell") {
            return true;
        }
    }

    p.joined.contains("quickshell")
        || p.joined.contains("noctalia-shell")
        || p.joined.contains("caelestia-shell")
}

fn quickshell_config(p: &ProcInfo) -> Option<String> {
    for window in p.args.windows(2) {
        if window[0] == "-c" || window[0] == "--config" {
            return Some(window[1].clone());
        }
    }

    for arg in &p.args {
        if let Some(v) = arg.strip_prefix("--config=") {
            return Some(v.to_string());
        }
    }

    if p.joined.contains("noctalia-shell") || p.joined.contains("noctalia") {
        return Some("noctalia-shell".to_string());
    }

    if p.joined.contains("caelestia-shell") || p.joined.contains("caelestia") {
        return Some("caelestia".to_string());
    }

    None
}

fn build_report(seen: &Seen, opts: &Options) -> String {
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
        if shells.is_empty() {
            "none".to_string()
        } else {
            shells.join(", ")
        },
        notification,
        wallpaper,
        if locks.is_empty() {
            "none".to_string()
        } else {
            locks.join(", ")
        },
        if launchers.is_empty() {
            "none".to_string()
        } else {
            launchers.join(", ")
        },
        if portals.is_empty() {
            "none".to_string()
        } else {
            portals.join(", ")
        },
    )
}

fn add_unique(parts: &mut Vec<String>, item: String) {
    if !item.is_empty() && !parts.iter().any(|p| p == &item) {
        parts.push(item);
    }
}

fn detect_compositor(seen: &Seen) -> String {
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

fn detect_shells(seen: &Seen) -> Vec<String> {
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
    let mut saw_qs = seen.has_name("qs") || seen.has_name("quickshell") || seen.has_text("quickshell");

    for cfg in &seen.quickshell_configs {
        saw_qs = true;
        let c = cfg.as_str();

        if c.contains("noctalia") {
            return Some("Noctalia Shell (Quickshell)".to_string());
        }

        if c == "ii" || c.contains("illogical") || c.contains("end-4") || c.contains("dots-hyprland") {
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
    let v5_running = seen.has_name("noctalia");

    if !v5_running {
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

fn detect_notification(seen: &Seen) -> Option<String> {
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

fn detect_wallpaper(seen: &Seen) -> Option<String> {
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

fn detect_locks(seen: &Seen) -> Vec<String> {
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

fn detect_launchers(seen: &Seen) -> Vec<String> {
    let mut out = Vec::new();
    for name in ["walker", "rofi", "wofi", "fuzzel", "anyrun", "bemenu", "tofi", "dmenu"] {
        if seen.has_name(name) || seen.has_text(name) {
            add_unique(&mut out, name.to_string());
        }
    }
    out
}

fn detect_portals(seen: &Seen) -> Vec<String> {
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

fn cache_path() -> Option<PathBuf> {
    if let Ok(path) = env::var("DESKTOP_STACK_CACHE_FILE") {
        if !path.is_empty() {
            return Some(PathBuf::from(path));
        }
    }

    let base = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;

    Some(base.join("desktop-stack-rs"))
}

fn read_cache(ttl: u64) -> Option<String> {
    if ttl == 0 {
        return None;
    }

    let path = cache_path()?;
    let meta = fs::metadata(&path).ok()?;
    let modified = meta.modified().ok()?;
    if modified.elapsed().ok()? > Duration::from_secs(ttl) {
        return None;
    }

    fs::read_to_string(path).ok()
}

fn write_cache(data: &str) -> io::Result<()> {
    let Some(path) = cache_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}
