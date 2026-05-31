mod cache;
mod detect;
mod proc;
mod report;

use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;

#[derive(Debug, Default)]
pub struct Options {
    pub no_cache: bool,
    pub debug: bool,
    pub full: bool,
    pub ttl: u64,
    pub sep: String,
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

fn main() {
    let opts = parse_options();

    if !opts.no_cache && !opts.debug && !opts.full {
        if let Some(cached) = cache::read_cache(opts.ttl) {
            print!("{cached}");
            return;
        }
    }

    let uid = proc::current_uid()
        .unwrap_or_else(|| fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0));
    let procs = proc::read_processes(uid).unwrap_or_default();
    let seen = proc::Seen::from_processes(&procs);
    let result = report::build_report(&seen, &opts);

    if opts.debug {
        println!("uid: {uid}");
        println!("processes read: {}", procs.len());
        println!("quickshell configs: {:?}", seen.quickshell_configs);
        println!();
        println!("{result}");
        return;
    }

    println!("{result}");

    if !opts.no_cache && !opts.full {
        let _ = cache::write_cache(&(result + "\n"));
    }
}
