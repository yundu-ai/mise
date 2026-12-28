# `mdsg` CLI Contract (`clig.dev` + `cli-creator`)

## Installation & Invocation

- Direct script: `skills/mise-design/scripts/mdsg`
- Install on PATH: `make -C skills/mise-design install-local` (symlinks into `~/.local/bin/mdsg`, uses Python 3 standard library only)
- Environment overrides: `MISE_REPO_ROOT`, `NO_COLOR`, `MDSG_NO_COLOR`
- Global flags (accepted before or after subcommands): `--json`, `-q/--quiet`, `-v/--verbose`, `--no-color`, `--repo <path>`, `-h/--help`, `-V/--version`

## Stream & Color Policy (`clig.dev`)

- **Default (human)**: formatted text on `stdout`; ANSI color auto-disabled when not a TTY, `NO_COLOR` is non-empty, `TERM=dumb`, or `--no-color` is passed.
- **`--json` (machine)**: pure JSON envelope on `stdout` only; verbose progress and diagnostics go to `stderr` only.
- **Mode**: 100% offline (`auth_required: false`). Never emits credentials.

## Exit Codes

| Code | Meaning |
| :---: | :--- |
| `0` | Success (including empty filtered lists) |
| `2` | CLI usage error or disallowed `raw run` command |
| `3` | Environment / repository root incomplete (`doctor`, missing `cargo`) |
| `4` | Requested target not found (`tokens get`, invalid `--path`) |
| `5` | Audit violation, unit test failure, or render failure |
| `130` | Interrupted via `SIGINT` (Ctrl-C) |

## JSON Envelopes

### Success
```json
{
  "ok": true,
  "command": "tokens get",
  "version": "0.3.0",
  "data": {
    "token": {
      "id": "Space::MD",
      "category": "space",
      "type": "f32",
      "value": "16.0",
      "source": "crates/features/src/theme/tokens.rs"
    }
  }
}
```

### Error
```json
{
  "ok": false,
  "command": "tokens get",
  "version": "0.3.0",
  "error": {
    "code": "token_not_found",
    "message": "Design token 'Space::NOPE' was not found.",
    "suggestion": "Run `mdsg tokens list` to see all valid token IDs (e.g. Space::MD)."
  }
}
```

## Command Surface (`noun + verb`)

| Command | Purpose | Safe / Side Effects |
| :--- | :--- | :--- |
| `mdsg doctor` | Verify repo root, `DESIGN.md`, theme dir, and `cargo` | Read-only |
| `mdsg tokens list [--category ...] [--limit N]` | Discover registered Design Tokens | Read-only |
| `mdsg tokens get <ID>` | Read one exact Design Token by ID | Read-only |
| `mdsg screens list` | Discover Mise screens & Canonical Layouts | Read-only |
| `mdsg audit run [--path ...] [--limit N]` | Deterministic static scan for hardcoded UI literals | Read-only |
| `mdsg screenshots render [--viewport all\|desktop\|mobile] [--out DIR] [-n/--dry-run]` | Render 2x Retina PNG screenshots (returns paths & byte sizes) | Writes PNGs only to `--out` (no-op with `--dry-run`) |
| `mdsg check [--out DIR]` | Product workflow: `audit run` + UI/shell tests (`mise-features`, `mise-desktop`, `mise-mobile-shell`) + `screenshots render` | Writes PNGs only to `--out` |
| `mdsg raw run <cargo-subcmd...>` | Read-only escape hatch (`check`, `clippy`, `metadata`, `test`, `tree`) | Read-only allowlist |
