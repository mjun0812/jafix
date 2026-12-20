# ルール一覧

組み込みのルールは44個です。
使うルールは[設定ファイル](./configuration.md#rules)の `[builtin]` でルールIDかpreset名を指定して選べます。

| 列       | 意味                                                                                                                   |
| -------- | ---------------------------------------------------------------------------------------------------------------------- |
| 種類     | 「修正」は本文を書き換え、「指摘」は報告する。「修正と指摘」は両方に対応する。`jafix check` は修正できる箇所も出力する |
| 初期状態 | 「有効」は既定の7ルール。「-」のルールは設定で有効にできる                                                            |

各ルールのオプションと既定値は[ルールのオプション](./rule-options.md)にあります。[ルールの判定とtextlintとの違い](./rule-behavior.md)では、本文のどこを判定するかを説明します。

各ルールの修正や指摘は画像で確認できます。表のルールIDを選ぶと、そのルールの例に移動します。 [ルールの例](./rule-examples.mdx)

今の設定で有効なルールは `jafix rules` で確認できます。

```sh
jafix rules docs/guide.md
```

1行に1ルールを、タブで区切った3つの欄で出力します。1つ目はルールID、2つ目は共通設定とプロジェクト設定を当てた後の `有効` か `無効`、3つ目はそのルールを束ねるpresetの名前です。複数のpresetに属する場合はカンマで区切り、どのpresetにも属さない場合は `-` を出力します。この `-` は、上の表の初期状態の `-` とは意味が違います。ファイルかディレクトリを渡すと、そこから探したプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しないので、渡したファイルが除外されていても、設定で有効なルールを `有効` と出します。

複数の判定を持つルールは、1項目でも有効なら「有効」と表示します。[設定項目の一覧](./rule-options.md#groups)で判定ごとの対象と既定値を確認できます。

## 括弧・空白・字幅 {#spacing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`ja-brackets`](./rule-examples.mdx#ja-brackets) | 修正と指摘 | 有効 | 括弧の字幅、空白、括弧と引用符の対応 |
| [`ja-spacing`](./rule-examples.mdx#ja-spacing) | 修正と指摘 | 有効 | 日本語と英数字、全角文字間、スラッシュ前後の空白 |
| [`ja-inline-spacing`](./rule-examples.mdx#ja-inline-spacing) | 修正と指摘 | - | コード、強調、リンク、太字の前後の空白を調べる |
| [`alphabet-width`](./rule-examples.mdx#alphabet-width) | 修正と指摘 | - | 英字の全角と半角をそろえる |
| [`ja-katakana`](./rule-examples.mdx#ja-katakana) | 修正と指摘 | - | カタカナの字幅、表記、長音、中黒、語間の空白 |

## 文字と数字 {#characters}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`ja-number`](./rule-examples.mdx#ja-number) | 修正と指摘 | - | 算用数字と漢数字、字幅、小数点、助数詞、範囲の表記 |
| [`ja-common-kanji`](./rule-examples.mdx#ja-common-kanji)                       | 指摘       | -        | 常用漢字表にない漢字を指摘する                             |
| [`ja-hiragana`](./rule-examples.mdx#ja-hiragana) | 指摘 | - | ひらがなで書く語を品詞や辞書で判定する |
| [`no-kangxi-radicals`](./rule-examples.mdx#no-kangxi-radicals)                                                           | 修正       | 有効     | 康熙部首を対応する漢字に置き換える。たとえば `⼭` (U+2F2D)を `山` (U+5C71)に直す   |
| [`no-nfd`](./rule-examples.mdx#no-nfd)                                                         | 修正と指摘 | 有効     | 分離した濁点や半濁点を前の文字と合成し、合成できない組み合わせを指摘する |
| [`invisible-characters`](./rule-examples.mdx#invisible-characters) | 修正 | 有効 | 制御文字とゼロ幅スペースの削除 |
| [`ja-unnatural-alphabet`](./rule-examples.mdx#ja-unnatural-alphabet)                           | 指摘       | -        | 日本語の文字に挟まれた1文字のアルファベットを指摘する                    |

## 句読点と記号 {#punctuation}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`ja-period`](./rule-examples.mdx#ja-period) | 指摘 | - | 段落末、見出し、閉じ括弧の直前の句点 |
| [`ja-punctuation`](./rule-examples.mdx#ja-punctuation) | 指摘 | - | 和文の句読点、カンマ、ピリオド、コロン、セミコロン |
| [`ja-comma-count`](./rule-examples.mdx#ja-comma-count) | 指摘 | - | 文中のカンマと読点の数をそれぞれ制限する |
| [`no-short-topic-comma`](./rule-examples.mdx#no-short-topic-comma)           | 指摘 | -        | 短い主題を示す「は」の直後の読点を指摘する                                     |
| [`ja-sentence-marks`](./rule-examples.mdx#ja-sentence-marks) | 指摘 | - | 感嘆符と疑問符の使用、字幅、直後の空白を調べる |
| [`ja-dash`](./rule-examples.mdx#ja-dash) | 指摘 | - | ダッシュとハイフンの字形や使い方 |

## 文の構造と文体 {#technical-writing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`sentence-length`](./rule-examples.mdx#sentence-length)                                       | 指摘       | -        | 上限より長い文を指摘する                                                 |
| [`max-kanji-continuous-len`](./rule-examples.mdx#max-kanji-continuous-len)                     | 指摘       | -        | 上限を超えて連続する漢字を指摘する                                       |
| [`ja-style`](./rule-examples.mdx#ja-style) | 指摘 | - | 本文、見出し、箇条書き、図表の文体を調べる |
| [`ja-repetition`](./rule-examples.mdx#ja-repetition) | 指摘 | - | 助詞、逆接の「が」、接続詞の繰り返し |
| [`ja-no-successive-word`](./rule-examples.mdx#ja-no-successive-word)                           | 指摘       | 有効     | 同じ語や、括弧など一部の記号の繰り返しを指摘する                         |
| [`no-double-negative-ja`](./rule-examples.mdx#no-double-negative-ja)                           | 指摘       | -        | `ないこともない` などの二重否定を指摘する                                |
| [`ja-inflection`](./rule-examples.mdx#ja-inflection) | 指摘 | - | ら抜き、さ入れ、さ抜き |
| [`ja-enumeration`](./rule-examples.mdx#ja-enumeration) | 指摘 | - | 短文の連続、名詞や動詞の列挙、読点を使った体言止め |

## 語句と表現 {#japanese-wording}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`ja-no-abusage`](./rule-examples.mdx#ja-no-abusage)                                           | 指摘       | -        | `値を返却する` など、辞書に登録した誤用を指摘する                        |
| [`ja-no-redundant-expression`](./rule-examples.mdx#ja-no-redundant-expression)                 | 指摘       | -        | 「することができる」などの冗長な表現を指摘する                           |
| [`ja-hedging`](./rule-examples.mdx#ja-hedging) | 指摘 | - | 断定を避ける言い回し |
| [`ja-verbal-noun`](./rule-examples.mdx#ja-verbal-noun)                   | 指摘       | -        | 「結果の確かめ」のように、動詞の連用形を名詞にした語を「の」で受ける形を指摘する           |
| [`ja-synonyms`](./rule-examples.mdx#ja-synonyms)                     | 指摘 | -        | 「サーバ」と「サーバー」のような同義語の表記が文書内で混在すると指摘する       |
| [`technical-style`](./rule-examples.mdx#technical-style) | 指摘 | -        | 冗長な表現、受け身、具体性を欠く語、表記の揺れなどを指摘する                   |

## AI語・定型句・下書き {#ai-writing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`ai-vocabulary`](./rule-examples.mdx#ai-vocabulary) | 指摘 | - | AIが多用する語、言い回し、比喩、カタカナ語、誇張表現 |
| [`ja-boilerplate`](./rule-examples.mdx#ja-boilerplate) | 指摘 | - | 定型の前置き、予告、まとめ、数の宣言 |
| [`draft-residue`](./rule-examples.mdx#draft-residue) | 指摘 | - | 下書きの指示、仮の文言、チャットの応答、未完了のタスク |

## Markdown・日付・リンク {#general}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`markdown-emphasis`](./rule-examples.mdx#markdown-emphasis) | 修正と指摘 | - | 太字の表示崩れ、リストの装飾、強調、絵文字 |
| [`markdown-colon`](./rule-examples.mdx#markdown-colon)   | 指摘 | -        | 述語とコロンで終わる段落に、コードブロックやリストなどを続ける書き方を指摘する |
| [`date-weekday-mismatch`](./rule-examples.mdx#date-weekday-mismatch) | 指摘 | 有効     | 日付の直後の括弧にある曜日が、実際の曜日と食い違うと指摘する                                                        |
| [`no-dead-link`](./rule-examples.mdx#skipped)                        | 指摘 | -        | リンク先ファイルの欠落や、URLへの接続の失敗、リダイレクトを指摘する。外部URLを調べるのは `jafix check` の実行時だけ |

## 英語の綴りと表現 {#english}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`terminology`](./rule-examples.mdx#terminology)                 | 修正と指摘 | -        | 技術用語、ブランド、略語の表記を確認する。利用者が `terms` に書いた置き換えは修正し、組み込みの辞書に基づく箇所は指摘する |
| [`spelling`](./rule-examples.mdx#spelling) | 指摘 | - | 英語の辞書と頻出する誤綴りによる確認 |
| [`write-good`](./rule-examples.mdx#write-good)                   | 指摘       | -        | 曖昧な語、受け身、冗長な句などを指摘する                                                                                  |

## 辞書とパターン {#custom-rules-and-filters}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`prh`](./rule-examples.mdx#prh)                                      | 修正と指摘 | -        | `rulePaths` に指定したprh辞書に従って、表記を置き換える             |
| [`@textlint-rule/pattern`](./rule-examples.mdx#textlint-rule-pattern) | 修正と指摘 | -        | `patterns` の一致を、`replace` があれば置き換え、省略すれば指摘する |

## AI slop対策 {#anti-ai-slop}

`preset-anti-ai-slop = true`は、下書きの残り、前置きとまとめ、AI語、リストの装飾を調べます。たとえば`ai-vocabulary`では誇張表現、比喩、言い回しだけが対象です。

## 日本語標準スタイルガイド {#jtf-style}

[日本翻訳連盟のスタイルガイド](https://www.jtf.jp/tips/styleguide)に沿って調べるには、`preset-jtf-style = true`を指定します。和文の半角丸括弧を指摘し、既定の半角への自動修正を止めます。ほかの項目は[設定の一覧](./rule-options.md#groups)で確認できます。
