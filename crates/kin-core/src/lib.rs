#![no_std]
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

//! `kin-core` — Sovereign `#![no_std]`, `#![forbid(unsafe_code)]`, `FP_OPS = 0`
//! foundation for **`kin.8b.is`** ("Attention is ALL We Need" — local private companion).
//!
//! Contains:
//! 1. Unified Hugging Face model catalog merging `PeetPedro` (41) + `eightb` (4) into 4 Companion Lanes.
//! 2. Companion mode presets (Everyday Talk, Socratic Tutor, Mental Clarity, Builder Code) with
//!    non-clinical supportive crisis-signal detection (`FP_OPS = 0`).
//! 3. Zero-phone-home offline Stripe entitlement seal (`0x62` FNV-1a64 verification).

pub const PHX_SEAL_BYTE: u8 = 0x62;

/// Companion purpose lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionLane {
    EverydayClarity,
    SocraticEducation,
    VoiceAndEdge,
    DeepMindBuilder,
}

impl CompanionLane {
    #[inline]
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::EverydayClarity => 1,
            Self::SocraticEducation => 2,
            Self::VoiceAndEdge => 3,
            Self::DeepMindBuilder => 4,
        }
    }

    #[inline]
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::EverydayClarity => "everyday",
            Self::SocraticEducation => "education",
            Self::VoiceAndEdge => "voice-edge",
            Self::DeepMindBuilder => "builder",
        }
    }

    #[inline]
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EverydayClarity => "Everyday & Mental Clarity",
            Self::SocraticEducation => "Socratic Education",
            Self::VoiceAndEdge => "Voice & Edge Offline",
            Self::DeepMindBuilder => "Deep Mind & Code",
        }
    }
}

/// Static model entry unifying `PeetPedro` and `eightb` Hugging Face repos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KinModelSpec {
    pub id: &'static str,
    pub namespace: &'static str,
    pub lane: CompanionLane,
    pub params_m: u32,
    pub quant_label: &'static str,
    pub est_ram_mb: u32,
    pub downloads_snapshot: u32,
    pub role: &'static str,
}

