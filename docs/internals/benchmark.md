# textlintとの速度の比較 {#benchmark}

textlintの実行時間は、`check`でjafixの約25〜44倍、`fix`で約29〜52倍、hookで約48〜88倍でした。
2026年12月27日に、3.44KiBから344KiBまでの4ファイルを使って計測しました。

## 比べ方 {#method}

jafixとtextlintで、次の5項目を調べる設定にしました。
トップページのグラフと表は、この設定での`check`の結果です。
同義語の表記の揺れを調べる`wording.synonyms`は無効です。

| 働き                               | jafix                        | textlint                                                |
| ---------------------------------- | ---------------------------- | ------------------------------------------------------- |
| 全角括弧を半角にする               | `typography.brackets.prefer`            | `prh`                                                   |
| 日本語と英数字の間の空白を削除する | `typography.spacing.outer` | `ja-space-between-half-and-full-width` (`space: never`) |
| 日本語と括弧の間の空白を削除する   | `typography.brackets.outer` | `@textlint-rule/pattern` の置き換え                     |
| リストにある30語を指摘する         | `custom.pattern`     | `@textlint-rule/pattern`                                |
| 漢字が6文字以上続く箇所を指摘する  | `custom.pattern`     | `@textlint-rule/pattern`                                |

各場面で実行したコマンドを次の表に示します。

| 場面  | jafix               | textlint                           |
| ----- | ------------------- | ---------------------------------- |
| check | `jafix check`       | `textlint`                         |
| fix   | `jafix fix`         | `textlint --fix`                   |
| hook  | `jafix hook claude` | `textlint --fix` の後に `textlint` |

jafixのhookには、Claude CodeのEditで50行目から20行を書き換えた場合の入力を渡しました。
textlintでは同じファイル全体に `--fix` と指摘を出すコマンドを順に実行し、2回の合計時間をhookの1回分としました。

入力は次の4つのファイルです。

| ファイル         | 大きさ | 内容                            |
| ---------------- | ------ | ------------------------------- |
| `blocks-10.md`   | 3.44 KiB | 352バイトの断片を10回並べたもの |
| `README.md`      | 6.13 KiB | コミット`0d414e1`のREADME |
| `blocks-100.md`  | 34.4 KiB | 同じ塊を100回並べたもの         |
| `blocks-1000.md` | 344 KiB | 同じ塊を1000回並べたもの        |

繰り返し使った352バイトの断片には、見出し、段落、リスト、強調、コードブロックがあります。5つのルールすべてが当たる内容です。
hyperfineで3回予備実行した後、20回の実行を1セットとして計測しました。344KiBのファイルは1セット10回です。
各条件でjafixは5セット、textlintは1セットを実行し、それぞれ全計測の平均を求めました。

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

344KiBのファイルでtextlintにかかった時間は、`check`でjafixの約38倍、`fix`で約29倍、hookで約48倍でした。

hookの比較では、textlintを修正と指摘で2回起動し、そのたびにファイル全体を解析します。
jafixのhookは1回の起動でファイル全体を解析し、編集した行を修正して、その行に残った指摘を返します。

最大常駐メモリの平均は、4ファイルの全計測条件を通じてjafixが10〜17MiB、textlintが77〜201MiBでした。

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

`scripts/bench-vs-textlint.sh`を実行すると、jafixとtextlintを各1セット計測し、結果を標準出力に表示します。
入力に使うREADMEを取り出すため、Gitの履歴にコミット`0d414e1`が必要です。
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
