#!/bin/sh
# Print true if the release archive changed between <base> and <head>.
# Ignore version bumps and files that cannot affect the archive.
set -eu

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

paths=$(git diff --name-only --no-renames "$base" "$head")
while IFS= read -r path; do
    case $path in
        THIRD_PARTY_LICENSES.md) ;;
        '' | docs/* | assets/site/* | tests/* | *.md | .gitignore | .github/workflows/ci.yml | scripts/build-icons.py)
            continue ;;
        .github/workflows/windows-install.yml | scripts/windows/test-bootstrap.ps1 | scripts/release-changes.sh)
            continue ;;
        Cargo.toml | *Cargo.lock | app.rc)
            if [ "$(without_version "$base" "$path")" = "$(without_version "$head" "$path")" ]; then
                continue
            fi
            ;;
    esac
    echo "$path changed since $base" >&2
    echo true
    exit 0
done <<EOF
$paths
EOF
echo false
