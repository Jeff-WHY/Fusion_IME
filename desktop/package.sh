#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(dpkg --print-architecture) == amd64 ]]
desktop/build.sh
stage=$(mktemp -d target/package.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
chmod 755 "$stage"
mkdir "$stage/DEBIAN"
cat >"$stage/DEBIAN/control" <<'CONTROL'
Package: ibus-keyboard-test
Version: 0.1.0~d2.8+p1
Architecture: amd64
Maintainer: Local Keyboard Test <keyboard@localhost>
Recommends: curl, ca-certificates
Depends: ibus, libibus-1.0-5, libglib2.0-0t64, libc6 (>= 2.39), libgcc-s1
Description: Local Cangjie and English test engine for IBus
 Run fusion-setup as a normal user before selecting this engine.
CONTROL
desktop/stage.sh "$stage"
strip "$stage/usr/libexec/keyboard-test-engine" "$stage/usr/lib/ibus-keyboard-test/keyboard"
dpkg-deb --root-owner-group --build "$stage" target/ibus-keyboard-test_amd64.deb
