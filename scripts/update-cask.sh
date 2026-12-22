#!/usr/bin/env bash
# Points the Homebrew cask at a published release.
# Usage: update-cask.sh <tag, e.g. v0.5.1> <path to noto-notes.rb>
# Needs `gh` with read access to the release (GH_TOKEN in CI).
set -euo pipefail

tag="$1"
cask="$2"
version="${tag#v}"
repo="${GITHUB_REPOSITORY:-batuhanbaybas/noto}"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT

gh release download "$tag" --repo "$repo" --dir "$dir" --pattern '*.dmg'

sha() {
  local file="$dir/noto_${version}_$1.dmg"
  [ -f "$file" ] || { echo "missing $file" >&2; exit 1; }
  if command -v sha256sum >/dev/null; then sha256sum "$file"; else shasum -a 256 "$file"; fi | cut -d' ' -f1
}

arm="$(sha aarch64)"
intel="$(sha x64)"

VERSION="$version" ARM="$arm" INTEL="$intel" perl -pi -e '
  s/^(\s*version )"[^"]*"/$1"$ENV{VERSION}"/;
  s/^(\s*sha256 arm:\s+)"[^"]*"/$1"$ENV{ARM}"/;
  s/^(\s*intel:\s+)"[0-9a-f]{64}"/$1"$ENV{INTEL}"/;
' "$cask"

# Fail loudly if the cask layout changed and something was not replaced.
for value in "\"$version\"" "\"$arm\"" "\"$intel\""; do
  grep -qF "$value" "$cask" || { echo "cask was not updated: $value" >&2; exit 1; }
done
