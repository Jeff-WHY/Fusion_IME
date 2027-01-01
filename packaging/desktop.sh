#!/usr/bin/env bash
# Build test artifacts from a clean checkout; never package a populated data directory.
set -euo pipefail
cd "$(dirname "$0")/.."
desktop/package.sh
stage=$(mktemp -d target/verify.XXXXXXXX)
deb=target/ibus-keyboard-test_amd64.deb
[[ $(dpkg-deb -f "$deb" Version) == '0.1.0~d2.8+p1' ]]
dpkg-deb -x "$deb" "$stage/deb"
python3 tests/package.py "$stage/deb"
arch=$(arch/prepare.sh)
(cd "$arch" && sha256sum -c <(sed -n "s/^sha256sums=('\\([a-f0-9]\\{64\\}\\)')$/\\1  fusion-src.tar/p" PKGBUILD))
mkdir "$stage/artifacts"
cp "$deb" "$stage/artifacts/"
tar --owner=0 --group=0 -czf "$stage/artifacts/Fusion-Arch-x86_64-source.tar.gz" \
    -C "$arch" PKGBUILD fusion-src.tar -C "$PWD/arch" SETUP{,.en}.md
(cd "$stage/artifacts" && sha256sum *.deb *.tar.gz >SHA256SUMS)
echo "$stage/artifacts"
