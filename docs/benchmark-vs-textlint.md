# textlintとの速度の比較 {#benchmark}

textlintにかかった時間はjafixの約20〜71倍でした。最大常駐メモリの平均は、すべての条件でjafixがtextlintの半分以下でした。
2026-11-30に `scripts/bench-vs-textlint.sh` を使い、3.44KiBから344KiBまでの4ファイルで `check`、`fix`、hookを比べました。

## 比べ方 {#method}

jafixとtextlintで、次の5項目を調べる設定にしました。

| 働き                               | jafix                        | textlint                                                |
| ---------------------------------- | ---------------------------- | ------------------------------------------------------- |
| 全角括弧を半角にする               | `fullwidth-paren`            | `prh`                                                   |
| 日本語と英数字の間の空白を削除する | `space-between-ja-and-alnum` | `ja-space-between-half-and-full-width` (`space: never`) |
| 日本語と括弧の間の空白を削除する   | `space-between-ja-and-paren` | `@textlint-rule/pattern` の置き換え                     |
| リストにある30語を指摘する         | `@textlint-rule/pattern`     | `@textlint-rule/pattern`                                |
| 漢字が6文字以上続く箇所を指摘する  | `@textlint-rule/pattern`     | `@textlint-rule/pattern`                                |

各場面で実行したコマンドを次の表に示します。

| 場面  | jafix               | textlint                           |
| ----- | ------------------- | ---------------------------------- |
| check | `jafix check`       | `textlint`                         |
| fix   | `jafix fix`         | `textlint --fix`                   |
| hook  | `jafix hook claude` | `textlint --fix` の後に `textlint` |

jafixのhookには、Claude CodeのEditで50行目から20行を書き換えた場合の入力を作りました。
textlintでは同じファイル全体に `--fix` と指摘を出すコマンドを順に実行し、2回の合計時間をhookの1回分としました。

入力は次の4つのファイルです。

| ファイル         | 大きさ | 内容                            |
| ---------------- | ------ | ------------------------------- |
| `blocks-10.md`   | 3.44 KiB | 352バイトの断片を10回並べたもの |
| `README.md`      | 6.13 KiB | 計測したコミットのREADME        |
| `blocks-100.md`  | 34.4 KiB | 同じ塊を100回並べたもの         |
| `blocks-1000.md` | 344 KiB | 同じ塊を1000回並べたもの        |

繰り返し使った352バイトの断片には、見出し、段落、リスト、強調、コードブロックがあります。5つのルールすべてが当たる内容です。
hyperfineで3回予備実行し、その後の20回の平均を求めました。344KiBのファイルでは予備実行後の10回を使いました。
この計測を5回繰り返し、表には5回の平均を載せています。

## 件数の一致 {#work-performed}

3.44KiBのファイルで件数に差が出たのは、日本語と英数字の間の空白です。

| 働き                                      | jafix | textlint |
| ----------------------------------------- | ----: | -------: |
| 全角括弧                                  |    20 |       20 |
| 日本語と英数字の間の空白                  |   120 |       90 |
| 日本語と括弧の間の空白と、2つの指摘ルール |    70 |       70 |

各断片でjafixだけが指摘したのは、見出しの `Rust` の前後と、段落の `サーバー API` の長音符の後にある空白です。
3箇所ずつ10回現れるため、jafixの指摘が30件多くなりました。

## 結果 {#results}

| 項目      | 値                             |
| --------- | ------------------------------ |
| マシン    | Apple M5 (macOS、arm64)        |
| jafix     | 0.0.5 (0d414e1)のrelease build |
| textlint  | v16.1.3 (Node.js v24.22.3)     |
| hyperfine | 2.0.0                          |

各行には実行時間と最大常駐メモリの平均を示します。
倍率は丸める前の平均実行時間を使い、textlintの時間をjafixの時間で割って求めました。

