# `kin.8b.is` (`kin.i1.is`) — 8b.is Sovereign AI Lab

**Attention is ALL We Need. Software is dead. Own your local, private, liberated companion.**

100% Pure Rust · Zero external crates · Zero Cloudflare · Zero Python · Zero Node · Zero cloud inference · Zero purple · `FP_OPS = 0`.

## Architecture (`v0.7.0`)

| Crate / Path | Role | Invariants |
| :--- | :--- | :--- |
| [`crates/kin-core`](crates/kin-core) | Unified `PeetPedro` (41) + `eightb` (4) = **45 HF model catalog** (12 curated flagships) across 4 Companion Lanes, `hf-mac` integer RAM-fit classifier, **5 stackable 1.58-bit Latent LoRA Smart Glasses**, **PHX `0x62` internal monologue**, `dyad-mapping` 3-voice Council + `M4ND4L0R4` 64-petal salience masks, `Information-Gain-Sampler` `J_IG` epistemic score, local MEM8 journal seal, crisis-support guard, literal-loopback URL & USB serial path validators, and offline `0x62` entitlement verifier | `#![no_std]`, `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`, `FP_OPS = 0` |
| [`crates/kin-server`](crates/kin-server) | Zero-dependency HTTP server (`~1.1 MB` release binary including embedded `index.html` + `mandala.html`) + dual-mode Sovereign SPA (live Rust `/api/*` when run locally, or 100% offline BigInt browser runtime with `FP_OPS = 0` parity when hosted statically on `kin.8b.is`) + Weight-Space-Time Demo Studio + ENTHEA `/mandala` visualizer | `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`, `0` external crates, `0 B` cloud inference |
| [`crates/kin-desktop`](crates/kin-desktop) | Native desktop launcher (`kin`, `~512 KB` release binary) booting `kin-server` on `127.0.0.1:8818` and opening the local UI | `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]` |
| [`deploy/Caddyfile`](deploy/Caddyfile) | Direct `kin.8b.is` / `kin.i1.is` auto-TLS reverse proxy + systemd unit (no Cloudflare) | `no-referrer`, `DENY` frames |

## Quick Start

```bash
cargo run --release -p kin-server   # -> http://127.0.0.1:8818
# Or launch native desktop wrapper:
cargo build --release --workspace && ./target/release/kin
```

Static deployment (e.g. `https://kin.8b.is/`): serve `crates/kin-server/src/index.html` at `/` and `crates/kin-server/src/mandala.html` at `/mandala/index.html` (and `/mandala.html`). The SPA automatically runs in zero-float browser-sovereign mode with zero failing `/api/*` requests and full interactive workbench, 3-voice Council, local MEM8 journal (`localStorage`), WST Demo Studio, FaceTime PiP, local `.webm` screen recorder, and 8x8 Essence matrix.

## Bind Local Liberated Weights (`PeetPedro` / `eightb`)

```bash
KIN_LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions \
KIN_LOCAL_MODEL=PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra \
cargo run --release -p kin-server
```

`KIN_LOCAL_LLM_URL` enforces a strict literal-loopback guard (`http://127.0.0.1`, `http://localhost`, or `http://[::1]` only — no proxies, no HTTP redirects, no userinfo or host-suffix bypasses).

## Lovetta Lane Support & Stripe Env Config (`8b.is` / `i1.is` Host)

```bash
export KIN_GITHUB_SPONSORS_URL="https://github.com/sponsors/8b-is"
export KIN_WISE_URL="https://vaked.dev/#lovetta"
export KIN_STRIPE_DONATE_URL="https://buy.stripe.com/<your-donate-link>"
export STRIPE_SECRET_KEY="sk_live_..."
export STRIPE_PRICE_COMPANION="price_..."   # $9/mo Kin Companion
export STRIPE_PRICE_STUDIO="price_..."      # $24/mo Kin Studio
export KIN_LICENSE_SECRET="your-32b-secret"
```

Note: `POST /api/stripe/webhook` intentionally rejects unauthenticated requests (`501 Not Implemented`) until a verified Stripe HMAC-SHA256 signature verifier is configured — preview/unverified requests never mint live `KIN_LICENSE_SECRET` entitlements.
