#!/usr/bin/env bash
set -euo pipefail

script=$(cd "$(dirname "$0")/.." && pwd)/scripts/release-changes.sh
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
git config user.name Test
git config user.email test@example.invalid
git config core.quotePath true
git config core.autocrlf false
git config commit.gpgSign false

check() {
    local expected=$1 actual
    git add -A
    git commit -qm "$2"
    actual=$(bash "$script" HEAD^ HEAD)
    if [ "$actual" != "$expected" ]; then
        printf '%s: expected %s, got %s\n' "$2" "$expected" "$actual" >&2
        exit 1
    fi
}

mkdir docs src
printf '[package]\nversion = "1.0.0"\n' > Cargo.toml
git add Cargo.toml
git commit -qm base

touch "docs/安装 指南.html" "docs/Getting started.html"
check false "documentation with quoted paths"
mkdir -p tools/windows-setup .github/workflows
touch tools/windows-setup/Setup.cs .github/workflows/pages.yml
check false "website installer outside the signed Windows archive"
printf '[package]\nversion = "1.0.1"\n' > Cargo.toml
check false "version bump alone"
printf '[dependencies]\nexample = "1"\n' >> Cargo.toml
check true "dependency change"
touch THIRD_PARTY_LICENSES.md
check true "bundled license"
touch README.md src/main.rs
check true "source and documentation"
git mv src/main.rs docs/example.rs
check true "source moved into documentation"
