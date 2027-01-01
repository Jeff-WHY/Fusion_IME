#!/usr/bin/env bash
# 從目前工作樹複製建置輸入到隔離目錄，絕不覆蓋既有 d2.4 二進制及套件。
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d "$root/target/fusion.XXXXXXXX")
cp -R src desktop research Cargo.toml Cargo.lock rust-toolchain.toml policy.conf "$work/"
ln -s "$root/data" "$work/data"
cd "$work"
export SDK="${SDK:-$root/target/d1-sdk/usr}" CARGO_TARGET_DIR="$work/target"
# 僅更改臨時測試包的版本以免誤認為原有 d2.4。
sed -i 's/^Version: .*/Version: 0.1.0~fusion-test/' desktop/package.sh
desktop/package.sh
printf '隔離建置：%s\n' "$work"
