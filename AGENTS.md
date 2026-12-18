# AltTabio contributor rules

## Architecture

- Switcher behavior stays outside platform code. Win32 callbacks translate input into bounded application events. Keep rendering, enumeration, file I/O, logging, and blocking work out of callbacks.
- The library crate (`src/alttabio.rs`, `#![forbid(unsafe_code)]`) carries the platform-independent logic and tests. The bin-only modules declared in `src/main.rs` are the native adapters and keep only tests that need Win32.

## Verification and lints

- Verify every Rust change with `cargo fmt -- --check`, `cargo clippy --quiet --all-targets -- -D warnings`, and `cargo test --quiet`. Prefer `--quiet` on all cargo invocations; only failures matter, don't echo successful build output.
- Encode recurring corrections as Clippy rules (`Cargo.toml`, `clippy.toml`) or tests (`tests/`) instead of adding notes here or inline comments in `src/`.

## Win32

- Windows callbacks must catch and contain panics — never unwind across `extern "system"`.
- Owned handles release exactly once; borrowed `HWND` values are never destroyed. Pair COM/WinRT init and uninit on the same thread through an owning guard.
- Enable only the `windows` crate features the code actually uses. New dependencies (UI framework, async runtime, allocator, logging stack) need a measured justification.

## Build gotchas

- Close AltTabio before compiling or testing — a running instance locks build artifacts.

## Git

- Commit only changes made for the current task; stage individual hunks when a file mixes unrelated work. Commit completed slices promptly after verification passes.
