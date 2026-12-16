#!/usr/bin/env bash
# Run in the checkout after cargo build --locked --release.
set -euo pipefail
host=$(rustc -vV | awk '/^host:/ { print $2 }')
version=$(awk -F '"' '/^version =/ {print $2; exit}' Cargo.toml)
binary=mcp-lens
case "$host" in
  x86_64-pc-windows-msvc) binary=mcp-lens.exe ;;
  aarch64-apple-darwin|x86_64-apple-darwin|aarch64-unknown-linux-gnu|x86_64-unknown-linux-gnu) ;;
  *) echo "Unexpected platform $host" >&2; exit 1 ;;
esac
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p target/dist
archive="target/dist/mcp-lens-v$version-$host.tar.gz"
cp "target/release/$binary" "$stage/"
git archive HEAD LICENSE README.md CHANGELOG.md CONTRIBUTING.md ROADMAP.md SECURITY.md CODE_OF_CONDUCT.md docs fixtures | tar -xf - -C "$stage"
tar -czf "$archive" -C "$stage" .
mkdir "$stage/check"
tar -xzf "$archive" -C "$stage/check"
cli="$stage/check/$binary"
test "$("$cli" --version)" = "mcp-lens $version"
"$cli" check fixtures/valid/search.json --strict
"$cli" check - --format json < fixtures/edge-cases/tree.json
status=0
"$cli" check fixtures/invalid/delete.json || status=$?
test "$status" = 1
cd target/dist
if command -v sha256sum >/dev/null; then
  sha256sum "${archive##*/}" > "${archive##*/}.sha256"
else
  shasum -a 256 "${archive##*/}" > "${archive##*/}.sha256"
fi
