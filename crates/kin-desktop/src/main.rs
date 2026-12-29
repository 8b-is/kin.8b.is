#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
//! `kin` — Native desktop launcher for **`kin.8b.is`**.
//! Reuses an existing local `kin-server` if already running, or spawns one on `127.0.0.1:8818`
//! and opens the OS browser to `/`, `/#studio`, or `/mandala`. Zero external crates.

use std::env;
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::Duration;

fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

fn browser_url_for_bind(addr: SocketAddr) -> String {
    if addr.ip().is_unspecified() {
        format!("http://127.0.0.1:{}", addr.port())
    } else if addr.is_ipv6() {
        format!("http://[{}]:{}", addr.ip(), addr.port())
    } else {
        format!("http://{addr}")
    }
}

fn print_help() {
    println!(
        "kin v{} — 8b.is Sovereign Local Companion Desktop Launcher\n\
         Usage: kin [OPTIONS]\n\
         \n\
         Options:\n\
           --studio       Open directly to the Weight-Space-Time Demo Studio (/#studio)\n\
           --mandala      Open directly to the ENTHEA / M4ND4L0R4 visualizer (/mandala)\n\
           --port PORT    Bind port on 127.0.0.1 (default: 8818, or KIN_BIND env)\n\
           --no-open      Start server without opening a browser window\n\
           --version      Print version and exit\n\
           -h, --help     Show this help",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> ExitCode {
    let mut bind = env::var("KIN_BIND").unwrap_or_else(|_| "127.0.0.1:8818".to_string());
    let mut route = "";
    let mut no_open = env::var("KIN_NO_OPEN").is_ok();

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--studio" => route = "/#studio",
            "--mandala" => route = "/mandala",
            "--no-open" => no_open = true,
            "--port" => {
                if let Some(p) = args.next() {
                    if p.parse::<u16>().is_ok() {
                        bind = format!("127.0.0.1:{p}");
                    } else {
                        eprintln!("kin: invalid --port '{p}'");
                        return ExitCode::from(2);
                    }
                } else {
                    eprintln!("kin: --port requires a value");
                    return ExitCode::from(2);
                }
            }
            "--version" | "-V" => {
                println!("kin {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("kin: unknown option '{other}' (try --help)");
                return ExitCode::from(2);
            }
        }
    }

    let addr: SocketAddr = match bind.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("kin: invalid KIN_BIND `{bind}` (expected ip:port): {e}");
            return ExitCode::from(2);
        }
    };
    let url = format!("{}{route}", browser_url_for_bind(addr));
    let probe_addr = if addr.ip().is_unspecified() {
        SocketAddr::from(([127, 0, 0, 1], addr.port()))
    } else {
        addr
    };

    // If kin-server is already live on `probe_addr`, reuse it cleanly instead of failing with AddrInUse
    if TcpStream::connect(probe_addr).is_ok() {
        if !no_open {
            open_url(&url);
        }
        println!(
            "kin.8b.is already running at {url} ({} unified HF models, 0 B cloud)",
            kin_core::TOTAL_UNIFIED_HF_REPOS
        );
        return ExitCode::SUCCESS;
    }

    // Locate sibling `kin-server` binary next to `kin`, falling back to PATH
    let server_bin = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("kin-server")))
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "kin-server".to_string());

    let mut child = match Command::new(&server_bin)
        .env("KIN_BIND", &bind)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kin: failed to launch {server_bin}: {e}");
            return ExitCode::from(1);
        }
    };

    for _ in 0..40 {
        if TcpStream::connect(probe_addr).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    if !no_open {
        open_url(&url);
    }
    println!(
        "kin.8b.is desktop v{} running at {url} ({} unified HF models, 0 B cloud)",
        env!("CARGO_PKG_VERSION"),
        kin_core::TOTAL_UNIFIED_HF_REPOS
    );

    match child.wait() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        _ => ExitCode::from(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_url_maps_unspecified_to_loopback() {
        let a: SocketAddr = "0.0.0.0:8818".parse().unwrap();
        assert_eq!(browser_url_for_bind(a), "http://127.0.0.1:8818");
        let b: SocketAddr = "[::1]:8818".parse().unwrap();
        assert_eq!(browser_url_for_bind(b), "http://[::1]:8818");
    }
}
