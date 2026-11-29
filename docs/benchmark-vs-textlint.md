# textlintとの速度の比較 {#benchmark}

textlintにかかった時間はjafixの約5〜48倍でした。最大常駐メモリの平均は、すべての条件でjafixがtextlintの半分以下でした。
2026-11-28に `scripts/bench-vs-textlint.sh` を使い、3KBから343KBまでの4ファイルで `check`、`fix`、hookを比べました。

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
| `blocks-10.md`   | 3KB    | 約350バイトの塊を10回並べたもの |
| `README.md`      | 6KB    | 計測したコミットのREADME        |
| `blocks-100.md`  | 34KB   | 同じ塊を100回並べたもの         |
| `blocks-1000.md` | 343KB  | 同じ塊を1000回並べたもの        |

繰り返し使った約350バイトの断片には、見出し、段落、リスト、強調、コードブロックがあります。5つのルールすべてが当たる内容です。
hyperfineで3回予備実行し、その後の20回の平均を求めました。343KBのファイルでは予備実行後の10回を使いました。
この計測を5回繰り返し、表には5回の平均を載せています。

## 件数の一致 {#work-performed}

3KBのファイルで件数に差が出たのは、日本語と英数字の間の空白です。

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
| jafix     | 0.0.5 (e750afd)のrelease build |
| textlint  | v16.1.2 (Node.js v26.13.1)     |
| hyperfine | 2.0.0                          |

各行には実行時間と最大常駐メモリの平均を示します。
倍率は丸める前の平均実行時間を使い、textlintの時間をjafixの時間で割って求めました。

| 場面  | ファイル               |          jafix |         textlint | 倍率 |
| ----- | ---------------------- | -------------: | ---------------: | ---: |
| check | blocks-10.md (3KB)     |    4.2ms / 8MB |   111.1ms / 91MB | 27倍 |
| check | README.md (6KB)        |    4.6ms / 8MB |    93.9ms / 83MB | 20倍 |
| check | blocks-100.md (34KB)   |   9.4ms / 16MB |  126.9ms / 124MB | 14倍 |
| check | blocks-1000.md (343KB) |  99.3ms / 84MB | 1435.9ms / 178MB | 14倍 |
| fix   | blocks-10.md (3KB)     |    4.5ms / 8MB |   127.1ms / 92MB | 28倍 |
| fix   | README.md (6KB)        |    4.2ms / 8MB |    98.4ms / 86MB | 24倍 |
| fix   | blocks-100.md (34KB)   |   9.4ms / 16MB |  152.6ms / 119MB | 16倍 |
| fix   | blocks-1000.md (343KB) |   137ms / 94MB |  693.4ms / 223MB |  5倍 |
| hook  | blocks-10.md (3KB)     |    4.8ms / 8MB |   232.6ms / 92MB | 48倍 |
| hook  | README.md (6KB)        |    3.9ms / 8MB |   181.7ms / 86MB | 46倍 |
| hook  | blocks-100.md (34KB)   |   9.7ms / 17MB |  233.1ms / 120MB | 24倍 |
| hook  | blocks-1000.md (343KB) | 173.5ms / 94MB |  844.8ms / 223MB |  5倍 |

## 倍率の傾向 {#interpretation}

倍率が最も大きかったのは、3KBのファイルを編集したときのhookです。textlintにかかった時間はjafixの48倍でした。
この比較ではtextlintを修正と指摘で2回起動し、そのたびにファイル全体を解析します。
jafixのhookは1回の起動でファイル全体を解析し、編集した行を修正して、その行に残った指摘を返します。

343KBのファイルでは、textlintにかかった時間は `check` で14倍、`fix` とhookで約5倍でした。
343KBのhookの平均時間には計測回ごとに幅があり、jafixは132〜300ms、textlintは739〜1,002msでした。

jafixの最大常駐メモリの平均は、3KBのファイルで8MB、343KBのファイルで84〜94MBでした。
textlintはすべての条件で83MB以上でした。

## 測り直す {#reproduce}

計測に使ったコミットで `scripts/bench-vs-textlint.sh` を実行すると、1回分の結果が標準出力に表示されます。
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
