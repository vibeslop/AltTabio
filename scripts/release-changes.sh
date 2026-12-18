#!/usr/bin/env bash
# Print true if the release archive changed between <base> and <head>.
# Ignore version bumps and files that cannot affect the archive.
set -euo pipefail
export LC_ALL=C

base=$1
head=$2
for ref in "$base" "$head"; do
    git rev-parse --quiet --verify "$ref^{commit}" > /dev/null || { echo "Unknown ref: $ref" >&2; exit 2; }
done

# The file at a ref with the app's own version blanked, so a bump compares equal.
without_version() {
    git show "$1:$2" 2>/dev/null | case $2 in
        Cargo.toml) awk '/^\[/ { package = ($0 == "[package]") }
            package && /^version = / { $0 = "version = \"\"" } { print }' ;;
        *Cargo.lock) awk 'previous == "name = \"alttabio\"" && /^version = / { $0 = "version = \"\"" }
            { print; previous = $0 }' ;;
        app.rc) sed -E -e 's/^([[:space:]]*(FILEVERSION|PRODUCTVERSION)[[:space:]]).*/\1/' \
            -e 's/("(FileVersion|ProductVersion)", ").*/\1"/' ;;
        *) cat ;;
    esac
}

affects_archive() {
    local path=$1
    case $path in
        THIRD_PARTY_LICENSES.md) return 0 ;;
        docs/* | assets/site/* | tests/* | *.md | .gitignore | .github/workflows/ci.yml | scripts/build-icons.py)
            return 1 ;;
        tools/windows-setup/* | .github/workflows/pages.yml)
            return 1 ;;
        .github/workflows/windows-install.yml | scripts/windows/test-bootstrap.ps1 | scripts/release-changes.sh)
            return 1 ;;
        Cargo.toml | *Cargo.lock | app.rc)
            [ "$(without_version "$base" "$path")" != "$(without_version "$head" "$path")" ] ;;
        *) return 0 ;;
    esac
}

git diff --name-only --no-renames -z "$base" "$head" -- | {
    changed=false
    while IFS= read -r -d '' path; do
        if [ "$changed" = false ] && affects_archive "$path"; then
            printf '%q changed since %s\n' "$path" "$base" >&2
            changed=true
        fi
    done
    echo "$changed"
}
