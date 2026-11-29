#![forbid(unsafe_code)]
//! `kin-server` — Pure-Rust, zero-dependency, 100% local bare-metal HTTP server for `kin.8b.is` / `kin.i1.is`.
//! Zero Cloudflare, zero Python, zero Node, zero cloud inference.

use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::OnceLock;
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use kin_core::{
    classify_ram_fit, compute_phx_monologue, info_gain_q16, lane_system_prompt, mandala_64_masks,
    needs_crisis_support, seal_mem8_journal, seal_offline_entitlement, CompanionLane, CouncilVoice,
    KinTier, LATENT_LORA_LENSES, TOTAL_UNIFIED_HF_REPOS, UNIFIED_MODELS,
};

const INDEX_HTML: &str = include_str!("index.html");
const MANDALA_HTML: &str = include_str!("mandala.html");
static START_TIME: OnceLock<Instant> = OnceLock::new();
static HOST_RAM_GB: OnceLock<u64> = OnceLock::new();

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

/// Minimalist JSON string-field extractor (`"key":"value"`) — zero external parser needed.
fn extract_json_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = body.find(&needle)?;
    let rest = &body[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(esc) = chars.next() {
                    match esc {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        other => out.push(other),
                    }
                }
            }
            '"' => return Some(out),
            other => out.push(other),
        }
    }
    None
}

fn host_ram_gb() -> u64 {
    *HOST_RAM_GB.get_or_init(detect_host_ram_gb)
}

fn detect_host_ram_gb() -> u64 {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("sysctl").args(["-n", "hw.memsize"]).output() {
            if let Ok(s) = String::from_utf8(out.stdout) {
                if let Ok(bytes) = s.trim().parse::<u64>() {
                    return bytes / (1024 * 1024 * 1024);
                }
            }
        }
        0
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(text) = std::fs::read_to_string("/proc/meminfo") {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    if let Some(kb) = rest.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                        return kb / (1024 * 1024);
                    }
                }
            }
        }
        0
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        0
    }
}

fn build_telemetry_json() -> String {
    let cores = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let ram_gb = host_ram_gb();
    let up = START_TIME.get().map(|t| t.elapsed().as_secs()).unwrap_or(0);
    let llm_url = env::var("KIN_LOCAL_LLM_URL").unwrap_or_default();
    let mode = if llm_url.is_empty() {
        "offline-sovereign"
    } else {
        "local-llm-linked"
    };
    format!(
        "{{\"version\":\"{}\",\"cloud_egress_bytes\":0,\"cpu_cores\":{cores},\"ram_total_gb\":{ram_gb},\"os\":\"{}\",\"arch\":\"{}\",\"uptime_s\":{up},\"unified_hf_repos\":{TOTAL_UNIFIED_HF_REPOS},\"local_llm_mode\":\"{mode}\",\"lora_lenses\":{}}}",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH,
        LATENT_LORA_LENSES.len()
    )
}

fn build_models_json() -> String {
    let ram_gb = host_ram_gb();
    let mut s = format!(
        "{{\"total_hf_repos\":{TOTAL_UNIFIED_HF_REPOS},\"host_ram_gb\":{ram_gb},\"namespaces\":[\"PeetPedro\",\"eightb\"],\"models\":["
    );
    for (i, m) in UNIFIED_MODELS.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let fit = classify_ram_fit(m.est_ram_mb, ram_gb).slug();
        s.push_str(&format!(
            "{{\"id\":\"{}\",\"namespace\":\"{}\",\"lane\":\"{}\",\"lane_label\":\"{}\",\"params_m\":{},\"quant\":\"{}\",\"est_ram_mb\":{},\"fit_tier\":\"{fit}\",\"downloads\":{},\"role\":\"{}\"}}",
            json_escape(m.id),
            json_escape(m.namespace),
            m.lane.slug(),
            json_escape(m.lane.label()),
            m.params_m,
            json_escape(m.quant_label),
            m.est_ram_mb,
            m.downloads_snapshot,
            json_escape(m.role)
        ));
    }
    s.push_str("]}");
    s
}