| 場面 | ファイル | jafix | textlint | 倍率 |
| --- | --- | ---: | ---: | ---: |
| check | blocks-10.md (3.44 KiB) | 4.0ms / 7MiB | 104.7ms / 81MiB | 26倍 |
| check | README.md (6.13 KiB) | 3.8ms / 7MiB | 86.5ms / 77MiB | 23倍 |
| check | blocks-100.md (34.4 KiB) | 6.7ms / 8MiB | 135.1ms / 109MiB | 20倍 |
| check | blocks-1000.md (344 KiB) | 37.9ms / 19MiB | 1204.1ms / 158MiB | 32倍 |
| fix | blocks-10.md (3.44 KiB) | 3.8ms / 7MiB | 106.3ms / 82MiB | 28倍 |
| fix | README.md (6.13 KiB) | 3.4ms / 6MiB | 88.6ms / 77MiB | 26倍 |
| fix | blocks-100.md (34.4 KiB) | 4.7ms / 7MiB | 131.6ms / 111MiB | 28倍 |
| fix | blocks-1000.md (344 KiB) | 12.5ms / 14MiB | 568.1ms / 216MiB | 45倍 |
| hook | blocks-10.md (3.44 KiB) | 4.0ms / 8MiB | 200.6ms / 82MiB | 50倍 |
| hook | README.md (6.13 KiB) | 3.6ms / 7MiB | 182.8ms / 77MiB | 51倍 |
| hook | blocks-100.md (34.4 KiB) | 4.5ms / 8MiB | 235.0ms / 111MiB | 53倍 |
| hook | blocks-1000.md (344 KiB) | 10.6ms / 13MiB | 752.2ms / 216MiB | 71倍 |

## 倍率の傾向 {#interpretation}

344KiBのファイルでは、textlintにかかった時間は `check` でjafixの約32倍、`fix` で45倍、hookで71倍でした。
344KiBのhookの平均時間は計測回ごとに、jafixで10〜11ms、textlintで737〜771msの幅がありました。

hookの比較では、textlintを修正と指摘で2回起動し、そのたびにファイル全体を解析します。
jafixのhookは1回の起動でファイル全体を解析し、編集した行を修正して、その行に残った指摘を返します。

jafixの最大常駐メモリの平均は、3.44KiBのファイルで7〜8MiB、344KiBのファイルで13〜19MiBでした。
textlintはすべての条件で77MiB以上でした。

## ファイルサイズ別のjafixの実行時間 {#jafix-by-file-size}

Markdownの解析器を置き換える前後のjafixをApple M5で比べました。計測したコミットは `d815c47` と `0d414e1` です。上と同じ352バイトの断片を1回、10回、1,000回、8,000回、16,000回並べたファイルを使いました。

旧版と新版を1組とし、実行順を交互に入れ替えて計測しました。表には実行時間の中央値を旧版 → 新版の順で示します。hookの対象行は、352バイトのファイルでは全行、ほかのファイルでは50行目から20行です。

| 大きさ | 計測の組数 | `check` | `fix` | hook |
| --- | ---: | ---: | ---: | ---: |
| 352 B | 24 | 4.06ms → 4.16ms | 3.97ms → 3.99ms | 4.25ms → 4.23ms |
| 3.44 KiB | 24 | 4.87ms → 4.83ms | 4.66ms → 4.40ms | 4.83ms → 4.47ms |
| 344 KiB | 12 | 96.4ms → 34.9ms | 133.2ms → 13.2ms | 134.9ms → 12.1ms |
| 2.69 MiB | 5 | 2.80秒 → 251.5ms | 5.19秒 → 71.1ms | 5.27秒 → 58.3ms |
| 5.37 MiB | 3 | 11.15秒 → 535.6ms | 24.17秒 → 157.5ms | 23.28秒 → 108.0ms |

すべての入力で、指摘の出力、終了コード、修正後のバイト列が両版で一致しました。

## 測り直す {#reproduce}

コミット `0d414e1` で `scripts/bench-vs-textlint.sh` を実行すると、textlintとの比較結果を1回分、標準出力に表示します。
ディレクトリを引数に渡すと、hyperfineの結果をその場所にJSON形式で保存します。

```sh
scripts/bench-vs-textlint.sh /tmp/bench-results
```

| 必要なもの | 渡し方                                                                                                                              |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| textlint   | 環境変数 `TEXTLINT_PREFIX` にprefixを指定する。未設定なら `mise where npm:textlint` の場所を使う                                    |
| ルール     | prefixに `textlint-rule-prh`、`textlint-rule-ja-space-between-half-and-full-width`、`@textlint-rule/textlint-rule-pattern` を入れる |
| コマンド   | `hyperfine` と `jq`                                                                                                                 |

prefixは `<prefix>/bin/textlint` と `<prefix>/node_modules` を持つディレクトリです。
