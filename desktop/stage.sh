#!/usr/bin/env bash
# 共用 Arch / Debian 封裝；不執行安裝、下載或啟用。
set -euo pipefail
cd "$(dirname "$0")/.."
root=${1:?staging root}
[[ -d $root && $root != / ]]
lib=/usr/lib/ibus-keyboard-test
doc=$root/usr/share/doc/ibus-keyboard-test
install -Dm755 target/release/keyboard "$root$lib/keyboard"
install -Dm644 research/sources.tsv "$root$lib/research/sources.tsv"
install -Dm755 desktop/fusion-setup "$root/usr/bin/fusion-setup"
install -Dm755 target/release/keyboard-ibus "$root/usr/libexec/keyboard-test-engine"
cat >"$root/usr/libexec/keyboard-test" <<'LAUNCH'
#!/bin/sh
export KEYBOARD_NO_ASPELL=1
exec /usr/libexec/keyboard-test-engine "$@"
LAUNCH
chmod 755 "$root/usr/libexec/keyboard-test"
install -Dm644 desktop/keyboard-test.xml "$root/usr/share/ibus/component/keyboard-test.xml"
install -Dm644 LICENSE "$doc/copyright"
printf '\nUses system glibc, IBus, GLib/GObject (LGPL); see THIRD_PARTY_NOTICES.en.md and LICENSES/LGPL-2.1.txt.\n' >>"$doc/copyright"
install -m644 LICENSE THIRD_PARTY_NOTICES{,.en}.md DICTIONARY_SOURCES{,.en}.md LICENSING{,.en}.md "$doc/"
install -Dm644 research/sources.tsv "$doc/research/sources.tsv"
while read -r file; do install -Dm644 "LICENSES/$file" "$doc/LICENSES/$file"; done <packaging/licenses.list