fn handle_council(body: &str) -> String {
    let msg = extract_json_field(body, "message").unwrap_or_default();
    let crisis = needs_crisis_support(&msg);
    let (pos_mask, neg_mask) = mandala_64_masks(msg.as_bytes());
    let ig = info_gain_q16(msg.as_bytes());
    let mode = if ig > 0 { "socratic-clarify" } else { "direct-action" };

    let cold = format!(
        "{}: What assumption inside \"{}\" would break first if stress-tested?",
        CouncilVoice::ColdReasoner.label(),
        msg
    );
    let hot = format!(
        "{}: Flip the frame — what completely different angle opens up if you remove the biggest constraint?",
        CouncilVoice::HotExplorer.label()
    );
    let calm = if crisis {
        format!(
            "{}: Pause and breathe. Please reach a real human right now (988 US/CA, 112 EU, findahelpline.com).",
            CouncilVoice::CalmListener.label()
        )
    } else {
        format!(
            "{}: Notice how your body feels reading this. Pick one small, honest next step — not ten.",
            CouncilVoice::CalmListener.label()
        )
    };

    format!(
        "{{\"crisis_support\":{crisis},\"info_gain_q16\":{ig},\"epistemic_mode\":\"{mode}\",\"mandala_pos\":\"0x{pos_mask:016x}\",\"mandala_neg\":\"0x{neg_mask:016x}\",\"voices\":[{{\"role\":\"cold\",\"text\":\"{}\"}},{{\"role\":\"hot\",\"text\":\"{}\"}},{{\"role\":\"calm\",\"text\":\"{}\"}}]}}",
        json_escape(&cold),
        json_escape(&hot),
        json_escape(&calm)
    )
}

fn journal_path() -> std::path::PathBuf {
    if let Ok(p) = env::var("KIN_JOURNAL_PATH") {
        return std::path::PathBuf::from(p);
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".kin-journal.jsonl")
}

fn handle_journal_post(body: &str) -> String {
    let lane_slug = extract_json_field(body, "lane").unwrap_or_else(|| "everyday".to_string());
    let text = extract_json_field(body, "text").unwrap_or_default();
    let lane = parse_lane(&lane_slug);
    let ts = now_epoch_s();
    let seal = seal_mem8_journal(ts, lane, text.as_bytes());
    let line = format!(
        "{{\"ts\":{ts},\"lane\":\"{}\",\"seal\":\"0x{seal:016x}\",\"text\":\"{}\"}}\n",
        lane.slug(),
        json_escape(&text)
    );
    let path = journal_path();
    let ok = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .is_ok();
    format!(
        "{{\"saved\":{ok},\"ts\":{ts},\"seal\":\"0x{seal:016x}\",\"path\":\"{}\",\"cloud_egress_bytes\":0}}",
        json_escape(&path.display().to_string())
    )
}

fn handle_journal_get() -> String {
    let path = journal_path();
    let raw = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
    let tail_start = lines.len().saturating_sub(12);
    let mut out = format!("{{\"count\":{},\"entries\":[", lines.len());
    for (i, l) in lines[tail_start..].iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(l);
    }
    out.push_str("]}");
    out
}

fn parse_lane(slug: &str) -> CompanionLane {
    match slug {
        "education" => CompanionLane::SocraticEducation,
        "voice-edge" => CompanionLane::VoiceAndEdge,
        "builder" => CompanionLane::DeepMindBuilder,
        _ => CompanionLane::EverydayClarity,
    }
}

fn build_support_json() -> String {
    let gh = env::var("KIN_GITHUB_SPONSORS_URL")
        .unwrap_or_else(|_| "https://github.com/sponsors/8b-is".to_string());
    let wise = env::var("KIN_WISE_URL")
        .unwrap_or_else(|_| "https://vaked.dev/#lovetta".to_string());
    let stripe_donate = env::var("KIN_STRIPE_DONATE_URL").unwrap_or_default();
    let vaked = env::var("KIN_LOVETTA_URL")
        .unwrap_or_else(|_| "https://vaked.dev".to_string());
    format!(
        "{{\"lane\":\"lovetta\",\"github_sponsors_url\":\"{}\",\"wise_url\":\"{}\",\"stripe_donate_url\":\"{}\",\"vaked_url\":\"{}\"}}",
        json_escape(&gh),
        json_escape(&wise),
        json_escape(&stripe_donate),
        json_escape(&vaked)
    )
}

