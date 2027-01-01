#!/bin/sh
set -eu
cd "$(dirname "$0")"
umask 077
export KEYBOARD_NO_ASPELL=1
if [ "$#" -gt 0 ]; then exec ./keyboard dictionaries "$@"; fi
./keyboard dictionaries setup
exec ./keyboard
