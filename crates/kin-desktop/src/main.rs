#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
//! `kin` — Native desktop launcher for **`kin.8b.is`**.
//! Spawns local `kin-server` on `127.0.0.1:8818` and opens the OS browser / app window.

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

fn main() -> ExitCode {
    let bind = env::var("KIN_BIND").unwrap_or_else(|_| "127.0.0.1:8818".to_string());
    let addr: SocketAddr = match bind.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("kin: invalid KIN_BIND `{bind}` (expected ip:port): {e}");
            return ExitCode::from(2);
        }
    };
    let url = browser_url_for_bind(addr);
    let probe_addr = if addr.ip().is_unspecified() {
        SocketAddr::from(([127, 0, 0, 1], addr.port()))
    } else {
        addr
    };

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

    // Wait up to 2s for local TCP readiness
    for _ in 0..40 {
        if TcpStream::connect(probe_addr).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    if env::var("KIN_NO_OPEN").is_err() {
        open_url(&url);
    }
    println!(
        "kin.8b.is desktop running at {url} ({} unified HF models, 0 B cloud)",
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
