# textlintとの速度の比較 {#benchmark}

textlintの実行時間は`check`でjafixの約25〜44倍、`fix`で約29〜52倍、hookで約48〜88倍でした(2026年12月27日計測、3.44KiB〜344KiBの4ファイル)。最大常駐メモリ平均はjafixが10〜17MiB、textlintが77〜201MiBでした。

## 計測条件 {#method}

両ツールで同じ5項目を有効にしました(`wording.synonyms`は無効)。トップページのグラフと表はこの設定での`check`の結果です。

| 働き                               | jafix                        | textlint                                                |
| ---------------------------------- | ---------------------------- | ------------------------------------------------------- |
| 全角括弧を半角にする               | `typography.brackets.prefer`            | `prh`                                                   |
| 日本語と英数字の間の空白を削除する | `typography.spacing.outer` | `ja-space-between-half-and-full-width` (`space: never`) |
| 日本語と括弧の間の空白を削除する   | `typography.brackets.outer` | `@textlint-rule/pattern` の置き換え                     |
| リストにある30語を指摘する         | `custom.pattern`     | `@textlint-rule/pattern`                                |
| 漢字が6文字以上続く箇所を指摘する  | `custom.pattern`     | `@textlint-rule/pattern`                                |

| 場面 | jafix | textlint |
| --- | --- | --- |
| check | `jafix check` | `textlint` |
| fix | `jafix fix` | `textlint --fix` |
| hook | `jafix hook claude` | `textlint --fix`の後に`textlint` |

hookではClaude CodeのEditで50行目から20行を書き換えた入力を使いました。textlintはファイル全体に対する`--fix`とチェックの2回分を1回としました。

| ファイル | 大きさ | 内容 |
| --- | --- | --- |
| `blocks-10.md` | 3.44 KiB | 352バイトの断片 × 10 |
| `README.md` | 6.13 KiB | コミット`0d414e1`のREADME |
| `blocks-100.md` | 34.4 KiB | 同断片 × 100 |
| `blocks-1000.md` | 344 KiB | 同断片 × 1000 |

352バイトの断片は見出し・段落・リスト・強調・コードブロックを含み、全5ルールに一致します。hyperfineで3回予備実行後、20回(344KiBのみ10回)を1セットとし、jafixは5セット、textlintを1セット実行して平均を取りました。

## 件数の一致 {#work-performed}

3.44KiBファイルでの検出件数差は、日本語と英数字間の空白のみです(各断片で見出しの`Rust`前後と段落の`サーバー API`長音符後の3箇所 × 10 = 30件)。

| 対象 | jafix | textlint |
| --- | ----: | -------: |
| 全角括弧 | 20 | 20 |
| 日本語と英数字間の空白 | 120 | 90 |
| 日本語と括弧間の空白 + 指摘2ルール | 70 | 70 |

## 結果 {#results}

| 項目      | 値                             |
| --------- | ------------------------------ |
| マシン    | AMD Ryzen 7 5700X (Linux、x86_64) |
| jafix     | 0.2.0 (`c8c4544`の同義語辞書を拡張した版、releaseビルド) |
| textlint  | v16.1.3 (Node.js v24.22.1) |
| hyperfine | 2.0.0                          |

各行には実行時間と最大常駐メモリの平均を示します。
倍率は丸める前の平均実行時間を使い、textlintの時間をjafixの時間で割って求めました。

| 場面 | ファイル | jafix | textlint | 倍率 |
| --- | --- | ---: | ---: | ---: |
| check | blocks-10.md (3.44 KiB) | 3.55ms / 10MiB | 154.3ms / 79MiB | 44倍 |
| check | README.md (6.13 KiB) | 3.12ms / 10MiB | 134.1ms / 77MiB | 43倍 |
| check | blocks-100.md (34.4 KiB) | 7.65ms / 11MiB | 194.1ms / 96MiB | 25倍 |
| check | blocks-1000.md (344 KiB) | 46.06ms / 17MiB | 1735.8ms / 147MiB | 38倍 |
| fix | blocks-10.md (3.44 KiB) | 2.98ms / 10MiB | 155.9ms / 81MiB | 52倍 |
| fix | README.md (6.13 KiB) | 2.75ms / 10MiB | 135.2ms / 77MiB | 49倍 |
| fix | blocks-100.md (34.4 KiB) | 5.37ms / 10MiB | 194.6ms / 98MiB | 36倍 |
| fix | blocks-1000.md (344 KiB) | 29.89ms / 17MiB | 865.2ms / 200MiB | 29倍 |
| hook | blocks-10.md (3.44 KiB) | 3.42ms / 11MiB | 289.6ms / 81MiB | 85倍 |
| hook | README.md (6.13 KiB) | 3.06ms / 10MiB | 268.4ms / 77MiB | 88倍 |
| hook | blocks-100.md (34.4 KiB) | 5.33ms / 11MiB | 345.6ms / 98MiB | 65倍 |
| hook | blocks-1000.md (344 KiB) | 23.48ms / 15MiB | 1123.1ms / 201MiB | 48倍 |

## 倍率の傾向 {#interpretation}

hookではtextlintが修正と指摘で2回起動して毎回ファイル全体を解析するのに対し、jafixは1回の起動で全体解析・対象行修正・残存指摘の返却を完了します。

## ファイルサイズ別のjafixの実行時間 {#jafix-by-file-size}

Markdown解析器の置き換え前後(`d815c47` → `0d414e1`)をApple M5で計測しました。入力は同じ352バイト断片を1・10・1,000・8,000・16,000回並べたファイルです。実行順を交互に入れ替えて計測した中央値を示します(hook対象は352Bのみ全行、他は50行目から20行)。全入力で出力・終了コード・修正後バイト列は一致しました。

| 大きさ | 計測の組数 | `check` | `fix` | hook |
| --- | ---: | ---: | ---: | ---: |
| 352 B | 24 | 4.06ms → 4.16ms | 3.97ms → 3.99ms | 4.25ms → 4.23ms |
| 3.44 KiB | 24 | 4.87ms → 4.83ms | 4.66ms → 4.40ms | 4.83ms → 4.47ms |
| 344 KiB | 12 | 96.4ms → 34.9ms | 133.2ms → 13.2ms | 134.9ms → 12.1ms |
| 2.69 MiB | 5 | 2.80秒 → 251.5ms | 5.19秒 → 71.1ms | 5.27秒 → 58.3ms |
| 5.37 MiB | 3 | 11.15秒 → 535.6ms | 24.17秒 → 157.5ms | 23.28秒 → 108.0ms |

## 再計測 {#reproduce}

`scripts/bench-vs-textlint.sh`は各1セットを計測して標準出力に表示します(コミット`0d414e1`がGit履歴に必要)。引数にディレクトリを渡すとhyperfineのJSONを保存します。

```sh
scripts/bench-vs-textlint.sh /tmp/bench-results
```

| 必要なもの | 条件 |
| --- | --- |
| textlint | `TEXTLINT_PREFIX`で指定(未設定なら`mise where npm:textlint`)。`<prefix>/bin/textlint`と`<prefix>/node_modules`を持つディレクトリ |
| ルール | prefixに`textlint-rule-prh`、`textlint-rule-ja-space-between-half-and-full-width`、`@textlint-rule/textlint-rule-pattern`を導入 |
| コマンド | `hyperfine`、`jq` |