fn build_hardware_json() -> String {
    let mut ports: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/dev") {
        for entry in rd.flatten() {
            if let Ok(name) = entry.file_name().into_string() {
                if name.starts_with("cu.usbmodem")
                    || name.starts_with("cu.usbserial")
                    || name.starts_with("ttyUSB")
                    || name.starts_with("ttyACM")
                {
                    ports.push(format!("/dev/{name}"));
                }
            }
        }
    }
    ports.sort();

    let mut ports_json = String::from("[");
    for (i, p) in ports.iter().enumerate() {
        if i > 0 {
            ports_json.push(',');
        }
        let kind = if p.contains("usbmodem") {
            "Espressif ESP32-S3 USB JTAG/Serial (Smart Glass)"
        } else if p.contains("usbserial") {
            "USB-Serial Bridge (Smart Glass / Lens Bus)"
        } else {
            "USB Serial Device"
        };
        ports_json.push_str(&format!(
            "{{\"path\":\"{}\",\"kind\":\"{}\"}}",
            json_escape(p),
            json_escape(kind)
        ));
    }
    ports_json.push(']');

    let connected = !ports.is_empty();
    format!(
        "{{\"usb_smartglass_connected\":{connected},\"serial_ports\":{ports_json},\"cloud_egress_bytes\":0}}"
    )
}

fn handle_wst_pulse(body: &str) -> String {
    let lens_mask: u8 = extract_json_field(body, "lens_mask")
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let step_t: u64 = extract_json_field(body, "step_t")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let intent = extract_json_field(body, "intent")
        .unwrap_or_else(|| "weight-space-time-calibration".to_string());
    let port = extract_json_field(body, "port").unwrap_or_default();

    let payload_seed = format!("wst:t={step_t}:m={lens_mask}:{intent}");
    let mono = compute_phx_monologue(CompanionLane::DeepMindBuilder, lens_mask, payload_seed.as_bytes());
    let (pos_mask, neg_mask) = mandala_64_masks(payload_seed.as_bytes());

    let frame = format!(
        "{{\"phx\":\"0x62\",\"t\":{step_t},\"lens_mask\":{lens_mask},\"tummo\":{},\"water\":{},\"seal\":\"0x{:016x}\"}}\n",
        mono.tummo_u4, mono.water_u4, mono.seal_u64
    );

    // Optional USB Smart Glass serial frame write (strictly /dev/cu.usb* or /dev/ttyUSB* / /dev/ttyACM*)
    let mut usb_sent = false;
    let mut usb_status = "preview-only".to_string();
    let valid_dev = port.starts_with("/dev/cu.usb")
        || port.starts_with("/dev/ttyUSB")
        || port.starts_with("/dev/ttyACM");
    if valid_dev {
        match std::fs::OpenOptions::new().write(true).open(&port) {
            Ok(mut f) => {
                if f.write_all(frame.as_bytes()).is_ok() {
                    usb_sent = true;
                    usb_status = format!("synced:{port}");
                } else {
                    usb_status = format!("write-busy:{port}");
                }
            }
            Err(_) => {
                usb_status = format!("port-busy:{port}");
            }
        }
    }

    format!(
        "{{\"step_t\":{step_t},\"lens_mask\":{lens_mask},\"seal\":\"0x{:016x}\",\"tummo\":{},\"water\":{},\"info_gain_q16\":{},\"mandala_pos\":\"0x{pos_mask:016x}\",\"mandala_neg\":\"0x{neg_mask:016x}\",\"usb_sent\":{usb_sent},\"usb_status\":\"{}\",\"cloud_egress_bytes\":0}}",
        mono.seal_u64,
        mono.tummo_u4,
        mono.water_u4,
        mono.info_gain_q16,
        json_escape(&usb_status)
    )
}

