# `kin.8b.is` (`kin.i1.is`) — 8b.is Sovereign AI Lab (`v0.9.0`)

**Attention is ALL We Need. Software is dead. Own your local, private, liberated companion.**

100% Pure Rust · Zero external crates · Zero Cloudflare · Zero Python · Zero Node · Zero cloud inference · Zero purple · `FP_OPS = 0`.

## Architecture (`v0.9.0`)

| Crate / Path | Role | Invariants |
| :--- | :--- | :--- |
| [`crates/kin-core`](crates/kin-core) | Unified `PeetPedro` (41) + `eightb` (4) = **45 HF model catalog** (12 curated flagships) across 4 Companion Lanes, `hf-mac` integer RAM-fit classifier, **5 stackable 1.58-bit Latent LoRA Smart Glasses**, **PHX `0x62` internal monologue**, `dyad-mapping` 3-voice Council + `M4ND4L0R4` 64-petal salience masks, `Information-Gain-Sampler` `J_IG` epistemic score, local MEM8 journal seal, crisis-support guard, literal-loopback URL & USB serial path validators, and offline `0x62` entitlement verifier | `#![no_std]`, `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`, `FP_OPS = 0`, dual-arch `aarch64`/`x86_64` |
| [`crates/kin-server`](crates/kin-server) | Zero-dependency HTTP server (`766 KB` LTO+strip release binary with embedded dual-mode Sovereign SPA + full ENTHEA `/mandala`), `OnceLock` RAM cache, 5s/10s socket timeouts, live Rust `/api/*` + offline BigInt `FP_OPS = 0` static fallback, collapsible PHX `0x62` monologue drawer, readable local MEM8 journal, searchable RAM-filtered model hub, **Weight-Space-Time (`WST`) Demo Studio** (USB Smart Glass `/dev/cu.usb*` `0x62` serial sync, interactive 8×8 Essence ternary matrix + `T/2` 4166 µs optical phase flip, draggable FaceTime PiP, 2s chunked local `.webm` recorder), and Lovetta Lane support rails (`/api/support`, GitHub Sponsors, Wise, Stripe Checkout) | `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`, `0` external crates, `0 B` cloud egress |
| [`crates/kin-desktop`](crates/kin-desktop) | Native desktop launcher (`kin`, `330 KB` LTO+strip) with `--studio`, `--mandala`, `--port`, `--no-open`, `--version`; validates `KIN_BIND` `SocketAddr` and reuses live `kin-server` if already listening | `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]` |
| [`deploy/Caddyfile`](deploy/Caddyfile) | Direct `kin.8b.is` / `kin.i1.is` auto-TLS reverse proxy + systemd unit (no Cloudflare; authoritative DNS in [`8b-is/i1-dns`](https://github.com/8b-is/i1-dns)) | `no-referrer`, `DENY` frames |

## Verified `g8t.is` Capsule & Ecosystem

- **`g8t.is` Capsule**: `kin_wst_phase_invert_u64` (`19b93114c243fcc25eeec6882054ef30`) — **79 B**, **16 ASM instructions**, **5.25 cycles/op**, **1.64 ns/op**, Equivalence Crown + Sub-10 Cycle (`500 FKN`).
- **Companion Stack**: [`8b-is/omnispherepop`](https://github.com/8b-is/omnispherepop) (`v1.16.0` — 1.58b weight programming, `1,655 B` FASM→WASM Bonsai Transformer, Triangle of Elders & CaveCrew Swarm skills) · [`8b-is/phx`](https://github.com/8b-is/phx) (`v1.5.0`) · [`8b-is/m4nd4l0r4`](https://github.com/8b-is/m4nd4l0r4) · [`8b-is/smart-tree`](https://codeberg.org/8b-is/smart-tree).

## Quick Start

```bash
cargo run --release -p kin-server   # -> http://127.0.0.1:8818
# Or launch native desktop wrapper:
cargo build --release --workspace
./target/release/kin --studio       # -> http://127.0.0.1:8818/#studio
./target/release/kin --mandala      # -> http://127.0.0.1:8818/mandala (Eco 30fps anti-freeze)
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
