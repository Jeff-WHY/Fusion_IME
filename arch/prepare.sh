#!/usr/bin/env bash
# 只產生供本機 makepkg 使用的乾淨來源副本。
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
out=$(mktemp -d target/arch.XXXXXXXX)
mapfile -t licenses <packaging/licenses.list
tar --owner=0 --group=0 -cf "$out/fusion-src.tar" --transform='s,^,fusion/,' Cargo.{toml,lock} policy.conf src/{chinese,continuation,dictionary,english,lib,main,policy,prediction,recent,session,setup,spacing,zh_lexicon}.rs research/{shared.txt,sources.tsv} desktop/{build.sh,bridge.rs,ibus.c,stage.sh,keyboard-test.xml,fusion-setup} LICENSE THIRD_PARTY_NOTICES{,.en}.md DICTIONARY_SOURCES{,.en}.md LICENSING{,.en}.md packaging/licenses.list "${licenses[@]/#/LICENSES/}"
sum=$(sha256sum "$out/fusion-src.tar")
sed "s/'@SHA256@'/'${sum%% *}'/" arch/PKGBUILD >"$out/PKGBUILD"
echo "$out"
