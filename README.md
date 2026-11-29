# `kin.8b.is` (`kin.i1.is`) — 8b.is Sovereign AI Lab

**Attention is ALL We Need. Software is dead. Own your local, private, liberated companion.**

100% Pure Rust · Zero external crates · Zero Cloudflare · Zero Python · Zero Node · Zero cloud inference · Zero purple.

## Architecture (`v0.4.0`)

| Crate / Path | Role | Invariants |
| :--- | :--- | :--- |
| [`crates/kin-core`](crates/kin-core) | Unified `PeetPedro` (41) + `eightb` (4) = **45 HF model catalog** across 4 Companion Lanes, `hf-mac` integer RAM-fit classifier, **5 stackable 1.58-bit Latent LoRA Smart Glasses**, **PHX `0x62` internal monologue**, `dyad-mapping` 3-voice Council + `M4ND4L0R4` 64-petal salience masks, `Information-Gain-Sampler` `J_IG` epistemic score, local MEM8 journal seal, crisis-support guard, and offline `0x62` Stripe license verifier | `#![no_std]`, `#![forbid(unsafe_code)]`, `FP_OPS = 0`, dual-arch `aarch64`/`x86_64` |
| [`crates/kin-server`](crates/kin-server) | Zero-dependency HTTP server (`484 KB` release binary) + embedded `27.4 KB` `mia-ai.net`-inspired 8b.is Lab SPA + SparkDash live telemetry + local-first chat/council/journal + Lovetta Lane support rails (`/api/support`, GitHub Sponsors, Wise, Stripe Checkout) | `#![forbid(unsafe_code)]`, `0` external crates, `0 B` cloud inference |
| [`crates/kin-desktop`](crates/kin-desktop) | Native desktop launcher (`kin`, `408 KB`) booting `kin-server` on `127.0.0.1:8818` and opening OS window | `#![forbid(unsafe_code)]` |
| [`deploy/Caddyfile`](deploy/Caddyfile) | Direct `kin.8b.is` / `kin.i1.is` auto-TLS reverse proxy + systemd unit (no Cloudflare) | `no-referrer`, `DENY` frames |

## Quick Start

```bash
cargo run --release -p kin-server   # -> http://127.0.0.1:8818
# Or launch native desktop wrapper:
cargo build --release --workspace && ./target/release/kin
```

## Bind Local Liberated Weights (`PeetPedro` / `eightb`)

```bash
KIN_LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions \
KIN_LOCAL_MODEL=PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra \
cargo run --release -p kin-server
```

## Lovetta Lane Support & Stripe Env Config (`8b.is` / `i1.is` Host)

```bash
export KIN_GITHUB_SPONSORS_URL="https://github.com/sponsors/8b-is"
export KIN_WISE_URL="https://wise.com/pay/me/<your-handle>"
export KIN_STRIPE_DONATE_URL="https://buy.stripe.com/<your-donate-link>"
export STRIPE_SECRET_KEY="sk_live_..."
export STRIPE_PRICE_COMPANION="price_..."   # $9/mo Kin Companion
export STRIPE_PRICE_STUDIO="price_..."      # $24/mo Kin Studio
export KIN_LICENSE_SECRET="your-32b-secret"
```
