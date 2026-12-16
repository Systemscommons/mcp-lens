#!/usr/bin/env bash
set -euo pipefail
run=${1:?Supply the successful CI run ID}
test -z "$(git status --porcelain)"
sha=$(git rev-parse HEAD)
test "$(gh run view "$run" --json name,event,headBranch,headSha,conclusion --jq '[.name,.event,.headBranch,.headSha,.conclusion]|join(" ")')" = "CI push main $sha success"
version=$(awk -F '"' '/^version =/ {print $2; exit}' Cargo.toml)
out="target/release-$run"
mkdir -p target
mkdir "$out"
gh run download "$run" --pattern 'release-*' --dir "$out/downloads"
for asset in "$out"/downloads/release-*/*.tar.gz{,.sha256}; do
  test -f "$asset"
  test ! -e "$out/${asset##*/}"
  mv "$asset" "$out/"
done
gh run download "$run" --name build-provenance --dir "$out"
for archive in "$out"/*.tar.gz; do
  python3 scripts/verify_archive.py "$archive"
  gh attestation verify "$archive" --repo Systemscommons/mcp-lens --bundle "$out/provenance.json" --signer-workflow Systemscommons/mcp-lens/.github/workflows/ci.yml --source-digest "$sha" --source-ref refs/heads/main --deny-self-hosted-runners
done
cd "$out"
for host in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
  file="mcp-lens-v$version-$host.tar.gz"
  digest=$(shasum -a 256 "$file")
  expected=$(sed 's/ \*/  /' "$file.sha256" | tr -d '\r')
  test "$digest" = "$expected"
  echo "$digest" >> SHA256SUMS
done
shasum -a 256 -c SHA256SUMS
echo "Verified $sha in $out"
