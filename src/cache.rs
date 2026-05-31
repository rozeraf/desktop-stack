use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

pub fn read_cache(ttl: u64) -> Option<String> {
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

pub fn write_cache(data: &str) -> io::Result<()> {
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
