#!/bin/bash
# 只在獨立 Wayland 顯示上執行；--probe 不需要測試引擎。
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != --inside ]]; then
    [[ $# == 0 || ${1:-} == --memory-deferred || ${1:-} == --deferred || ${1:-} == --memory || ( $# == 1 && $1 == --probe ) ]] || exit 2
    root=$(mktemp -d /tmp/kbd-gtk.XXXXXXXX)
    trap 'rm -rf -- "$root"' EXIT
    # 不載入桌面服務目錄，避免 Shell 自動啟動行事曆等服務。
    cat >"$root/bus.conf" <<BUS
<busconfig><type>session</type><listen>unix:path=$root/bus</listen>
<policy context="default"><allow own="*"/><allow send_destination="*"/>
<allow receive_sender="*"/></policy></busconfig>
BUS
    env -i PATH=/usr/bin:/bin LANG=C.UTF-8 HOME="$root" XDG_RUNTIME_DIR="$root" \
        DBUS_SYSTEM_BUS_ADDRESS="unix:path=$root/bus" GSETTINGS_BACKEND=memory \
        NO_AT_BRIDGE=1 GIO_USE_VFS=local LIBGL_ALWAYS_SOFTWARE=1 \
        timeout -k 3 45 dbus-run-session --config-file="$root/bus.conf" -- \
        bash desktop/gtk-test.sh --inside "$@"
    exit
fi
shift
[[ $HOME == /tmp/kbd-gtk.???????? && $XDG_RUNTIME_DIR == "$HOME" && -S $HOME/bus ]]
gnome-shell --mode=initial-setup --headless --virtual-monitor 1024x768 --no-x11 --sm-disable \
    --wayland-display=kbd >"$HOME/shell.log" 2>&1 &
pid=$!
cleanup() {
    if (( $? )); then tail -5 "$HOME/shell.log"; fi
    kill "$pid" 2>/dev/null || :
    wait "$pid" || :
}
trap cleanup EXIT
export WAYLAND_DISPLAY="$HOME/kbd" GDK_BACKEND=wayland GTK_IM_MODULE=ibus
for i in {1..100}; do
    [[ -S $WAYLAND_DISPLAY ]] && break
    kill -0 "$pid" || exit 1
    sleep .05
done
[[ -S $WAYLAND_DISPLAY ]]
gdbus wait --session --timeout 5 org.gnome.Mutter.RemoteDesktop
cmd=(/usr/bin/python3 -I "$PWD/desktop/test_gtk.py" "$WAYLAND_DISPLAY")
if [[ ${1:-} == --probe ]]; then
    "${cmd[@]}" --probe
else
    case ${1:-} in
        --deferred) desktop/test-install.sh gtk-deferred "${cmd[@]}";;
        --memory-deferred) desktop/test-install.sh gtk-memory-deferred "${cmd[@]}";;
        --memory) desktop/test-install.sh gtk "${cmd[@]}";;
        *) desktop/isolated.sh "${cmd[@]}";;
    esac
fi
