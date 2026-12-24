# Dawngasm — Pure Rust Rewrite

High-performance, zero-JVM, GPU-accelerated rewrite of Dawngasm written in pure Rust (`egui`/`eframe` + `wgpu`/`glow`), targeting **Windows, Linux, macOS, iOS, and Android** from a single Cargo workspace.

## Workspace Layout

| Crate | Purpose |
| --- | --- |
| `crates/dawngasm-core` | Pure-Rust models (`Track`, `AudioHost`, `AudioLinks`, `AppTheme`, `SearchRequest`, `SearchSyntax`), byte-compatible `DAWNGASM-ENC-V1:` E2E encrypted backup crypto (`Argon2id` + `DEFLATE` + `XChaCha20-Poly1305` with 52-byte `DGE1` header), `DawngasmApi` HTTP client (`ureq` + `rustls`), `AppPreferences`, and `AppUiState`. |
| `crates/dawngasm-audio` | Cross-platform native audio engine (`rodio` + `cpal` + `symphonia` behind `--features hardware`, with a headless clock fallback for CI containers without ALSA/CoreAudio headers). |
| `crates/dawngasm-app` | GPU-accelerated UI (`rlib` / `cdylib` / `staticlib` + `dawngasm` desktop binary) matching the exact Classic Pink (Light/Dark) and Saikou (Charcoal & Hotpink) themes, Material 3 Expressive grouped card shapes, resolution-independent vector icons, and spring animations. |

## Animations & Visual Fidelity

Every animation spec matches the Kotlin Compose Multiplatform source:
- **MiniPlayer**: Spring slide-in/out (`damping=0.75, stiffness=400` / `damping=0.85, stiffness=700`), corner radius morph (`36dp <-> 28dp`, `damping=0.6, stiffness=900`), height expand (`72dp <-> 148dp`), drag-down dismiss/collapse (`40dp` threshold with spring-back), interactive seek slider.
- **TrackCard**: Material 3 Expressive grouped corners (`28dp` outer, `5dp` inner, `3dp` connected gap), press scale spring (`0.985`), heart bounce (`1.12`), right-click/long-press title expansion, Saikou `2dp` `#FF007F` playing border and colored bracketed tags (`#F58FBA` lead, `#9AA7DC` secondary, `#C7D7F5` author).
- **PillTabs**: Spring-sliding pill indicator (`damping=0.75, stiffness=400`) and `180ms` container scroll color transition.
- **MorphingProgressIconButton**: Exact `46dp` button morphing from circle (`23dp`) to squircle (`11dp`) on press, with a perimeter progress arc and `1.8s` indeterminate sweep (`0.08 + 0.15 * (1 - cos(2π·phase))`).
- **SearchFab**: `68dp` floating button with spring press scale (`0.92`).
- **SearchSheet**: Animated scrim + desktop panel (`680dp` wide) / mobile sheet with `sort:`, `top:`, `host:`, and `author:` syntax.

## Release Performance Profile

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = "symbols"
```

## Build & Run

```sh
# Run unit tests (core + audio)
cargo test -p dawngasm-core -p dawngasm-audio

# Desktop (Windows, Linux, macOS) with native audio
cargo build --release -p dawngasm-app --features hardware-audio
cargo run --release -p dawngasm-app --features hardware-audio

# Android (via cargo-ndk / gradle)
cargo ndk -t arm64-v8a -o ../app/src/main/jniLibs build --release -p dawngasm-app --lib --features hardware-audio

# iOS (staticlib for Xcode / Swift wrapper)
cargo build --release --target aarch64-apple-ios -p dawngasm-app --lib --features hardware-audio
```