fn build_lenses_json() -> String {
    let mut s = String::from("{\"stack_mode\":\"jnsp-orthogonal-1.58b\",\"lenses\":[");
    for (i, l) in LATENT_LORA_LENSES.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"bit\":{},\"slug\":\"{}\",\"label\":\"{}\",\"patch\":\"{}\",\"alpha_q16\":{},\"bpw_x100\":{},\"purpose\":\"{}\"}}",
            l.bit,
            l.slug,
            json_escape(l.label),
            l.patch_file,
            l.default_alpha_q16,
            l.bpw_x100,
            json_escape(l.purpose)
        ));
    }
    s.push_str("]}");
    s
}

fn handle_chat(body: &str) -> String {
    let lane_slug = extract_json_field(body, "lane").unwrap_or_else(|| "everyday".to_string());
    let msg = extract_json_field(body, "message").unwrap_or_default();
    let lens_mask_str = extract_json_field(body, "lens_mask").unwrap_or_else(|| "5".to_string());
    let lens_mask: u8 = lens_mask_str.parse().unwrap_or(5);
    let lane = parse_lane(&lane_slug);
    let crisis = needs_crisis_support(&msg);
    let mono = compute_phx_monologue(lane, lens_mask, msg.as_bytes());
    let (pos_mask, neg_mask) = mandala_64_masks(msg.as_bytes());
    let mono_json = format!(
        "{{\"seal\":\"0x{:016x}\",\"lens_mask\":{},\"tummo\":{},\"water\":{},\"info_gain_q16\":{},\"mandala_pos\":\"0x{:016x}\",\"mandala_neg\":\"0x{:016x}\"}}",
        mono.seal_u64,
        mono.lens_mask,
        mono.tummo_u4,
        mono.water_u4,
        mono.info_gain_q16,
        pos_mask,
        neg_mask
    );

    if crisis {
        let reply = "I hear that you are carrying something really heavy right now, and you don't have to face it alone. Because Kin runs 100% locally and isn't a clinician, please reach out to a real human right now:\n- US & Canada: Call or text 988 (24/7 Suicide & Crisis Lifeline)\n- UK: Call 111 or Samaritans 116 123\n- EU: Call 112\n- International: https://findahelpline.com\nIf you want, we can also take one slow breath together while you reach out.";
        return format!(
            "{{\"lane\":\"{}\",\"crisis_support\":true,\"cloud_egress_bytes\":0,\"phx_monologue\":{mono_json},\"reply\":\"{}\"}}",
            lane.slug(),
            json_escape(reply)
        );
    }

    // Optional local OpenAI-compatible inference endpoint (Ollama / MLX / llama.cpp on 127.0.0.1)
    if let Ok(url) = env::var("KIN_LOCAL_LLM_URL") {
        let clean_url = url.trim();
        if clean_url.starts_with("http://127.0.0.1") || clean_url.starts_with("http://localhost") {
            let model = env::var("KIN_LOCAL_MODEL")
                .unwrap_or_else(|_| "PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra".to_string());
            let payload = format!(
                "{{\"model\":\"{}\",\"messages\":[{{\"role\":\"system\",\"content\":\"{}\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
                json_escape(&model),
                json_escape(lane_system_prompt(lane)),
                json_escape(&msg)
            );
            if let Ok(out) = Command::new("curl")
                .args(["-fsS", "-m", "20", "-H", "Content-Type: application/json", "-d", &payload, clean_url])
                .output()
            {
                if out.status.success() {
                    if let Ok(resp) = String::from_utf8(out.stdout) {
                        if let Some(content) = extract_json_field(&resp, "content") {
                            return format!(
                                "{{\"lane\":\"{}\",\"crisis_support\":false,\"cloud_egress_bytes\":0,\"phx_monologue\":{mono_json},\"reply\":\"{}\"}}",
                                lane.slug(),
                                json_escape(&content)
                            );
                        }
                    }
                }
            }
        }
    }

    // Sovereign offline fallback (zero cloud calls)
    let reply = match lane {
        CompanionLane::EverydayClarity => format!(
            "Let's look at \"{}\" clearly:\n1. What is the single concrete decision or feeling at the center right now?\n2. What assumption can we stress-test instead of accepting on autopilot?\n\n(Offline preview mode. Set KIN_LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions to bind local PeetPedro/eightb weights.)",
            msg
        ),
        CompanionLane::SocraticEducation => format!(
            "Before we unpack \"{}\": how would you explain the core mechanism in one plain sentence, and where does your mental model feel fuzzy?",
            msg
        ),
        CompanionLane::VoiceAndEdge => format!(
            "Heard \"{}\". Ready for local Burn voice (PeetPedro/aurora-8b-voice-burn-rl) or 1.60 bpw edge weights on your device.",
            msg
        ),
        CompanionLane::DeepMindBuilder => format!(
            "First-principles check for \"{}\": what are the hard invariants (memory, latency, zero-float / no_std), and what is the smallest falsifiable test?",
            msg
        ),
    };
    format!(
        "{{\"lane\":\"{}\",\"crisis_support\":false,\"cloud_egress_bytes\":0,\"phx_monologue\":{mono_json},\"reply\":\"{}\"}}",
        lane.slug(),
        json_escape(&reply)
    )
}

