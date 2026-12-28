# ルール一覧

組み込みのルールは62個です。
使うルールは[設定ファイル](../guides/configuration.md#rules)の`presets`や`[rules]`で選べます。

| 列       | 意味                                                                                                                   |
| -------- | ---------------------------------------------------------------------------------------------------------------------- |
| 種類     | 「修正」は本文を書き換え、「指摘」は報告する。「修正と指摘」は両方に対応する。`jafix check` は修正できる箇所も出力する |
| 初期状態 | 「有効」は既定の7ルール。「-」のルールは設定で有効にできる                                                            |

各ルールのオプションと既定値は[ルールのオプション](../reference/rule-options.md)にあります。[判定と修正の仕組み](../concepts/behavior.md)では、本文のどこを判定するかを説明します。

各ルールの修正や指摘は画像で確認できます。表のルールIDを選ぶと、そのルールの例に移動します。 [ルールの例](./examples.mdx)

今の設定で有効なルールは `jafix rules` で確認できます。

```sh
jafix rules docs/guide.md
```

1行に1ルールを、タブで区切った3つの欄で出力します。1つ目はルールID、2つ目は共通設定とプロジェクト設定を当てた後の `有効` か `無効`、3つ目はそのルールを束ねるpresetの名前です。複数のpresetに属する場合はカンマで区切り、どのpresetにも属さない場合は `-` を出力します。この `-` は、上の表の初期状態の `-` とは意味が違います。ファイルかディレクトリを渡すと、そこから探したプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しないので、渡したファイルが除外されていても、設定で有効なルールを `有効` と出します。

複数の判定を持つルールは、1項目でも有効なら「有効」と表示します。[設定項目の一覧](../reference/rule-options.md#groups)で判定ごとの対象と既定値を確認できます。

## 括弧・空白・字幅 {#spacing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`typography.brackets`](./examples.mdx#typography.brackets) | 修正と指摘 | 有効 | 括弧の字幅、空白、括弧と引用符の対応 |
| [`typography.spacing`](./examples.mdx#typography.spacing) | 修正と指摘 | 有効 | 日本語と英数字、全角文字間、スラッシュ前後の空白 |
| [`typography.inline-spacing`](./examples.mdx#typography.inline-spacing) | 修正と指摘 | - | コード、強調、リンク、太字の前後の空白を調べる |
| [`typography.alphabet-width`](./examples.mdx#typography.alphabet-width) | 修正と指摘 | - | 英字の全角と半角をそろえる |
| [`typography.katakana`](./examples.mdx#typography.katakana) | 修正と指摘 | - | カタカナの字幅、表記、長音、中黒、語間の空白 |

## 文字と数字 {#characters}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`characters.number`](./examples.mdx#characters.number) | 修正と指摘 | - | 算用数字と漢数字、字幅、小数点、助数詞、範囲の表記 |
| [`characters.number-conversion`](./examples.mdx#characters.number-conversion) | 指摘 | - | 括弧で併記した割合や万・億・兆の換算の食い違いを指摘する |
| [`characters.number-range-consistency`](./examples.mdx#characters.number-range-consistency) | 指摘 | - | 境界値の注記と食い違う条件や、成立しない数値範囲を指摘する |
| [`characters.common-kanji`](./examples.mdx#characters.common-kanji)                       | 指摘       | -        | 常用漢字表にない漢字を指摘する                             |
| [`characters.hiragana`](./examples.mdx#characters.hiragana) | 指摘 | - | ひらがなで書く語を品詞や辞書で判定する |
| [`characters.kangxi-radicals`](./examples.mdx#characters.kangxi-radicals)                                                           | 修正       | 有効     | 康熙部首を対応する漢字に置き換える。たとえば `⼭` (U+2F2D)を `山` (U+5C71)に直す   |
| [`characters.katakana-lookalikes`](./examples.mdx#characters.katakana-lookalikes) | 指摘 | - | カタカナ語に紛れた字形の似た漢字を指摘する |
| [`characters.normalization`](./examples.mdx#characters.normalization)                                                         | 修正と指摘 | 有効     | 分離した濁点や半濁点を前の文字と合成し、合成できない組み合わせを指摘する |
| [`characters.invisible`](./examples.mdx#characters.invisible) | 修正 | 有効 | 制御文字とゼロ幅スペースの削除 |
| [`characters.unnatural-alphabet`](./examples.mdx#characters.unnatural-alphabet)                           | 指摘       | -        | 日本語の文字に挟まれた1文字のアルファベットを指摘する                    |
| [`characters.script-ratio`](./examples.mdx#characters.script-ratio) | 指摘 | - | 段落の漢字・ひらがな・カタカナの比率 |

## 句読点と記号 {#punctuation}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`punctuation.period`](./examples.mdx#punctuation.period) | 指摘 | - | 段落末、見出し、閉じ括弧の直前の句点 |
| [`punctuation.marks`](./examples.mdx#punctuation.marks) | 指摘 | - | 和文の句読点、カンマ、ピリオド、コロン、セミコロン |
| [`punctuation.comma-count`](./examples.mdx#punctuation.comma-count) | 指摘 | - | 文中のカンマと読点の数をそれぞれ制限する |
| [`punctuation.short-topic-comma`](./examples.mdx#punctuation.short-topic-comma)           | 指摘 | -        | 短い主題を示す「は」の直後の読点を指摘する                                     |
| [`punctuation.sentence-marks`](./examples.mdx#punctuation.sentence-marks) | 指摘 | - | 感嘆符と疑問符の使用、字幅、直後の空白を調べる |
| [`punctuation.dash`](./examples.mdx#punctuation.dash) | 指摘 | - | ダッシュとハイフンの字形や使い方 |

## 文の構造と文体 {#technical-writing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`sentence.length`](./examples.mdx#sentence.length)                                       | 指摘       | -        | 上限より長い文を指摘する                                                 |
| [`sentence.kanji-run`](./examples.mdx#sentence.kanji-run)                     | 指摘       | -        | 上限を超えて連続する漢字を指摘する                                       |
| [`sentence.style`](./examples.mdx#sentence.style) | 指摘 | - | 本文、見出し、箇条書き、図表の文体を調べる |
| [`sentence.repetition`](./examples.mdx#sentence.repetition) | 指摘 | - | 助詞、逆接の「が」、接続詞、文末の繰り返し |
| [`sentence.successive-word`](./examples.mdx#sentence.successive-word)                           | 指摘       | 有効     | 同じ語や、括弧など一部の記号の繰り返しを指摘する                         |
| [`sentence.double-negative`](./examples.mdx#sentence.double-negative)                           | 指摘       | -        | `ないこともない` などの二重否定を指摘する                                |
| [`sentence.inflection`](./examples.mdx#sentence.inflection) | 指摘 | - | い抜き、ら抜き、さ入れ、さ抜き |
| [`sentence.enumeration`](./examples.mdx#sentence.enumeration) | 指摘 | - | 短文の連続、名詞や動詞の列挙、読点を使った体言止め |
| [`sentence.particles`](./examples.mdx#sentence.particles) | 指摘 | - | 格助詞の誤った連続と「依存する」に付く助詞の誤り |
| [`sentence.negative-agreement`](./examples.mdx#sentence.negative-agreement) | 指摘 | - | 「しか」「決して」「めったに」に呼応する否定の抜け |
| [`sentence.parallelism`](./examples.mdx#sentence.parallelism) | 指摘 | - | 名詞と動詞が混在する並列と、後半の「たり」の抜け |
| [`sentence.subject-predicate`](./examples.mdx#sentence.subject-predicate) | 指摘 | - | 「目的は、処理時間を短縮します」のような主題と述語のねじれ |
| [`sentence.genitive-chain`](./examples.mdx#sentence.genitive-chain) | 指摘 | - | 「の」で名詞をつなぐ長い修飾句 |
| [`sentence.relative-clause`](./examples.mdx#sentence.relative-clause) | 指摘 | - | 名詞にかかる長い連体修飾節 |
| [`sentence.subject-distance`](./examples.mdx#sentence.subject-distance) | 指摘 | - | 明示された主語から述語までの距離 |
| [`sentence.predicate-count`](./examples.mdx#sentence.predicate-count) | 指摘 | - | 1文に含まれる述語の数 |

## 語句と表現 {#japanese-wording}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`wording.misuse`](./examples.mdx#wording.misuse) | 指摘 | - | `値を返却する`などの誤用や、`接続を確率する`などの変換ミスを指摘する |
| [`wording.double-honorific`](./examples.mdx#wording.double-honorific) | 指摘 | - | 「ご覧になられる」などの二重敬語を指摘する |
| [`wording.okurigana`](./examples.mdx#wording.okurigana) | 指摘 | - | 登録した用例で送り仮名の重複や脱落を指摘する |
| [`wording.redundancy`](./examples.mdx#wording.redundancy)                 | 指摘       | -        | 「することができる」などの冗長な表現を指摘する                           |
| [`wording.hedging`](./examples.mdx#wording.hedging) | 指摘 | - | 断定を避ける言い回し |
| [`wording.verbal-noun`](./examples.mdx#wording.verbal-noun)                   | 指摘       | -        | 「結果の確かめ」のように、動詞の連用形を名詞にした語を「の」で受ける形を指摘する           |
| [`wording.synonyms`](./examples.mdx#wording.synonyms)                     | 指摘 | -        | 「サーバ」と「サーバー」のような同義語の表記が文書内で混在すると指摘する       |
| [`wording.technical-style`](./examples.mdx#wording.technical-style) | 指摘 | -        | 冗長な表現、受け身、具体性を欠く語、表記の揺れなどを指摘する                   |
| [`wording.demonstratives`](./examples.mdx#wording.demonstratives) | 指摘 | - | 段落に多く現れる指示語 |

## 段落 {#paragraphs}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`paragraph.repeated-opening`](./examples.mdx#paragraph.repeated-opening) | 指摘 | - | 連続する段落の同じ書き出し |

## AI語・定型句・下書き {#ai-writing}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`expression.ai-vocabulary`](./examples.mdx#expression.ai-vocabulary) | 指摘 | - | AIが多用する語、言い回し、比喩、直訳、薄い評価文、否定対比、曖昧な権威付け、カタカナ語、誇張表現 |
| [`expression.boilerplate`](./examples.mdx#expression.boilerplate) | 指摘 | - | 定型の前置き、予告、まとめ、数の宣言 |
| [`expression.draft-residue`](./examples.mdx#expression.draft-residue) | 指摘 | - | 下書きの指示、仮の文言、チャットの応答、引用マーカー、文書全体の囲み、未完了のタスク |

## Markdown・日付・リンク {#general}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`markdown.emphasis`](./examples.mdx#markdown.emphasis) | 修正と指摘 | - | 太字の表示崩れ、リストの装飾、強調、絵文字 |
| [`markdown.colon`](./examples.mdx#markdown.colon)   | 指摘 | -        | 述語とコロンで終わる段落に、コードブロックやリストなどを続ける書き方を指摘する |
| [`markdown.date-weekday-mismatch`](./examples.mdx#markdown.date-weekday-mismatch) | 指摘 | 有効     | 日付の直後の括弧にある曜日が、実際の曜日と食い違うと指摘する                                                        |
| [`markdown.date-consistency`](./examples.mdx#markdown.date-consistency) | 指摘 | - | 存在しない日付や和暦と西暦の食い違いを指摘する |
| [`markdown.list-count-mismatch`](./examples.mdx#markdown.list-count-mismatch) | 指摘 | - | 本文で予告した項目数と直後のリストの件数の食い違いを指摘する |
| [`markdown.links`](./examples.mdx#skipped)                        | 指摘 | -        | リンク先ファイルの欠落や、URLへの接続の失敗、リダイレクトを指摘する。外部URLを調べるのは `jafix check` の実行時だけ |

## 英語の綴りと表現 {#english}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`english.terminology`](./examples.mdx#english.terminology)                 | 修正と指摘 | -        | 技術用語、ブランド、略語の表記を確認する。利用者が `terms` に書いた置き換えは修正し、組み込みの辞書に基づく箇所は指摘する |
| [`english.spelling`](./examples.mdx#english.spelling) | 指摘 | - | 英語の辞書と頻出する誤綴りによる確認 |
| [`english.write-good`](./examples.mdx#english.write-good)                   | 指摘       | -        | 曖昧な語、受け身、冗長な句などを指摘する                                                                                  |

## 辞書とパターン {#custom-rules-and-filters}

| ルールID | 種類 | 初期状態 | 内容 |
| --- | --- | --- | --- |
| [`custom.prh`](./examples.mdx#custom.prh)                                      | 修正と指摘 | -        | `rulePaths` に指定したprh辞書に従って、表記を置き換える             |
| [`custom.pattern`](./examples.mdx#custom.pattern) | 修正と指摘 | -        | `patterns` の一致を、`replace` があれば置き換え、省略すれば指摘する |

## AI slop対策 {#anti-ai-slop}

`presets = ["anti-ai-slop"]`は、下書きの残り、前置きとまとめ、AI語、リストの装飾を調べます。たとえば`expression.ai-vocabulary`では誇張表現、比喩、言い回しだけが対象です。

## 日本語標準スタイルガイド {#jtf-style}

[日本翻訳連盟のスタイルガイド](https://www.jtf.jp/tips/styleguide)に沿って調べる項目は[設定の一覧](../reference/rule-options.md#groups)から選べます。和文の半角丸括弧を指摘し、外側の空白と閉じ忘れも引き続き調べるには、[括弧の設定例](../guides/configuration.md#rules)のように3項目を指定します。
