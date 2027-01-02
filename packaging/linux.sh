#!/usr/bin/env bash
# 本機建立可攜測試包；僅取列出的檔案。
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --offline --release --bin keyboard
out=$(mktemp -d target/portable.XXXXXXXX)
mkdir -p "$out/files/"{research,LICENSES}
cp target/release/keyboard policy.conf Start.sh packaging/Download.ps1 docs/install/TESTING{,.en}.md LICENSE THIRD_PARTY_NOTICES{,.en}.md DICTIONARY_SOURCES{,.en}.md LICENSING{,.en}.md "$out/files/"
cp research/sources.tsv "$out/files/research/"
while read -r f; do cp "LICENSES/$f" "$out/files/LICENSES/"; done <packaging/licenses.list
(cd "$out/files" && zip -qr ../keyboard-Linux-x64.zip .)
echo "$out/keyboard-Linux-x64.zip"
