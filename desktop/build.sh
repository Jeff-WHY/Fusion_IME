#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --offline --release --lib
sdk=${SDK:-target/d1-sdk/usr}
inc=(-I"$sdk/include/ibus-1.0" -I"$sdk/include/glib-2.0" -I"$sdk/lib/$(gcc -dumpmachine)/glib-2.0/include")
gcc -Wall -Werror -O2 "${inc[@]}" -c desktop/ibus.c -o target/ibus.o
rustc --edition 2024 -O -D warnings desktop/bridge.rs --extern keyboard=target/release/libkeyboard.rlib -L dependency=target/release/deps $(printf -- "-Ldependency=%s " target/release/build/*/*/out) -C link-arg=target/ibus.o -C link-arg=-l:libibus-1.0.so.5 -C link-arg=-l:libgobject-2.0.so.0 -C link-arg=-l:libglib-2.0.so.0 -o target/release/keyboard-ibus