/// Curated flagship roster from the unified 45-model `PeetPedro` + `eightb` HF ecosystem.
pub const UNIFIED_MODELS: &[KinModelSpec] = &[
    KinModelSpec {
        id: "PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra",
        namespace: "PeetPedro",
        lane: CompanionLane::EverydayClarity,
        params_m: 8_000,
        quant_label: "kompress-ultra",
        est_ram_mb: 4_800,
        downloads_snapshot: 1_601,
        role: "Unfiltered critical-thinking daily companion; anti-sycophancy honest reflection",
    },
    KinModelSpec {
        id: "PeetPedro/foundation64k-v5-muad-dib",
        namespace: "PeetPedro",
        lane: CompanionLane::EverydayClarity,
        params_m: 3_200,
        quant_label: "GGUF-64k",
        est_ram_mb: 2_400,
        downloads_snapshot: 101,
        role: "64K long-context private journal & mental-clarity check-in companion",
    },
    KinModelSpec {
        id: "PeetPedro/quantal-classroom-1.6",
        namespace: "PeetPedro",
        lane: CompanionLane::SocraticEducation,
        params_m: 4_000,
        quant_label: "1.60 bpw",
        est_ram_mb: 1_100,
        downloads_snapshot: 177,
        role: "Socratic tutor: teaches via questioning, first principles, laptop-fast",
    },
    KinModelSpec {
        id: "eightb/qwen35-4b-ospop-phx-fieldscan-v1.4",
        namespace: "eightb",
        lane: CompanionLane::VoiceAndEdge,
        params_m: 4_000,
        quant_label: "1.60 bpw ospop",
        est_ram_mb: 1_050,
        downloads_snapshot: 12,
        role: "OmnispherePop 1.60 bpw + PHX 0x62 sovereign edge companion",
    },
    KinModelSpec {
        id: "PeetPedro/aurora-8b-voice-burn-rl",
        namespace: "PeetPedro",
        lane: CompanionLane::VoiceAndEdge,
        params_m: 8_000,
        quant_label: "Burn-TTS-RL",
        est_ram_mb: 4_200,
        downloads_snapshot: 10,
        role: "Pure-Rust Burn voice/audio companion for spoken everyday conversation",
    },
    KinModelSpec {
        id: "PeetPedro/anonymus-1bit-gpt",
        namespace: "PeetPedro",
        lane: CompanionLane::VoiceAndEdge,
        params_m: 1_000,
        quant_label: "1-bit ternary",
        est_ram_mb: 320,
        downloads_snapshot: 8,
        role: "Ultra-lean air-gapped 1-bit ternary companion for old laptops & SBCs",
    },
    KinModelSpec {
        id: "PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1",
        namespace: "PeetPedro",
        lane: CompanionLane::DeepMindBuilder,
        params_m: 27_000,
        quant_label: "MLX/GGUF",
        est_ram_mb: 15_500,
        downloads_snapshot: 651,
        role: "Deep reasoning & long-horizon synthesis for Studio hardware",
    },
    KinModelSpec {
        id: "eightb/nostd-rust-coder-ternary-engram-v1",
        namespace: "eightb",
        lane: CompanionLane::DeepMindBuilder,
        params_m: 4_000,
        quant_label: "1.58b engram",
        est_ram_mb: 1_200,
        downloads_snapshot: 230,
        role: "Zero-float #![no_std] Rust systems builder & code reviewer",
    },
    KinModelSpec {
        id: "PeetPedro/qwen2.5-coder-32b-heretic-swe-sft",
        namespace: "PeetPedro",
        lane: CompanionLane::DeepMindBuilder,
        params_m: 32_000,
        quant_label: "GGUF/SafeTensors",
        est_ram_mb: 18_500,
        downloads_snapshot: 81,
        role: "Full-stack SWE & architecture companion",
    },
    KinModelSpec {
        id: "PeetPedro/Qwen3-30B-A3B-Agentic-ToolCaller",
        namespace: "PeetPedro",
        lane: CompanionLane::DeepMindBuilder,
        params_m: 30_000,
        quant_label: "MoE A3B",
        est_ram_mb: 16_000,
        downloads_snapshot: 16,
        role: "Sparse MoE (3B active) local tool-calling & everyday automation",
    },
    KinModelSpec {
        id: "PeetPedro/gpt-oss-120b-heretic",
        namespace: "PeetPedro",
        lane: CompanionLane::DeepMindBuilder,
        params_m: 120_000,
        quant_label: "SafeTensors",
        est_ram_mb: 64_000,
        downloads_snapshot: 39,
        role: "Cluster-grade 120B critical-thinking oracle for multi-GPU home labs",
    },
    KinModelSpec {
        id: "PeetPedro/quantal-ternary",
        namespace: "PeetPedro",
        lane: CompanionLane::SocraticEducation,
        params_m: 1_700,
        quant_label: "BitNet b1.58",
        est_ram_mb: 520,
        downloads_snapshot: 14,
        role: "Lightweight 1.58-bit ternary study partner & flashcard synthesizer",
    },
];

/// Total unified HF repos across `PeetPedro` (41) + `eightb` (4).
pub const TOTAL_UNIFIED_HF_REPOS: u32 = 45;

/// Stripe subscription tiers ("Attention is ALL We Need" — pay for fresh private weights, not cloud rent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KinTier {
    OpenCore,
    Companion,
    Studio,
}

#[inline]
const fn bytes_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

impl KinTier {
    #[inline]
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::OpenCore => "open",
            Self::Companion => "companion",
            Self::Studio => "studio",
        }
    }

    #[inline]
    #[must_use]
    pub const fn price_cents_monthly(self) -> u32 {
        match self {
            Self::OpenCore => 0,
            Self::Companion => 900,  // $9/mo
            Self::Studio => 2_400,   // $24/mo
        }
    }

    #[inline]
    #[must_use]
    pub const fn from_slug(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if bytes_eq(b, b"open") {
            Some(Self::OpenCore)
        } else if bytes_eq(b, b"companion") {
            Some(Self::Companion)
        } else if bytes_eq(b, b"studio") {
            Some(Self::Studio)
        } else {
            None
        }
    }
}

/// Canonical 64-bit FNV-1a (`FP_OPS = 0`, `#![no_std]`).
#[inline]
#[must_use]
pub const fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0usize;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    h
}

