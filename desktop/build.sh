#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --offline --release --lib --bin keyboard
if [[ -z ${SDK:-} ]] && command -v pkg-config >/dev/null && pkg-config --exists ibus-1.0 glib-2.0 gobject-2.0 2>/dev/null; then
    read -ra inc <<<"$(pkg-config --cflags ibus-1.0 glib-2.0 gobject-2.0)"
    read -ra libs <<<"$(pkg-config --libs ibus-1.0 glib-2.0 gobject-2.0)"
else
    sdk=${SDK:-target/d1-sdk/usr}
    inc=(-I"$sdk/include/ibus-1.0" -I"$sdk/include/glib-2.0" -I"$sdk/lib/$(gcc -dumpmachine)/glib-2.0/include")
    libs=(-l:libibus-1.0.so.5 -l:libgobject-2.0.so.0 -l:libglib-2.0.so.0)
fi
link=()
for flag in "${libs[@]}"; do link+=(-C "link-arg=$flag"); done
gcc -Wall -Werror -O2 "${inc[@]}" -c desktop/ibus.c -o target/ibus.o
for dir in target/release/build/*/*/out; do [[ ! -d $dir ]] || link+=("-Ldependency=$dir"); done
rustc --edition 2024 -O -D warnings desktop/bridge.rs --extern keyboard=target/release/libkeyboard.rlib -L dependency=target/release/deps -C link-arg=target/ibus.o "${link[@]}" -o target/release/keyboard-ibus
