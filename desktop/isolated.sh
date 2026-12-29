#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${1:-} != --private ]]; then
    root=$(mktemp -d /tmp/keyboard-test.XXXXXXXX)
    trap 'rm -rf -- "$root"' EXIT
    display=
    if [[ ${WAYLAND_DISPLAY:-} == /* ]]; then display=$WAYLAND_DISPLAY; fi
    env -i HOME="$root" XDG_RUNTIME_DIR="$root" PATH=/usr/bin:/bin LANG=C.UTF-8 \
        WAYLAND_DISPLAY="$display" GSETTINGS_BACKEND=memory GTK_IM_MODULE=ibus \
        KEYBOARD_ISOLATED=1 KEYBOARD_NO_ASPELL=1 GIO_USE_VFS=local IBUS_ADDRESS="unix:path=$root/ibus.sock" \
        dbus-run-session -- "$PWD/desktop/isolated.sh" --private "$@"
    exit
fi
shift
[[ $KEYBOARD_ISOLATED == 1 && $HOME == /tmp/keyboard-test.* && $IBUS_ADDRESS == "unix:path=$HOME/ibus.sock" ]] || exit 2
mkdir "$HOME/components"
export IBUS_COMPONENT_PATH="$HOME/components"
ibus-daemon --panel=disable --config=disable --emoji-extension=disable --cache=none --address="$IBUS_ADDRESS" & daemon=$!
trap 'kill ${engine:-} "$daemon" 2>/dev/null || :; wait || :' EXIT
for i in {1..100};do [[ -S $HOME/ibus.sock ]] && break; sleep .05;done
[[ -S $HOME/ibus.sock ]]
target/release/keyboard-ibus >"$HOME/status" & engine=$!
for i in {1..200};do grep -q ready "$HOME/status" && break;kill -0 "$engine"; sleep .05;done
grep -q ready "$HOME/status"
/usr/bin/python3 -c 'from gi import require_version; require_version("IBus","1.0"); from gi.repository import IBus; IBus.init(); b=IBus.Bus.new(); assert b.set_global_engine("keyboard-test")'
export TEST_ENGINE_PID=$engine
timeout 120 "$@"
