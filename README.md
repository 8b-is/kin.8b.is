# `kin.8b.is` (`kin.i1.is`) — Attention is ALL We Need

**Software is dead. Own your local, private, critical-thinking companion.**

Zero Cloudflare · Zero Python · Zero Node · Zero external crate bloat · Zero cloud telemetry · Zero purple.

## Architecture

| Crate / Path | Role | Invariants |
| :--- | :--- | :--- |
| [`crates/kin-core`](crates/kin-core) | Unified `PeetPedro` (41) + `eightb` (4) = **45 HF model catalog** across 4 Companion Lanes, anti-sycophancy prompts, crisis-support guard, and `0x62` offline entitlement verifier | `#![no_std]`, `#![forbid(unsafe_code)]`, `FP_OPS = 0` |
| [`crates/kin-server`](crates/kin-server) | Pure-Rust zero-dependency HTTP server + embedded SparkDash-inspired single-page UI + pure-Rust Stripe Checkout & Webhook handler | `#![forbid(unsafe_code)]`, `0` external crates, `< 1s` compile |
| [`crates/kin-desktop`](crates/kin-desktop) | Native desktop launcher (`kin`) booting `kin-server` on `127.0.0.1:8818` and opening OS window | `#![forbid(unsafe_code)]` |
| [`deploy/Caddyfile`](deploy/Caddyfile) | Direct `kin.8b.is` / `kin.i1.is` TLS reverse proxy (no Cloudflare) | Auto-TLS + `no-referrer` |

## Quick Start (Local)

```bash
cargo run --release -p kin-server
# Open http://127.0.0.1:8818
```

Or launch as native desktop app:
```bash
cargo build --release --workspace
./target/release/kin
```

## Bind Your Local LLM (`PeetPedro` / `eightb` Weights)

```bash
KIN_LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions \
KIN_LOCAL_MODEL=PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra \
cargo run --release -p kin-server
```

## Activate Live Stripe Subscriptions on `kin.8b.is` / `kin.i1.is`

```bash
export STRIPE_SECRET_KEY="sk_live_..."
export STRIPE_PRICE_COMPANION="price_..."   # $9/mo Kin Companion
export STRIPE_PRICE_STUDIO="price_..."      # $24/mo Kin Studio
export KIN_LICENSE_SECRET="your-32b-secret"
```
