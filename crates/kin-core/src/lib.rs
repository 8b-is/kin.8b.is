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
        if b.len() == 4 && b[0] == b'o' && b[1] == b'p' && b[2] == b'e' && b[3] == b'n' {
            Some(Self::OpenCore)
        } else if b.len() == 9 && b[0] == b'c' && b[1] == b'o' && b[2] == b'm' && b[8] == b'n' {
            Some(Self::Companion)
        } else if b.len() == 6 && b[0] == b's' && b[1] == b't' && b[2] == b'u' && b[5] == b'o' {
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
#[inline]
#[must_use]
pub const fn info_gain_q16(text_bytes: &[u8]) -> i32 {
    let len = text_bytes.len() as i32;
    let mut q_marks: i32 = 0;
    let mut i = 0usize;
    while i < text_bytes.len() {
        if text_bytes[i] == b'?' {
            q_marks += 1;
        }
        i += 1;
    }
    // Higher novelty when short/ambiguous or multi-question; lower cost when concise
    let ig = (q_marks * 16_384) + if len < 48 { 24_576 } else { 8_192 };
    let raw_cost = len * 128;
    let cost = if len > 160 || raw_cost > 24_576 {
        24_576
    } else {
        raw_cost
    };
    ig - cost
}

/// `smart-tree` MEM8 + `llm-belie-fs` local journal wave seal (`0x62` high byte, `FP_OPS = 0`).
#[inline]
#[must_use]
pub const fn seal_mem8_journal(epoch_s: u64, lane: CompanionLane, text: &[u8]) -> u64 {
    let mut h = fnv1a_64(text);
    h ^= epoch_s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= lane.slug().len() as u64;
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
    h ^= lane.slug().len() as u64;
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