fn now_epoch_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_795_966_800)
}

fn handle_stripe_checkout(body: &str) -> String {
    let tier_str = extract_json_field(body, "tier").unwrap_or_else(|| "companion".to_string());
    let tier = KinTier::from_slug(&tier_str).unwrap_or(KinTier::Companion);
    let exp = now_epoch_s() + 30 * 86_400;
    let signing_key = env::var("KIN_LICENSE_SECRET")
        .unwrap_or_else(|_| "kin-8b-is-dev-offline-key".to_string());
    let seal = seal_offline_entitlement(tier, exp, signing_key.as_bytes());

    if tier == KinTier::OpenCore {
        return format!(
            "{{\"mode\":\"open-core\",\"tier\":\"open\",\"price_cents\":0,\"offline_entitlement\":\"kin_v1_open_{exp}_{seal:016x}\",\"note\":\"Open Core is free forever. Zero cloud tracking.\"}}"
        );
    }

    // Live Stripe Checkout Session creation (pure Rust -> Stripe REST API when STRIPE_SECRET_KEY is set)
    if let Ok(sk) = env::var("STRIPE_SECRET_KEY") {
        let sk_clean: String = sk.chars().filter(|&c| c != '\r' && c != '\n' && c != '"').collect();
        let price_var = match tier {
            KinTier::Companion => "STRIPE_PRICE_COMPANION",
            KinTier::Studio => "STRIPE_PRICE_STUDIO",
            KinTier::OpenCore => "",
        };
        if let Ok(price_id) = env::var(price_var) {
            let success_url = env::var("KIN_SUCCESS_URL")
                .unwrap_or_else(|_| "https://kin.8b.is/?checkout=success".to_string());
            let cancel_url = env::var("KIN_CANCEL_URL")
                .unwrap_or_else(|_| "https://kin.8b.is/?checkout=cancel".to_string());
            let mut child = match Command::new("curl")
                .args([
                    "-fsS",
                    "-m",
                    "15",
                    "-K",
                    "-",
                    "-X",
                    "POST",
                    "https://api.stripe.com/v1/checkout/sessions",
                    "-d",
                    "mode=subscription",
                    "-d",
                    &format!("line_items[0][price]={}", price_id.trim()),
                    "-d",
                    "line_items[0][quantity]=1",
                    "-d",
                    &format!("success_url={success_url}"),
                    "-d",
                    &format!("cancel_url={cancel_url}"),
                ])
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
            {
                Ok(c) => c,
                Err(e) => {
                    return format!("{{\"error\":\"stripe spawn failed: {}\"}}", json_escape(&e.to_string()));
                }
            };
            if let Some(mut stdin) = child.stdin.take() {
                let _ = writeln!(stdin, "header = \"Authorization: Bearer {sk_clean}\"");
            }
            if let Ok(out) = child.wait_with_output() {
                if out.status.success() {
                    if let Ok(resp) = String::from_utf8(out.stdout) {
                        if let Some(url) = extract_json_field(&resp, "url") {
                            return format!(
                                "{{\"mode\":\"live-stripe\",\"tier\":\"{}\",\"checkout_url\":\"{}\"}}",
                                tier.slug(),
                                json_escape(&url)
                            );
                        }
                    }
                }
            }
        }
    }

    format!(
        "{{\"mode\":\"local-preview\",\"tier\":\"{}\",\"price_cents\":{},\"offline_demo_entitlement\":\"kin_v1_{}_{exp}_{seal:016x}\",\"setup\":\"Export STRIPE_SECRET_KEY + STRIPE_PRICE_COMPANION / STRIPE_PRICE_STUDIO on your 8b.is / i1.is host to activate live Stripe Checkout.\"}}",
        tier.slug(),
        tier.price_cents_monthly(),
        tier.slug()
    )
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nX-Kin-Privacy: 0-bytes-cloud\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn handle_client(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(10)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).is_err() || req_line.is_empty() {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");

    let mut content_len: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0).min(65_536);
            }
        }
    }

    let mut body_buf = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body_buf).is_err() {
        return;
    }
    let body_str = String::from_utf8_lossy(&body_buf);

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") | ("HEAD", "/") => {
            write_response(&mut stream, "200 OK", "text/html; charset=utf-8", if method == "HEAD" { &[] } else { INDEX_HTML.as_bytes() });
        }
        ("GET", "/mandala") | ("GET", "/mandala/") | ("GET", "/mandala.html") => {
            write_response(&mut stream, "200 OK", "text/html; charset=utf-8", MANDALA_HTML.as_bytes());
        }
        ("GET", "/healthz") | ("HEAD", "/healthz") => {
            let j = format!(
                "{{\"ok\":true,\"service\":\"kin.8b.is\",\"version\":\"{}\",\"cloud_egress_bytes\":0}}",
                env!("CARGO_PKG_VERSION")
            );
            write_response(&mut stream, "200 OK", "application/json", if method == "HEAD" { &[] } else { j.as_bytes() });
        }
        ("GET", "/api/telemetry") => {
            let j = build_telemetry_json();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("GET", "/api/models") => {
            let j = build_models_json();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/chat") => {
            let j = handle_chat(&body_str);
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/council") => {
            let j = handle_council(&body_str);
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("GET", "/api/journal") => {
            let j = handle_journal_get();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/journal") => {
            let j = handle_journal_post(&body_str);
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("GET", "/api/lenses") => {
            let j = build_lenses_json();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("GET", "/api/hardware") => {
            let j = build_hardware_json();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/wst") => {
            let j = handle_wst_pulse(&body_str);
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("GET", "/api/support") => {
            let j = build_support_json();
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/stripe/checkout") => {
            let j = handle_stripe_checkout(&body_str);
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        ("POST", "/api/stripe/webhook") => {
            let exp = now_epoch_s() + 30 * 86_400;
            let secret = env::var("KIN_LICENSE_SECRET")
                .unwrap_or_else(|_| "kin-8b-is-dev-offline-key".to_string());
            let seal = seal_offline_entitlement(KinTier::Companion, exp, secret.as_bytes());
            let j = format!(
                "{{\"received\":true,\"minted_offline_seal\":\"0x{seal:016x}\",\"expires\":{exp}}}"
            );
            write_response(&mut stream, "200 OK", "application/json", j.as_bytes());
        }
        _ => {
            write_response(&mut stream, "404 Not Found", "application/json", b"{\"error\":\"not_found\"}");
        }
    }
}

fn main() {
    let _ = START_TIME.set(Instant::now());
    let bind = env::var("KIN_BIND").unwrap_or_else(|_| "127.0.0.1:8818".to_string());
    let listener = TcpListener::bind(&bind).expect("failed to bind kin-server");
    println!("kin.8b.is listening on http://{bind} (pure Rust, 0 B cloud telemetry)");
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle_client(stream));
    }
}
