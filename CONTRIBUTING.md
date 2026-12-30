# Contributing to AltTabio

The rules for code changes live in [AGENTS.md](AGENTS.md), including where code goes and which checks a change must pass. This file covers building and releasing.

## Building

Build on Windows with the MSVC build tools and the Rust version pinned in `rust-toolchain.toml`. Close AltTabio before compiling or testing because the running app locks its executable.

```powershell
cargo fmt -- --check
cargo clippy --quiet --all-targets -- -D warnings
cargo test --quiet
cargo build --release --quiet
```

The release executable must be written to this checkout's `target\release\AltTabio.exe`; override `CARGO_TARGET_DIR` if it points elsewhere. `cargo run -- --preview` shows the overlay without installing global hooks.

### Experimental size benchmark

Use the pinned MSVC toolchain for releases. This local x64 benchmark uses Cargo’s experimental [`build-std`](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std) feature. It keeps panic unwinding so native callbacks can catch panics, but omits standard-library backtrace support.

Put [LLVM-MinGW 20261215](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261215) on `PATH` and leave `ALTTABIO_RELEASE` unset.

```sh
rustup toolchain install nightly-2026-12-08 --profile minimal --component rust-src --target x86_64-pc-windows-gnullvm
cargo +nightly-2026-12-08 build --quiet --locked --target x86_64-pc-windows-gnullvm --profile release-dev --features dev-manifest --bin AltTabio -Zbuild-std=std,panic_unwind -Zbuild-std-features=panic-unwind,optimize_for_size
```

The executable is `target/x86_64-pc-windows-gnullvm/release-dev/AltTabio.exe`. It runs without elevation and leaves automatic updates disabled. The release workflow continues to use the pinned MSVC toolchain.

## Website download

The [Website workflow](.github/workflows/pages.yml) builds `AltTabioSetup.exe` from the latest published Windows ZIP and its Minisign signature. It checks the embedded archive before deploying the site. The installer checks it again before extraction. The signature covers the ZIP. Windows can still show “Unknown publisher” for the installer.

GitHub Pages deploys from `main` when site or installer files change and when a stable release is published. To rebuild the download, run Website on `main`. It uses the public key and never writes to releases. The direct link keeps PowerShell commands off visitors’ clipboards.

## Releasing

Routine fixes and local builds do not need a version bump. When preparing a release, update the version in `Cargo.toml`, `app.rc`, `docs/index.html`, `docs/product.md` and `docs/llms-full.txt`. Run `cargo check --quiet` and `cargo check --quiet --manifest-path tools/windows-update-signing/Cargo.toml` to refresh both lockfiles.

The version bump can be in the release PR, followed by more fixes under the same unreleased version. Once the PR is merged and the final commit on `main` passes CI, tag that commit `v<version>`. Do not tag the earlier version-bump commit. Use the next patch version for fixes released after a version has been published.

The Release workflow skips tags when only version numbers or files outside the release have changed since the last published Windows archive. Otherwise it builds the Windows x64 archive, signs it with the dedicated Minisign update key, and attaches the archive and its `.zip.minisig` signature to a draft release. Write the release notes before publishing. The installer and updater only see published releases. Preparing signing code or keys does not authorize running the workflow or publishing a release.

Windows MSVC builds link the Visual C++ runtime statically and use the Universal CRT included in Windows 10 and 11. AltTabio still runs without installing the Visual C++ Redistributable.

The Windows release job sets `ALTTABIO_RELEASE=1` at build time to enable the updater. Ordinary source builds leave it unset so they never download over local work. Windows verifies the archive's GitHub asset digest and Minisign signature before extraction, stages only `AltTabio.exe` in a protected folder beside the installation, and uses a helper to replace and restart it once the running copy exits. The Cargo tests exercise native verification, extraction, permissions, replacement, rollback, and readiness deadlines with local fixtures and inert launch mocks. Native permission and desktop tests need an elevated Windows desktop session; no production secrets are needed. See [Windows updater maintenance](docs/windows-updater.md#local-verification) for verification details and the optional live metadata test.

Before publishing a Windows release, manually check Alt+Tab, Shift+Alt+Tab, Win+Tab, opening the switcher over Start and Search, and typing and editing a filter with an AltGr layout. Also verify a real install, update, and relaunch in a disposable Windows VM, starting from the autostart task and using a throwaway release repository or tag. Script mocks and hidden-window tests do not replace these checks.

The app pins `scripts/windows/update-signing.pub`. The `windows-release` GitHub environment admits only `v*` tags and holds `WINDOWS_UPDATE_SIGNING_KEY`, a password-encrypted Minisign secret key box, and `WINDOWS_UPDATE_SIGNING_PASSWORD`. Only the Windows release signing step receives these secrets. PR checks use test keys. Missing secrets or a key that does not match the app pin fail signing before asset upload. The release job also checks both embedded Windows version strings against the tag before packaging.

Keep this Windows key across releases. Its recovery files live under `windows-update/` in the private [vibeslop/release-signing](https://github.com/vibeslop/release-signing/tree/main/windows-update) repository, encrypted with age to the existing maintainer SSH recipients. Restore the same pair into `windows-release`. Do not regenerate it as part of a normal release. Re-encrypt the recovery files when recipients change. See [Windows updater maintenance](docs/windows-updater.md) for recovery, key rotation and the trust boundary.

The updater runs inside the executable using WinHTTP and Windows APIs, with no script interpreter. Its temporary helper runs with a restricted environment. A relaunched GUI process receives a fresh user environment; it does not inherit the helper's restricted or temporary environment.

To rebuild an archive manually, select the same version tag as the workflow ref and the `tag` input. A branch ref fails before draft creation.