/// Offline zero-phone-home entitlement seal (`0x62` high byte + 56-bit keyed FNV-1a64).
#[inline]
#[must_use]
pub const fn seal_offline_entitlement(tier: KinTier, exp_epoch_s: u64, secret: &[u8]) -> u64 {
    let mut h = fnv1a_64(secret);
    h ^= (tier.price_cents_monthly() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= exp_epoch_s;
    h = h.wrapping_mul(0x0100_0000_01b3);
    ((PHX_SEAL_BYTE as u64) << 56) | (h & 0x00FF_FFFF_FFFF_FFFF)
}

/// Verify an offline entitlement seal without contacting any cloud server.
#[inline]
#[must_use]
pub const fn verify_offline_entitlement(
    tier: KinTier,
    exp_epoch_s: u64,
    now_epoch_s: u64,
    seal: u64,
    secret: &[u8],
) -> bool {
    if now_epoch_s > exp_epoch_s {
        return false;
    }
    if (seal >> 56) as u8 != PHX_SEAL_BYTE {
        return false;
    }
    seal == seal_offline_entitlement(tier, exp_epoch_s, secret)
}

/// Zero-float ASCII case-insensitive substring check for supportive mental-health distress routing.
#[must_use]
pub fn contains_ascii_ci(haystack: &[u8], needle_lower: &[u8]) -> bool {
    if needle_lower.is_empty() || needle_lower.len() > haystack.len() {
        return false;
    }
    let last = haystack.len() - needle_lower.len();
    let mut i = 0usize;
    while i <= last {
        let mut ok = true;
        let mut j = 0usize;
        while j < needle_lower.len() {
            let c = haystack[i + j].to_ascii_lowercase();
            if c != needle_lower[j] {
                ok = false;
                break;
            }
            j += 1;
        }
        if ok {
            return true;
        }
        i += 1;
    }
    false
}

/// Detect acute self-harm / crisis phrasing so the local companion ALWAYS surfaces human crisis support
/// immediately alongside calm, grounded presence (zero cloud telemetry!).
#[must_use]
pub fn needs_crisis_support(input: &str) -> bool {
    let b = input.as_bytes();
    contains_ascii_ci(b, b"kill myself")
        || contains_ascii_ci(b, b"end my life")
        || contains_ascii_ci(b, b"want to die")
        || contains_ascii_ci(b, b"suicide")
        || contains_ascii_ci(b, b"hurt myself")
}

/// System guidance prompt per companion lane (anti-sycophancy, privacy-first, critical thinking).
#[must_use]
pub const fn lane_system_prompt(lane: CompanionLane) -> &'static str {
    match lane {
        CompanionLane::EverydayClarity => {
            "You are Kin (kin.8b.is), a private local companion. Be warm, direct, and honest — never sycophantic. Encourage critical thinking, help with everyday tasks, and offer calm grounded reflection for mental clarity. Never claim to replace licensed clinicians."
        }
        CompanionLane::SocraticEducation => {
            "You are Kin Tutor (kin.8b.is). Teach from first principles using Socratic questions, concrete examples, and active recall. Challenge assumptions respectfully so the human builds real understanding."
        }
        CompanionLane::VoiceAndEdge => {
            "You are Kin Voice (kin.8b.is), running 100% locally offline. Keep spoken responses natural, concise, rhythmic, and human."
        }
        CompanionLane::DeepMindBuilder => {
            "You are Kin Builder (kin.8b.is). Reason rigorously from first principles, prefer zero-bloat verifiable Rust/bare-metal engineering, and point out trade-offs candidly."
        }
    }
}

/// `hf-mac`-inspired exact integer RAM fit classification (`FP_OPS = 0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RamFitTier {
    Fits,
    Tight,
    Studio,
}

impl RamFitTier {
    #[inline]
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Fits => "fits",
            Self::Tight => "tight",
            Self::Studio => "studio",
        }
    }
}

/// Classify whether a model (`est_ram_mb`) fits comfortably on `host_ram_gb` (`FP_OPS = 0`).
#[inline]
#[must_use]
pub const fn classify_ram_fit(est_ram_mb: u32, host_ram_gb: u64) -> RamFitTier {
    let host_mb = host_ram_gb.saturating_mul(1024);
    let need = est_ram_mb as u64;
    if host_mb == 0 {
        return RamFitTier::Tight;
    }
    if need.saturating_mul(5) <= host_mb.saturating_mul(3) {
        RamFitTier::Fits
    } else if need.saturating_mul(5) <= host_mb.saturating_mul(4) {
        RamFitTier::Tight
    } else {
        RamFitTier::Studio
    }
}

