#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != --private ]]; then
    root=$(mktemp -d /tmp/keyboard-test.XXXXXXXX)
    trap 'rm -rf -- "$root"' EXIT
    env -i WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-}" HOME="$root" XDG_RUNTIME_DIR="$root" PATH=/usr/bin:/bin LANG=C.UTF-8 \
        GSETTINGS_BACKEND=memory GIO_USE_VFS=local KEYBOARD_ISOLATED=1 \
        IBUS_ADDRESS="unix:path=$root/ibus.sock" dbus-run-session -- "$PWD/desktop/test-install.sh" --private "$@"
    exit
fi
[[ $KEYBOARD_ISOLATED == 1 && $HOME == /tmp/keyboard-test.???????? && $IBUS_ADDRESS == "unix:path=$HOME/ibus.sock" ]]
desktop/install.sh prepare
if [[ ${2:-} == deferred || ${2:-} == gtk-deferred || ${2:-} == gtk-memory-deferred ]]; then touch "$HOME/.local/share/keyboard-test/deferred-space";fi
if [[ ${2:-} == gtk || ${2:-} == gtk-memory-deferred ]]; then touch "$HOME/.local/share/keyboard-test/enable-recent";fi
case ${2:-} in
  memory|all|none|memory-deferred)
    base="$HOME/.local/share/keyboard-test"
    touch "$base/enable-recent"
    export PRED_TEST="$2"
    case $2 in
      all) sed -i 's/shortcut_scope=chinese_only/shortcut_scope=all_languages/' "$base/policy.conf";;
      none) sed -i 's/shortcut=shift/shortcut=none/;s/prediction.tab=true/prediction.tab=false/' "$base/policy.conf";;
      memory-deferred) touch "$base/deferred-space";;
    esac;;
esac
dpkg-deb -x target/ibus-keyboard-test_amd64.deb "$HOME/pkg"
export IBUS_COMPONENT_PATH="$HOME/pkg/usr/share/ibus/component"
sed -i "s|/usr/libexec/|$HOME/pkg/usr/libexec/|g" "$HOME/pkg/usr/share/ibus/component/keyboard-test.xml" "$HOME/pkg/usr/libexec/keyboard-test"
ibus-daemon --panel=disable --config=disable --emoji-extension=disable --cache=none --address="$IBUS_ADDRESS" & daemon=$!
trap 'kill "$daemon" 2>/dev/null || :; wait || :' EXIT
for i in {1..100}; do [[ -S $HOME/ibus.sock ]] && break; sleep .05; done
ibus list-engine | grep keyboard-test
/usr/bin/python3 -c 'from gi import require_version; require_version("IBus","1.0"); from gi.repository import IBus; IBus.init(); bus=IBus.Bus.new(); assert bus.set_global_engine("keyboard-test")'
ibus engine
if [[ ${2:-} == gtk-deferred || ${2:-} == gtk-memory-deferred ]];then shift 2; DEFER_TEST=1 timeout 40 "$@"
elif [[ ${2:-} == gtk ]];then shift 2; timeout 40 "$@"
elif [[ ${2:-} == deferred ]];then
    DEFER_TEST=1 timeout 30 /usr/bin/python3 desktop/test_bus.py BusCases.test_deferred BusCases.test_r7 BusCases.test_shift_space_rollover
elif [[ ${2:-} == none ]];then
    timeout 30 /usr/bin/python3 desktop/test_bus.py BusCases.test_prediction BusCases.test_mouse
elif [[ ${2:-} == all || ${2:-} == memory-deferred ]];then
    timeout 30 /usr/bin/python3 desktop/test_bus.py BusCases.test_prediction BusCases.test_r7 BusCases.test_shift_space_rollover
elif [[ ${2:-} == memory ]];then
    timeout 30 /usr/bin/python3 desktop/test_bus.py BusCases.test_recent BusCases.test_prediction BusCases.test_mouse BusCases.test_revision BusCases.test_punctuation BusCases.test_r7 BusCases.test_shift_space_rollover
    desktop/install.sh clear
    [[ ! -e $HOME/.local/share/keyboard-test/recent.tsv.v2 ]]
else
    timeout 90 /usr/bin/python3 desktop/test_bus.py
    [[ ! -e $HOME/.local/share/keyboard-test/recent.tsv.v2 ]]
fi
