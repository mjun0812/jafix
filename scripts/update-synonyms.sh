#!/usr/bin/env bash
# 辞書の更新時だけ実行する。通常のビルドでは生成済みのTSVを使う。
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

synonyms=20.0.0
sudachi=20261015
curl -fsSL "https://registry.npmjs.org/sudachi-synonyms-dictionary/-/sudachi-synonyms-dictionary-$synonyms.tgz" -o synonyms.tgz
for part in small core; do
    curl -fsSL "https://sudachi.s3.ap-northeast-1.amazonaws.com/sudachidict-raw/v1/$sudachi/${part}_lex.zip" -o "$part.zip"
done
shasum -a 256 -c <<'HASH'
c50d06ae415e79f903823e38e3ccff1d3df4b3598d02610a8f829d0782e187d2  synonyms.tgz
981b78cdc532ce058b34c76cd9acd3c9a6c771cc0ce528d7de92424b21172125  small.zip
e9ac06222f0ce401a0fef9b129e61e93d59e3ff395a1b037f498962ee5b8ad8b  core.zip
HASH

tar -xOf synonyms.tgz package/sudachi-synonyms-dictionary.json > sudachi-synonyms-dictionary.json
unzip -q small.zip
unzip -q core.zip
duckdb -no-agent -bail < "$root/scripts/update-synonyms.sql"

cat > sudachi-synonyms.tsv <<HEADER
# scripts/update-synonyms.sh で生成。出典と配布条件は THIRD_PARTY_NOTICES.md と LICENSE-APACHE を参照。
# sudachi-synonyms-dictionary $synonyms (Copyright 2019 azu) のJSONから語彙番号、英字の印、見出しを抽出。
# SudachiDict $sudachi (Copyright (c) 2017-2023 Works Applications Co., Ltd.) のsmall_lex.csvとcore_lex.csvから普通名詞と動詞の表記の揺れを追加。
# 1行が1グループ。項目「語彙番号,英字の印,見出し」をタブで区切る。語彙番号が無ければ空、英字の表記なら1。
HEADER
cat groups.tsv >> sudachi-synonyms.tsv
mv sudachi-synonyms.tsv "$root/src/rules/morph/no_synonyms/"