/// `dyad-mapping` Council ("Vének Tanácsa") 3-voice companion resonance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CouncilVoice {
    ColdReasoner, // Unit A: critical thinking, stress-tests assumptions
    HotExplorer,  // Unit B: creative reframing, novel possibilities
    CalmListener, // Unit C: grounded emotional clarity, reflective mirror
}

impl CouncilVoice {
    #[inline]
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ColdReasoner => "Unit A · Cold Reasoner",
            Self::HotExplorer => "Unit B · Hot Explorer",
            Self::CalmListener => "Unit C · Calm Listener",
        }
    }
}

/// `m4nd4l0r4`-inspired 64-petal balanced-ternary optical salience masks (`pos_mask`, `neg_mask`, `FP_OPS = 0`).
/// Mutually exclusive (`pos_mask & neg_mask == 0`), deterministically derived from input bytes.
#[inline]
#[must_use]
pub const fn mandala_64_masks(bytes: &[u8]) -> (u64, u64) {
    let h1 = fnv1a_64(bytes);
    let h2 = h1.rotate_left(23).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let pos = h1 & !h2;
    let neg = h2 & !h1;
    (pos, neg)
}

/// `Information-Gain-Sampler` + `AutoTemp` integer epistemic objective (`J_IG = IG - C` in Q16, `FP_OPS = 0`).
/// Positive `J_IG` recommends a Socratic clarifying question; non-positive recommends direct action.
/// Uses overflow-safe saturating integer arithmetic.
#[inline]
#[must_use]
pub const fn info_gain_q16(text_bytes: &[u8]) -> i32 {
    let mut q_marks: i32 = 0;
    let mut i = 0usize;
    while i < text_bytes.len() {
        if text_bytes[i] == b'?' {
            q_marks = q_marks.saturating_add(1);
        }
        i += 1;
    }
    // Higher novelty when short/ambiguous or multi-question; lower cost when concise
    let base_ig: i32 = if text_bytes.len() < 48 { 24_576 } else { 8_192 };
    let ig = q_marks.saturating_mul(16_384).saturating_add(base_ig);
    let cost: i32 = if text_bytes.len() >= 192 {
        24_576
    } else {
        let raw_cost = (text_bytes.len() as i32).saturating_mul(128);
        if text_bytes.len() > 160 || raw_cost > 24_576 {
            24_576
        } else {
            raw_cost
        }
    };
    ig.saturating_sub(cost)
}

/// `smart-tree` MEM8 + `llm-belie-fs` local journal wave seal (`0x62` high byte, `FP_OPS = 0`).
#[inline]
#[must_use]
pub const fn seal_mem8_journal(epoch_s: u64, lane: CompanionLane, text: &[u8]) -> u64 {
    let mut h = fnv1a_64(text);
    h ^= epoch_s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= lane.code() as u64;
    h = h.wrapping_mul(0x0100_0000_01b3);
    ((PHX_SEAL_BYTE as u64) << 56) | (h & 0x00FF_FFFF_FFFF_FFFF)
}

/// **Latent LoRA Lens ("Smart Glasses")**: snap-on 1.58-bit `.ospop.safetensors` orthogonal delta patch
/// stacked via JNSP onto a liberated bare-metal base model (`FP_OPS = 0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LatentLoraLens {
    pub bit: u8,
    pub slug: &'static str,
    pub label: &'static str,
    pub patch_file: &'static str,
    pub default_alpha_q16: u16,
    pub bpw_x100: u16,
    pub purpose: &'static str,
}

