use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path};

#[derive(Debug, Clone)]
pub struct ProcInfo {
    pub comm: String,
    pub args: Vec<String>,
    pub joined: String,
}

#[derive(Debug, Default)]
pub struct Seen {
    pub process_names: HashSet<String>,
    pub text: String,
    pub quickshell_configs: Vec<String>,
}

impl Seen {
    pub fn from_processes(procs: &[ProcInfo]) -> Self {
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

        Self { process_names, text, quickshell_configs }
    }

    pub fn has_name(&self, name: &str) -> bool {
        self.process_names.contains(&name.to_ascii_lowercase())
    }

    pub fn has_text(&self, needle: &str) -> bool {
        self.text.contains(&needle.to_ascii_lowercase())
    }
}

pub fn current_uid() -> Option<u32> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().next()?.parse::<u32>().ok();
        }
    }
    None
}

pub fn read_processes(uid: u32) -> io::Result<Vec<ProcInfo>> {
    let mut out = Vec::new();

    for entry in fs::read_dir("/proc")? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        if parse_pid(&name).is_none() {
            continue;
        }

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
