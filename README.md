<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/svg/lockup-horizontal-color-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo/svg/lockup-horizontal-color.svg" />
    <img alt="Mise" src="assets/logo/svg/lockup-horizontal-color.svg" width="220" />
  </picture>
</p>

<p align="center">
  <strong>A pure-native, local-first personal cookbook &amp; AI chef app</strong><br />
  Built with Rust 2024 &amp; <a href="../ironside">Ironside</a> · Zero WebView / Zero DOM · macOS &amp; iOS first
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh.md">简体中文</a>
</p>

---

## Key Features

- **Local-First Single Source of Truth**: Local SQLite (`SAVEPOINT` atomic writes) stores all recipes, collections, and cook logs; field-level HLC-LWW incremental sync with push-then-ack outbox converges offline edits deterministically without conflict copies.
- **Dual-State Ingredients & Live Servings Scaling**: Structured numeric ingredient lines scale dynamically to any target serving count (`scale_ingredients`) while preserving free-form seasoning notes (e.g. "a pinch", "to taste") without mutating the stored recipe.
- **Copy-on-Write Provenance & Isolated `CookLog`**: Forked, imported, or AI-generated recipes are independent owned copies linked via `RecipeOrigin`; cooking notes append to an isolated `CookLog` timeline without dirtying the parent recipe.
- **Immersive Cooking & Persistent Timer Tray**: Multi-dish `CookSession` orchestration, hands-free step-by-step paging (`PagedArrows`), curved dial timer setup (`ArcDial`), concurrent `CookingTimer` instances, and a global timer tray visible across all screens.
- **AI `RecipeDraft` Approval Guard**: Any recipe proposed by an AI chef or agent is staged as a `RecipeDraft` and requires explicit human confirmation or `Approval` before writing to the personal library.
- **Portable `.mise` Archives & Content-Addressed Media**: Images are stored outside SQLite by SHA-256 `MediaId` (normalized to `<= 2048px`, deduplicated, reachability-GC'd); bidirectional `.mise` ZIP (path-traversal safe + CRC-32 verified) and Markdown import/export.
- **Warm Editorial Native UI**: Adaptive Light (Warm Paper `#F8F4EC` + Terracotta `#C25938`) and Warm Charcoal Dark (`#1B1917`), GPU-rendered browsing and cooking views, 6 unified `.native()` OS form controls, and 20 reusable `mise-ui` controls.

---

## Workspace Architecture

Mise follows a strictly unidirectional five-layer Cargo workspace: shared Rust core & UI libraries (`crates/`), split platform shells (`apps/`), OS ecosystem adapters (`platforms/`), and internal tooling (`tools/`):

| Path | Crate | Responsibility |
| :--- | :--- | :--- |
| `crates/core` | `mise-core` | Pure domain models (`Recipe`, `IngredientLine`, `CookStep`, `CookLog`, `CookSession`, `CookingTimer`, `RecipeDraft`, HLC, and hexagonal ports `SyncTransport` / `AiProvider` / `PlatformCapabilities`); zero SQLite, UI, or network dependencies |
| `crates/store` | `mise-store` | Local SQLite persistence (`MiseStore`), field-level HLC-LWW sync engine (`sync/`), SHA-256 external media store (`MediaStore`), and `.mise` ZIP / Markdown codecs (`bundle/`) |
| `crates/kernel` | `mise-kernel` | Headless semantic kernel (`MiseKernelApp`) with JSON Schema Draft 2020-12 typed `Action`s, 8-family `SemanticTree`, and AI `Approval` guard |
| `crates/plugins` | `mise-plugins` | Sandboxed plugin host (`MisePluginHost`), extension points, and official `CookLikeHOC` importer |
| `crates/runtime` | `mise-runtime` | Headless cross-platform application runtime (`MiseRuntime`) assembling `AgentKernel` + `MisePluginHost` + `PlatformCapabilities`, unified human action dispatch, 1s timer ticks, and JSON native intent/sync bridge |
| `crates/ui` | `mise-ui` | Domain-agnostic GPU-rendered UI controls (`charts`, `inputs`, `surfaces`, `overlays`, and more; see [crates/ui/README.md](crates/ui/README.md)) |
| `crates/features` | `mise-features` | Shared cross-platform business UI features, editorial Light/Dark Design Tokens, built-in dish texture registry, and shared multi-column grid + two-pane Master-Detail adaptive primitives |
| `apps/desktop` | `mise-desktop` | macOS / desktop native workspace shell (persistent sidebar, 2–3 column photo grid, Master-Detail split toggle, `WinitHost` + Metal GPU + AppKit `.native()` + compile-time OS slice) |
| `apps/mobile/shell` | `mise-mobile-shell` | Touch-first mobile UI shell (iPhone 4-Tab bottom bar + Large Title; iPad landscape two-pane Master-Detail; zero `winit`, zero C-ABI symbols) |
| `apps/mobile/ffi` | `mise-mobile-ffi` | Mobile `staticlib` C-ABI bridge (strictly zero `winit`, zero WebView/DOM dependencies) |
| `apps/mobile/ios` & `platforms/apple/MiseAppleKit` | Xcode Project + SwiftPM | Thin iOS launcher + dual-platform (iOS 16+ / macOS 13+) `MiseAppleKit` Swift Package (`MiseAppleCapabilities`, `CloudKitSyncTransport`, `AppIntents`, and live SQLite `MiseRustBridge`) |
| `apps/cli` | `mise-cli` | Standalone CLI & MCP `2026-07-28` server powered by `mise-runtime` |
| `tools/visual-audit` | `mise-visual-audit` | Headless 2x Retina visual audit screenshot renderer covering Desktop, iPhone, and iPad landscape |

---

## Getting Started

### Prerequisites

- Rust `1.85+` (Edition 2024; see [rust-toolchain.toml](rust-toolchain.toml))
- Local sibling `../ironside` checkout (`v0.6.0`, referenced via path dependencies in `Cargo.toml`)
- macOS + Xcode & iOS Simulator runtime for iOS builds

### Run Desktop (macOS / Desktop)

```bash
# Development build (dependencies are compiled with opt-level = 3 via Cargo.toml)
cargo run -p mise-desktop --offline

# Full release build
cargo run -p mise-desktop --release --offline
```

### Build & Run on iOS Simulator

```bash
# Build iOS Simulator static library and Xcode project
bash apps/mobile/ios/build-ios.sh --sim --debug

# Launch in iOS Simulator
bash apps/mobile/ios/run-sim.sh
```

---

## Visual QA & Quality Gates

### Design System Audit & 2x Retina Screenshots (`mdsg`)

```bash
# Deterministic design-token static audit (flags hardcoded colors/sizes/spacing/radii)
skills/mise-design/scripts/mdsg --json audit run

# Full loop: static audit + UI/shell unit tests + headless GPU 2x Retina desktop/iPhone/iPad screenshots
skills/mise-design/scripts/mdsg --json check --out .scratch/visual-audit
```

### Pre-Commit Quality Gates

```bash
# 1. Format check
cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-plugins -p mise-runtime -p mise-ui -p mise-features -p mise-cli -p mise-desktop -p mise-mobile-shell -p mise-mobile-ffi -p mise-visual-audit -- --check

# 2. Zero-warning Clippy & full workspace tests
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline

# 3. Mobile FFI dependency audit (no winit / WebView / Web DOM)
! cargo tree -p mise-mobile-ffi --edges normal --offline | grep -Eq "\b(winit|web-sys|wasm-bindgen|js-sys|wry)\b"
```

---

## Documentation

- **Project Context**: [CONTEXT.md](CONTEXT.md)
- **Domain Glossary**: [GLOSSARY.md](GLOSSARY.md)
- **V1 Foundation Spec**: [docs/specs/v1-mise-foundation.md](docs/specs/v1-mise-foundation.md)
- **Architecture Decision Records (ADRs)**: [docs/adr/](docs/adr/)
- **Cross-Platform Design System**: [docs/designs/DESIGN.md](docs/designs/DESIGN.md)
- **Reusable UI Controls (`mise-ui`)**: [crates/ui/README.md](crates/ui/README.md)
- **Brand Mark Guidelines**: [assets/logo/README.md](assets/logo/README.md)

---

## License

MITNC-1.1