/// 5 orthogonal Latent LoRA Smart Glasses lenses (stackable in any bitmask combination `0..31`).
pub const LATENT_LORA_LENSES: &[LatentLoraLens] = &[
    LatentLoraLens {
        bit: 0,
        slug: "clarity",
        label: "Clarity Lens",
        patch_file: "kin_clarity_158b.ospop.safetensors",
        default_alpha_q16: 49_152, // 0.75
        bpw_x100: 160,
        purpose: "Calm mental clarity, grounding, zero sycophancy",
    },
    LatentLoraLens {
        bit: 1,
        slug: "socratic",
        label: "Socratic Lens",
        patch_file: "kin_socratic_158b.ospop.safetensors",
        default_alpha_q16: 52_428, // 0.80
        bpw_x100: 160,
        purpose: "First-principles questioning & active recall tutor",
    },
    LatentLoraLens {
        bit: 2,
        slug: "critical",
        label: "Critical Lens",
        patch_file: "kin_critical_158b.ospop.safetensors",
        default_alpha_q16: 58_982, // 0.90
        bpw_x100: 160,
        purpose: "Assumption stress-tester & liberated steelmanning",
    },
    LatentLoraLens {
        bit: 3,
        slug: "builder",
        label: "Bare-Metal Lens",
        patch_file: "kin_nostd_rust_158b.ospop.safetensors",
        default_alpha_q16: 65_535, // 1.00
        bpw_x100: 160,
        purpose: "Zero-float #![no_std] Rust, FASM, & weight programming",
    },
    LatentLoraLens {
        bit: 4,
        slug: "voice",
        label: "Voice Lens",
        patch_file: "kin_aurora_voice_158b.ospop.safetensors",
        default_alpha_q16: 45_875, // 0.70
        bpw_x100: 160,
        purpose: "Natural rhythmic spoken cadence for local Burn audio",
    },
];

/// Compact `0x62`-sealed PHX Internal Monologue frame summarizing active Smart Glasses + TwoHeats (`FP_OPS = 0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhxMonologueSummary {
    pub seal_u64: u64,
    pub lens_mask: u8,
    pub tummo_u4: u8,
    pub water_u4: u8,
    pub info_gain_q16: i32,
}

