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
Version: 0.1.0~d2.8
Architecture: amd64
Maintainer: Local Keyboard Test <keyboard@localhost>
Depends: ibus, libibus-1.0-5, libglib2.0-0t64, libc6 (>= 2.39), libgcc-s1
Description: Local Cangjie and English test engine for IBus
 Requires private dictionary preparation with desktop/install.sh.
CONTROL
install -Dm755 target/release/keyboard-ibus "$stage/usr/libexec/keyboard-test-engine"
strip "$stage/usr/libexec/keyboard-test-engine"
cat >"$stage/usr/libexec/keyboard-test" <<'LAUNCH'
#!/bin/sh
export KEYBOARD_NO_ASPELL=1
exec /usr/libexec/keyboard-test-engine "$@"
LAUNCH
chmod 755 "$stage/usr/libexec/keyboard-test"
install -Dm644 desktop/keyboard-test.xml "$stage/usr/share/ibus/component/keyboard-test.xml"
dpkg-deb --root-owner-group --build "$stage" target/ibus-keyboard-test_amd64.deb
