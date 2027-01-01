#!/usr/bin/env bash
# 在一般帳戶執行。只有 dpkg 安裝或移除時需要管理員權限。
set -euo pipefail
cd "$(dirname "$0")/.."
package=target/ibus-keyboard-test_amd64.deb
base="$HOME/.local/share/keyboard-test"
if [[ $EUID == 0 ]]; then echo '請勿以 sudo 執行整個腳本。' >&2; exit 1; fi
case ${2:-default} in
  default|deferred|verified) ;;
  *) echo '第二參數：deferred 或 verified' >&2; exit 2;;
esac
case ${1:-install} in
  remove)
    sudo dpkg --remove ibus-keyboard-test
    echo "已移除引擎，保留 $base。請登出再登入。"; exit;;
  clear)
    [[ ! -L $base ]] || exit 1
    rm -f -- "$base/enable-recent" "$base/recent.tsv" "$base/recent.tsv.v2"
    echo '已停用及清除記憶。請登出再登入後才重新選用。'; exit;;
  install|prepare|memory) ;;
  *) echo 'install.sh [install|prepare|memory|clear|remove]' >&2; exit 2;;
esac
[[ ! -L $base ]] || exit 1
if [[ ! -f $package ]] || [[ $(dpkg-deb -f "$package" Version) != '0.1.0~d2.8+p1' ]] || ! dpkg-deb -c "$package" | grep 'usr/bin/fusion-setup$' >/dev/null; then
    desktop/package.sh
fi
umask 077
mkdir -p "$HOME/.local/share"
stage=$(mktemp -d "$HOME/.local/share/.keyboard-test.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
dpkg-deb -x "$package" "$stage/pkg"
check="$stage/pkg/usr/libexec/keyboard-test-engine"
tool="$stage/pkg/usr/lib/ibus-keyboard-test/keyboard"
# 專案入口只匯入本機公開檔案；安裝後可獨立使用 fusion-setup。
KEYBOARD_NO_ASPELL=1 "$tool" dictionaries --desktop import "$PWD/data"
KEYBOARD_NO_ASPELL=1 "$check" --check "$base"
[[ ${1:-install} != prepare ]] || exit 0
if [[ ${1:-install} == memory ]]; then
    echo '啟用本機近期詞、相鄰詞對及預測；會在此帳戶儲存已確認字詞。'
    touch "$base/enable-recent"
else
    rm -f -- "$base/enable-recent"
fi
sudo dpkg --install "$package"
case ${2:-default} in
  deferred) touch "$base/deferred-space";;
  verified) rm -f -- "$base/deferred-space";;
esac
echo '請登出再登入，於設定 → 鍵盤 → 輸入來源新增 Keyboard Test (倉頡 3/5 + English)。保留原有鍵盤。'