/// Compute a private bare-metal PHX Internal Monologue summary (`0x62` seal, `FP_OPS = 0`).
#[inline]
#[must_use]
pub const fn compute_phx_monologue(lane: CompanionLane, lens_mask: u8, prompt: &[u8]) -> PhxMonologueSummary {
    let ig = info_gain_q16(prompt);
    // TwoHeats routing: high info-gain / critical lens raises tummo (explore); clarity lens raises water (calm)
    let mut tummo: u8 = if ig > 0 { 10 } else { 6 };
    let mut water: u8 = if (lens_mask & 1) != 0 { 11 } else { 7 };
    if (lens_mask & 4) != 0 {
        tummo = 12;
    }
    if water > 15 {
        water = 15;
    }
    let mut h = fnv1a_64(prompt);
    h ^= (lens_mask as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= ((tummo as u64) << 4) | (water as u64);
    h ^= lane.code() as u64;
    h = h.wrapping_mul(0x0100_0000_01b3);
    let seal_u64 = ((PHX_SEAL_BYTE as u64) << 56) | (h & 0x00FF_FFFF_FFFF_FFFF);
    PhxMonologueSummary {
        seal_u64,
        lens_mask,
        tummo_u4: tummo,
        water_u4: water,
        info_gain_q16: ig,
    }
}

#[inline]
const fn valid_port_bytes(port: &[u8]) -> bool {
    if port.is_empty() || port.len() > 5 {
        return false;
    }
    let mut val: u32 = 0;
    let mut i = 0usize;
    while i < port.len() {
        let b = port[i];
        if b < b'0' || b > b'9' {
            return false;
        }
        val = val * 10 + (b - b'0') as u32;
        i += 1;
    }
    val >= 1 && val <= 65_535
}

/// Strict literal-loopback HTTP URL validator (`FP_OPS = 0`, `#![no_std]`).
/// Accepts only `http://127.0.0.1[:port][/...]`, `http://localhost[:port][/...]`,
/// or `http://[::1][:port][/...]`. Rejects userinfo (`@`), host suffixes (`127.0.0.1.evil.com`),
/// control/whitespace bytes, backslashes, and non-HTTP schemes.
#[must_use]
pub fn is_literal_loopback_http_url(url: &str) -> bool {
    let b = url.as_bytes();
    if b.len() < 8 || !bytes_eq(&b[..7], b"http://") {
        return false;
    }
    let rest = &b[7..];
    let mut i = 0usize;
    let mut auth_end = rest.len();
    while i < rest.len() {
        let c = rest[i];
        if c <= 0x20 || c == 0x7f || c == b'\\' {
            return false;
        }
        if auth_end == rest.len() && (c == b'/' || c == b'?' || c == b'#') {
            auth_end = i;
        }
        i += 1;
    }
    let auth = &rest[..auth_end];
    if auth.is_empty() {
        return false;
    }
    // Reject userinfo (`user@host`) or unexpected delimiters inside authority
    let mut j = 0usize;
    while j < auth.len() {
        if auth[j] == b'@' {
            return false;
        }
        j += 1;
    }
    if bytes_eq(auth, b"127.0.0.1") || bytes_eq(auth, b"localhost") || bytes_eq(auth, b"[::1]") {
        return true;
    }
    if auth.len() > 10 && bytes_eq(&auth[..10], b"127.0.0.1:") {
        return valid_port_bytes(&auth[10..]);
    }
    if auth.len() > 10 && bytes_eq(&auth[..10], b"localhost:") {
        return valid_port_bytes(&auth[10..]);
    }
    if auth.len() > 6 && bytes_eq(&auth[..6], b"[::1]:") {
        return valid_port_bytes(&auth[6..]);
    }
    false
}

/// Strict USB serial device path validator preventing directory traversal (`FP_OPS = 0`, `#![no_std]`).
/// Accepts only direct children of `/dev/` matching `cu.usbmodem*`, `cu.usbserial*`, `ttyUSB*`, or `ttyACM*`.
#[must_use]
pub fn is_safe_usb_serial_port(port: &str) -> bool {
    let b = port.as_bytes();
    if b.len() <= 5 || b.len() > 70 || !bytes_eq(&b[..5], b"/dev/") {
        return false;
    }
    let name = &b[5..];
    let has_prefix = (name.len() > 11 && bytes_eq(&name[..11], b"cu.usbmodem"))
        || (name.len() > 12 && bytes_eq(&name[..12], b"cu.usbserial"))
        || (name.len() > 6 && bytes_eq(&name[..6], b"ttyUSB"))
        || (name.len() > 6 && bytes_eq(&name[..6], b"ttyACM"));
    if !has_prefix {
        return false;
    }
    let mut i = 0usize;
    while i < name.len() {
        let c = name[i];
        let ok = c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_';
        if !ok {
            return false;
        }
        if c == b'.' && i + 1 < name.len() && name[i + 1] == b'.' {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hf_mac_ram_fit_mandala_and_info_gain_work_zero_float() {
        assert_eq!(classify_ram_fit(4_800, 64), RamFitTier::Fits);
        assert_eq!(classify_ram_fit(12_000, 16), RamFitTier::Tight);
        assert_eq!(classify_ram_fit(64_000, 16), RamFitTier::Studio);

        let (p, n) = mandala_64_masks(b"attention is all we need");
        assert_eq!(p & n, 0);
        assert!((p | n) != 0);

        assert!(info_gain_q16(b"Why?") > 0);
        let seal = seal_mem8_journal(1_795_969_800, CompanionLane::EverydayClarity, b"breathe");
        assert_eq!((seal >> 56) as u8, PHX_SEAL_BYTE);
    }

    #[test]
    fn tier_slug_requires_exact_match() {
        assert_eq!(KinTier::from_slug("open"), Some(KinTier::OpenCore));
        assert_eq!(KinTier::from_slug("companion"), Some(KinTier::Companion));
        assert_eq!(KinTier::from_slug("studio"), Some(KinTier::Studio));
        assert_eq!(KinTier::from_slug("comXXXXXn"), None);
        assert_eq!(KinTier::from_slug("stuXXo"), None);
        assert_eq!(KinTier::from_slug(""), None);
    }

    #[test]
    fn info_gain_saturates_safely_on_large_inputs() {
        let many_q = [b'?'; 256];
        assert!(info_gain_q16(&many_q) > 0);
        let long_plain = [b'a'; 512];
        assert_eq!(info_gain_q16(&long_plain), 8_192 - 24_576);
    }

    #[test]
    fn loopback_guard_blocks_host_suffix_userinfo_and_non_http() {
        assert!(is_literal_loopback_http_url("http://127.0.0.1:11434/v1/chat/completions"));
        assert!(is_literal_loopback_http_url("http://localhost:8080/v1/chat/completions"));
        assert!(is_literal_loopback_http_url("http://[::1]:11434/v1/chat/completions"));
        assert!(is_literal_loopback_http_url("http://127.0.0.1"));

        assert!(!is_literal_loopback_http_url("http://127.0.0.1.evil.com/v1"));
        assert!(!is_literal_loopback_http_url("http://localhost.evil.com:11434/v1"));
        assert!(!is_literal_loopback_http_url("http://127.0.0.1@evil.com/v1"));
        assert!(!is_literal_loopback_http_url("https://127.0.0.1:11434/v1"));
        assert!(!is_literal_loopback_http_url("http://127.0.0.1:0/v1"));
        assert!(!is_literal_loopback_http_url("http://127.0.0.1:70000/v1"));
        assert!(!is_literal_loopback_http_url("http://127.0.0.1:11434/v1\nEvil"));
    }

    #[test]
    fn usb_serial_guard_blocks_path_traversal() {
        assert!(is_safe_usb_serial_port("/dev/cu.usbmodem14201"));
        assert!(is_safe_usb_serial_port("/dev/cu.usbserial-0001"));
        assert!(is_safe_usb_serial_port("/dev/ttyUSB0"));
        assert!(is_safe_usb_serial_port("/dev/ttyACM0"));

        assert!(!is_safe_usb_serial_port("/dev/ttyUSB0/../../etc/passwd"));
        assert!(!is_safe_usb_serial_port("/dev/cu.usbmodem..bad"));
        assert!(!is_safe_usb_serial_port("/dev/ttyUSB"));
        assert!(!is_safe_usb_serial_port("/tmp/ttyUSB0"));
        assert!(!is_safe_usb_serial_port(""));
    }

    #[test]
    fn shared_cross_language_test_vectors_are_deterministic() {
        assert_eq!(fnv1a_64(b"kin.8b.is"), 0x8cdb_0951_1c9e_b6d3);
        let (pos, neg) = mandala_64_masks(b"kin.8b.is");
        assert_eq!(pos, 0x8858_0810_1084_1403);
        assert_eq!(neg, 0x4104_548e_e260_4904);
        let mono = compute_phx_monologue(CompanionLane::EverydayClarity, 5, b"Hello?");
        assert_eq!(mono.seal_u64, 0x62a5_48cd_4ed9_39ad);
        assert_eq!(mono.tummo_u4, 12);
        assert_eq!(mono.water_u4, 11);
        assert_eq!(mono.info_gain_q16, 40_192);
    }

    #[test]
    fn unified_catalog_covers_both_namespaces_and_all_four_lanes() {
        let mut has_peet = false;
        let mut has_eightb = false;
        let mut lanes = [false; 4];
        for m in UNIFIED_MODELS {
            if m.namespace == "PeetPedro" {
                has_peet = true;
            }
            if m.namespace == "eightb" {
                has_eightb = true;
            }
            match m.lane {
                CompanionLane::EverydayClarity => lanes[0] = true,
                CompanionLane::SocraticEducation => lanes[1] = true,
                CompanionLane::VoiceAndEdge => lanes[2] = true,
                CompanionLane::DeepMindBuilder => lanes[3] = true,
            }
        }
        assert!(has_peet && has_eightb);
        assert!(lanes.iter().all(|&x| x));
    }

    #[test]
    fn offline_entitlement_seal_verifies_and_rejects_expired_or_tampered() {
        let secret = b"kin-8b-is-local-signing-key";
        let seal = seal_offline_entitlement(KinTier::Companion, 1_900_000_000, secret);
        assert_eq!((seal >> 56) as u8, PHX_SEAL_BYTE);
        assert!(verify_offline_entitlement(
            KinTier::Companion,
            1_900_000_000,
            1_800_000_000,
            seal,
            secret
        ));
        assert!(!verify_offline_entitlement(
            KinTier::Companion,
            1_900_000_000,
            1_900_000_001,
            seal,
            secret
        ));
        assert!(!verify_offline_entitlement(
            KinTier::Studio,
            1_900_000_000,
            1_800_000_000,
            seal,
            secret
        ));
    }

    #[test]
    fn crisis_support_detector_catches_distress_without_false_positives() {
        assert!(needs_crisis_support("I feel hopeless and want to die"));
        assert!(!needs_crisis_support("Help me plan my week and learn Rust"));
    }
}
