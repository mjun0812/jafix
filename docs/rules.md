# ルール一覧

組み込みのルールは83個です。
使うルールは[設定ファイル](./configuration.md#rules)の `[builtin]` でルールIDかpreset名を指定して選べます。

| 列       | 意味                                                                                                                   |
| -------- | ---------------------------------------------------------------------------------------------------------------------- |
| 種類     | 「修正」は本文を書き換え、「指摘」は報告する。「修正と指摘」は両方に対応する。`jafix check` は修正できる箇所も出力する |
| 初期状態 | 「有効」は既定の10ルール。「-」のルールは設定で有効にできる                                                            |

各ルールのオプションと既定値は[ルールのオプション](./rule-options.md)にあります。[ルールの判定とtextlintとの違い](./rule-behavior.md)では、本文のどこを判定するかを説明します。

各ルールの修正や指摘は画像で確認できます。表のルールIDを選ぶと、そのルールの例に移動します。 [ルールの例](./rule-examples.mdx)

今の設定で有効なルールは `jafix rules` で確認できます。

```sh
jafix rules docs/guide.md
```

1行に1ルールを、タブで区切った3つの欄で出力します。1つ目はルールID、2つ目は共通設定とプロジェクト設定を当てた後の `有効` か `無効`、3つ目はそのルールを束ねるpresetの名前です。複数のpresetに属する場合はカンマで区切り、どのpresetにも属さない場合は `-` を出力します。この `-` は、上の表の初期状態の `-` とは意味が違います。ファイルかディレクトリを渡すと、そこから探したプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しないので、渡したファイルが除外されていても、設定で有効なルールを `有効` と出します。

## jafix独自の修正 {#jafix}

| ルールID                                                                      | 種類 | 初期状態 | 内容                                         |
| ----------------------------------------------------------------------------- | ---- | -------- | -------------------------------------------- |
| [`fullwidth-paren`](./rule-examples.mdx#fullwidth-paren)                       | 修正 | 有効     | 全角括弧を半角にする                         |
| [`ja-alnum-spacing`](./rule-examples.mdx#ja-alnum-spacing) | 修正と指摘 | 有効 | 日本語と英数字、全角文字と半角文字の間の空白を調べる |
| [`ja-paren-spacing`](./rule-examples.mdx#ja-paren-spacing) | 修正と指摘 | 有効 | 括弧と隣接する文字の間の空白を調べる |

## 日本語の技術文書 {#technical-writing}

`preset-ja-technical-writing = true`で、次の22ルールが有効になります。
既定のルールに文の長さの確認だけを追加するには、`sentence-length = true` を指定します。

| ルールID                                                                                      | 種類       | 初期状態 | 内容                                                                     |
| --------------------------------------------------------------------------------------------- | ---------- | -------- | ------------------------------------------------------------------------ |
| [`sentence-length`](./rule-examples.mdx#sentence-length)                                       | 指摘       | -        | 上限より長い文を指摘する                                                 |
| [`ja-comma-count`](./rule-examples.mdx#ja-comma-count) | 指摘 | - | 文中のカンマと読点の数をそれぞれ制限する |
| [`max-kanji-continuous-len`](./rule-examples.mdx#max-kanji-continuous-len)                     | 指摘       | -        | 上限を超えて連続する漢字を指摘する                                       |
| [`arabic-kanji-numbers`](./rule-examples.mdx#arabic-kanji-numbers)                             | 指摘       | -        | 算用数字と漢数字の使い分けを確認する                                     |
| [`ja-no-mixed-period`](./rule-examples.mdx#ja-no-mixed-period)                                 | 指摘       | -        | 段落の末尾に必要な句点がない場合などを指摘する                           |
| [`no-nfd`](./rule-examples.mdx#no-nfd)                                                         | 修正と指摘 | 有効     | 分離した濁点や半濁点を前の文字と合成し、合成できない組み合わせを指摘する |
| [`no-invalid-control-character`](./rule-examples.mdx#no-invalid-control-character)             | 修正       | 有効     | 許可されていない制御文字を削除する                                       |
| [`no-zero-width-spaces`](./rule-examples.mdx#no-zero-width-spaces)                             | 修正       | 有効     | ゼロ幅スペースを削除する                                                 |
| [`ja-sentence-marks`](./rule-examples.mdx#ja-sentence-marks) | 指摘 | - | 感嘆符と疑問符の使用、字幅、直後の空白を調べる |
| [`ja-katakana`](./rule-examples.mdx#ja-katakana) | 修正と指摘 | - | カタカナの字幅、表記、中黒を調べる |
| [`ja-unnatural-alphabet`](./rule-examples.mdx#ja-unnatural-alphabet)                           | 指摘       | -        | 日本語の文字に挟まれた1文字のアルファベットを指摘する                    |
| [`ja-pairs`](./rule-examples.mdx#ja-pairs) | 指摘 | 有効 | 括弧と引用符の対応を調べる |
| [`no-doubled-joshi`](./rule-examples.mdx#no-doubled-joshi)                                     | 指摘       | -        | 1文の中で近接して繰り返す助詞を指摘する                                  |
| [`no-doubled-conjunctive-particle-ga`](./rule-examples.mdx#no-doubled-conjunctive-particle-ga) | 指摘       | -        | 1文の中で逆接の接続助詞「が」が2回以上現れると指摘する                   |
| [`no-doubled-conjunction`](./rule-examples.mdx#no-doubled-conjunction)                         | 指摘       | -        | 同じ段落で、接続詞を含む文の最初の接続詞が繰り返されると指摘する         |
| [`ja-style`](./rule-examples.mdx#ja-style) | 指摘 | - | 本文、見出し、箇条書き、図表の文体を調べる |
| [`no-double-negative-ja`](./rule-examples.mdx#no-double-negative-ja)                           | 指摘       | -        | `ないこともない` などの二重否定を指摘する                                |
| [`no-dropping-the-ra`](./rule-examples.mdx#no-dropping-the-ra)                                 | 指摘       | -        | `見れる` などのら抜き言葉を指摘する                                      |
| [`ja-no-weak-phrase`](./rule-examples.mdx#ja-no-weak-phrase)                                   | 指摘       | -        | `かも` や `思う` など、言い切りを弱める表現を指摘する                    |
| [`ja-no-successive-word`](./rule-examples.mdx#ja-no-successive-word)                           | 指摘       | 有効     | 同じ語や、括弧など一部の記号の繰り返しを指摘する                         |
| [`ja-no-abusage`](./rule-examples.mdx#ja-no-abusage)                                           | 指摘       | -        | `値を返却する` など、辞書に登録した誤用を指摘する                        |
| [`ja-no-redundant-expression`](./rule-examples.mdx#ja-no-redundant-expression)                 | 指摘       | -        | 「することができる」などの冗長な表現を指摘する                           |

## AIが多用する書き方 {#ai-writing}

`"@textlint-ja/preset-ai-writing" = true` で、誇張表現やリストの装飾などを指摘する5ルールが有効になります。
AIが多用する語を調べるには `preset-ai-words-ja = true` を指定します。このpresetで有効になるのは `no-ai-words` です。
短い主題の直後にある読点も調べる場合は、`no-short-topic-comma = true` を個別に指定します。

| ルールID                                                                    | 種類 | 初期状態 | 内容                                                                           |
| --------------------------------------------------------------------------- | ---- | -------- | ------------------------------------------------------------------------------ |
| [`no-ai-list-formatting`](./rule-examples.mdx#no-ai-list-formatting)         | 指摘 | -        | リスト項目の先頭にある太字とコロンなどの組み合わせや、項目内の絵文字を指摘する |
| [`no-ai-hype-expressions`](./rule-examples.mdx#no-ai-hype-expressions)       | 指摘 | -        | `革命的な` など、一覧にある誇張表現を指摘する                                  |
| [`no-ai-emphasis-patterns`](./rule-examples.mdx#no-ai-emphasis-patterns)     | 指摘 | -        | 絵文字と太字の組み合わせや、見出し内の太字などを指摘する                       |
| [`no-ai-colon-continuation`](./rule-examples.mdx#no-ai-colon-continuation)   | 指摘 | -        | 述語とコロンで終わる段落に、コードブロックやリストなどを続ける書き方を指摘する |
| [`ai-tech-writing-guideline`](./rule-examples.mdx#ai-tech-writing-guideline) | 指摘 | -        | 冗長な表現、受け身、具体性を欠く語、表記の揺れなどを指摘する                   |
| [`no-ai-words`](./rule-examples.mdx#no-ai-words)                             | 指摘 | -        | AIが多用する語を、品詞と原形に基づいて指摘する                                 |
| [`no-short-topic-comma`](./rule-examples.mdx#no-short-topic-comma)           | 指摘 | -        | 短い主題を示す「は」の直後の読点を指摘する                                     |

### AI slop対策 {#anti-ai-slop}

`preset-anti-ai-slop = true`は、次の8個の指摘ルールをまとめて有効にするjafix独自のpresetです。
[校正のレベル](./configuration.md#levels)と併用できます。
同じ `[builtin]` にルールIDを書けば、その個別指定を優先します。

- 下書きの残り：[`draft-residue`](./rule-examples.mdx#draft-residue)。
- 定型の前置きや言い直し：[`yomiyasu-meta-filler`](./rule-examples.mdx#yomiyasu-meta-filler)、[`yomiyasu-summary-restatement`](./rule-examples.mdx#yomiyasu-summary-restatement)、[`yomiyasu-count-declaration`](./rule-examples.mdx#yomiyasu-count-declaration)。
- AIが多用する語や言い回し：[`yomiyasu-ai-phrase`](./rule-examples.mdx#yomiyasu-ai-phrase)、[`yomiyasu-slop-vocabulary`](./rule-examples.mdx#yomiyasu-slop-vocabulary)。
- 誇張表現は [`no-ai-hype-expressions`](./rule-examples.mdx#no-ai-hype-expressions)、箇条書きの装飾は [`no-ai-list-formatting`](./rule-examples.mdx#no-ai-list-formatting) が指摘します。

### yomiyasu由来のルール {#yomiyasu}

次のルールはIDを指定して有効にします。このうち6ルールはAI slop対策のpresetでも有効にできます。18個とも初期状態では無効です。`yomiyasu-bold-not-rendered`は、直し方を確かめられた組を直し、直せない組を指摘します。ほかの17個は指摘ルールです。

| ルールID                                                                          | 種類       | 初期状態 | 内容                                                                                       |
| --------------------------------------------------------------------------------- | ---------- | -------- | ------------------------------------------------------------------------------------------ |
| [`yomiyasu-bold-not-rendered`](./rule-examples.mdx#yomiyasu-bold-not-rendered)     | 修正と指摘 | -        | 太字にならず、本文に表示される `**` の組を直し、直せない組を指摘する                       |
| [`draft-residue`](./rule-examples.mdx#draft-residue) | 指摘 | - | 下書きの指示、仮の文言、チャットの応答を検出する |
| [`yomiyasu-meta-filler`](./rule-examples.mdx#yomiyasu-meta-filler)                 | 指摘       | -        | 「重要なのは」「いかがでしたでしょうか」など、本文に残った定型の前置きと結びを指摘する     |
| [`yomiyasu-summary-restatement`](./rule-examples.mdx#yomiyasu-summary-restatement) | 指摘       | -        | 文頭の「まとめると、」「総じて、」による言い直しを指摘する                                 |
| [`yomiyasu-meta-intro`](./rule-examples.mdx#yomiyasu-meta-intro)                   | 指摘       | -        | 「本記事では」で始まる予告を指摘する                                                       |
| [`yomiyasu-count-declaration`](./rule-examples.mdx#yomiyasu-count-declaration)     | 指摘       | -        | 「ポイントは3つです」のような数の宣言を指摘する                                            |
| [`yomiyasu-ai-phrase`](./rule-examples.mdx#yomiyasu-ai-phrase)                     | 指摘       | -        | 「多岐にわたる」「が求められている」など、AIの文章によく出る言い回しを指摘する             |
| [`yomiyasu-short-mochiron`](./rule-examples.mdx#yomiyasu-short-mochiron)           | 指摘       | -        | 文頭の「もちろん、」の後に数語だけが続く短い文を指摘する                                   |
| [`yomiyasu-say-hedge`](./rule-examples.mdx#yomiyasu-say-hedge)                     | 指摘       | -        | 文末の「と言えるでしょう」を指摘する                                                       |
| [`yomiyasu-fragment-run`](./rule-examples.mdx#yomiyasu-fragment-run)               | 指摘       | -        | 「速い。軽い。安い。」のように、短い文を3つ以上続ける書き方を指摘する                      |
| [`yomiyasu-cleft-list-ending`](./rule-examples.mdx#yomiyasu-cleft-list-ending)     | 指摘       | -        | 「〜のは、」の後に名詞を並べ、述語を書かずに終える文を指摘する                             |
| [`yomiyasu-copy-comma-noun`](./rule-examples.mdx#yomiyasu-copy-comma-noun)         | 指摘       | -        | 「軽い、美しい仕様。」のように、修飾語と短い名詞の間に読点を打って名詞で終える文を指摘する |
| [`yomiyasu-bare-verb-chain`](./rule-examples.mdx#yomiyasu-bare-verb-chain)         | 指摘       | -        | 「書く、試す、直す。」のように、主語も目的語もない動詞を読点で並べる文を指摘する           |
| [`ja-dash`](./rule-examples.mdx#ja-dash) | 指摘 | - | ダッシュの字形や使い方を調べる |
| [`yomiyasu-emoji-prohibited`](./rule-examples.mdx#yomiyasu-emoji-prohibited)       | 指摘       | -        | 本文の絵文字を指摘する                                                                     |
| [`yomiyasu-renyo-noun`](./rule-examples.mdx#yomiyasu-renyo-noun)                   | 指摘       | -        | 「結果の確かめ」のように、動詞の連用形を名詞にした語を「の」で受ける形を指摘する           |
| [`yomiyasu-slop-vocabulary`](./rule-examples.mdx#yomiyasu-slop-vocabulary)         | 指摘       | -        | 「解像度」「手触り」「羅針盤」など、AIが多用する比喩的な語を指摘する                       |
| [`yomiyasu-katakana-term`](./rule-examples.mdx#yomiyasu-katakana-term)             | 指摘       | -        | 「シナジー」「ロードマップ」など、意味の薄くなりやすいカタカナ語を指摘する                 |

## 空白と字種 {#spacing}

`preset-ja-spacing = true`で7ルールが有効になります。
`ja-inline-spacing`ではコードとリンクが有効になります。強調と太字は個別に指定します。
`no-kangxi-radicals` は設定なしで使えます。

| ルールID                                                                                                                | 種類       | 初期状態 | 内容                                                                               |
| ----------------------------------------------------------------------------------------------------------------------- | ---------- | -------- | ---------------------------------------------------------------------------------- |
| [`ja-nakaguro-or-halfwidth-space-between-katakana`](./rule-examples.mdx#ja-nakaguro-or-halfwidth-space-between-katakana) | 指摘       | -        | カタカナ語を全角空白で区切ると指摘する                                             |
| [`ja-no-space-around-slash`](./rule-examples.mdx#ja-no-space-around-slash)                                               | 修正       | -        | スラッシュの前後の空白を削除する                                                   |
| [`ja-no-space-between-full-width`](./rule-examples.mdx#ja-no-space-between-full-width)                                   | 修正       | -        | 全角文字どうしの間の半角空白を削除する                                             |
| [`ja-inline-spacing`](./rule-examples.mdx#ja-inline-spacing) | 修正と指摘 | - | コード、強調、リンク、太字の前後の空白を調べる |
| [`alphabet-width`](./rule-examples.mdx#alphabet-width) | 修正と指摘 | - | 英字の全角と半角をそろえる |
| [`no-kangxi-radicals`](./rule-examples.mdx#no-kangxi-radicals)                                                           | 修正       | 有効     | 康熙部首を対応する漢字に置き換える。たとえば `⼭` (U+2F2D)を `山` (U+5C71)に直す   |

## 日本語標準スタイルガイド {#jtf-style}

日本翻訳連盟(Japan Translation Federation、JTF)の[JTF日本語標準スタイルガイド(翻訳用)](https://www.jtf.jp/tips/styleguide)は、翻訳文の日本語表記をそろえるための指針です。

JTFのpresetは、ほかの節に掲載したルールを含めて24ルールを有効にします。個別に指定できる項目は[設定の対応表](./rule-options.md#groups)を参照してください。
TOMLのキーにはJTFのルールIDを引用符で囲んで書きます。

JTFの `4.3.1.丸かっこ（）` は和文で全角括弧を求めます。jafixの既定ルール `fullwidth-paren` は全角括弧を半角に直します。
presetを使うときは、括弧の表記に合わせて片方のルールを無効にします。次は和文の丸括弧を全角で書く場合の設定例です。

```toml
[builtin]
preset-jtf-style = true
fullwidth-paren = false
```

### 文体と句読点 {#jtf-prose}

| ルールID                                                   | 種類 | 初期状態 | 内容                                                                 |
| ---------------------------------------------------------- | ---- | -------- | -------------------------------------------------------------------- |
| [`1.1.2.見出し`](./rule-examples.mdx#1.1.2)                 | 指摘 | -        | 見出しの末尾の句点を指摘する                                         |
| [`1.2.1.句点(。)と読点(、)`](./rule-examples.mdx#1.2.1)     | 指摘 | -        | 和文で句読点として使った半角のカンマやピリオドを指摘する             |
| [`1.2.2.ピリオド(.)とカンマ(,)`](./rule-examples.mdx#1.2.2) | 指摘 | -        | 全角のカンマやピリオドを指摘する                                     |

### 文字と用語の表記 {#jtf-characters}

| ルールID                                                       | 種類       | 初期状態 | 内容                                                       |
| -------------------------------------------------------------- | ---------- | -------- | ---------------------------------------------------------- |
| [`2.1.2.漢字`](./rule-examples.mdx#2.1.2)                       | 指摘       | -        | 常用漢字表にない漢字を指摘する                             |
| [`2.1.6.カタカナの長音`](./rule-examples.mdx#2.1.6)             | 指摘       | -        | カタカナ語の末尾の長音表記を辞書に従って指摘する           |
| [`2.1.8.算用数字`](./rule-examples.mdx#2.1.8)                   | 修正       | -        | 全角の算用数字を半角にする                                 |
| [`2.1.10.算用数字の位取りの表記`](./rule-examples.mdx#2.1.10)   | 指摘       | -        | カンマを小数点に使った箇所を指摘する                       |
| [`2.2.3.一部の助数詞の表記`](./rule-examples.mdx#2.2.3)         | 指摘       | -        | 数字に続く「ヶ月」など、辞書にある助数詞の表記を指摘する   |

### 記号と括弧 {#jtf-punctuation}

| ルールID                                                   | 種類 | 初期状態 | 内容                                                                 |
| ---------------------------------------------------------- | ---- | -------- | -------------------------------------------------------------------- |
| [`4.1.1.句点(。)`](./rule-examples.mdx#4.1.1)               | 指摘 | -        | 閉じ括弧の直前の句点を指摘する                                       |
| [`4.2.5.波線(〜)`](./rule-examples.mdx#4.2.5)               | 指摘 | -        | 数値の範囲に半角のチルダを使うと指摘する                             |
| [`4.2.6.ハイフン(-)`](./rule-examples.mdx#4.2.6)            | 指摘 | -        | 和文のハイフンを指摘する                                             |
| [`4.2.7.コロン(：)`](./rule-examples.mdx#4.2.7)             | 指摘 | -        | 和文の半角コロンを指摘する                                           |
| [`4.2.8.セミコロン(;)`](./rule-examples.mdx#4.2.8)          | 指摘 | -        | 和文のセミコロンを指摘する                                           |
| [`4.3.1.丸かっこ（）`](./rule-examples.mdx#4.3.1)           | 指摘 | -        | 和文の半角丸括弧を指摘する                                           |
| [`4.3.2.大かっこ［］`](./rule-examples.mdx#4.3.2)           | 指摘 | -        | 和文の半角角括弧を指摘する                                           |

## ひらがな、さ入れ言葉、同義語 {#japanese-wording}

この3ルールは使いたいルールのIDを個別に指定して有効にします。
ひらがなで書く語を調べるルールは、品詞や前後の語を手掛かりに判定します。

| ルールID                                                                                     | 種類 | 初期状態 | 内容                                                                           |
| -------------------------------------------------------------------------------------------- | ---- | -------- | ------------------------------------------------------------------------------ |
| [`ja-hiragana`](./rule-examples.mdx#ja-hiragana) | 指摘 | - | ひらがなで書く語を品詞や辞書で判定する |
| [`@textlint-ja/no-insert-dropping-sa`](./rule-examples.mdx#textlint-ja-no-insert-dropping-sa) | 指摘 | -        | `辛さそう` のようなさ入れと、`良そう` のようなさ抜きを指摘する                 |
| [`@textlint-ja/no-synonyms`](./rule-examples.mdx#textlint-ja-no-synonyms)                     | 指摘 | -        | 「サーバ」と「サーバー」のような同義語の表記が文書内で混在すると指摘する       |

## 言語を問わない確認 {#general}

| ルールID                                                            | 種類 | 初期状態 | 内容                                                                                                                |
| ------------------------------------------------------------------- | ---- | -------- | ------------------------------------------------------------------------------------------------------------------- |
| [`no-todo`](./rule-examples.mdx#no-todo)                             | 指摘 | -        | `TODO:` や未完了のタスク項目を指摘する                                                                              |
| [`date-weekday-mismatch`](./rule-examples.mdx#date-weekday-mismatch) | 指摘 | 有効     | 日付の直後の括弧にある曜日が、実際の曜日と食い違うと指摘する                                                        |
| [`no-dead-link`](./rule-examples.mdx#skipped)                        | 指摘 | -        | リンク先ファイルの欠落や、URLへの接続の失敗、リダイレクトを指摘する。外部URLを調べるのは `jafix check` の実行時だけ |

## 英語の綴りと表現 {#english}

よくある誤綴りに絞るには、`common-misspellings` だけを有効にします。
すでに `spelling` を使っている場合は、`spelling = false` で無効にします。

`spelling` で辞書を使って綴りを調べる場合は、プロジェクトで使う固有名詞や技術用語を `skipPatterns` に指定できます。

| ルールID                                                        | 種類       | 初期状態 | 内容                                                                                                                      |
| --------------------------------------------------------------- | ---------- | -------- | ------------------------------------------------------------------------------------------------------------------------- |
| [`terminology`](./rule-examples.mdx#terminology)                 | 修正と指摘 | -        | 技術用語、ブランド、略語の表記を確認する。利用者が `terms` に書いた置き換えは修正し、組み込みの辞書に基づく箇所は指摘する |
| [`spelling`](./rule-examples.mdx#spelling)                       | 指摘       | -        | 米国英語のHunspell辞書にない語を指摘する。設定に従って修正候補を出す                                                      |
| [`common-misspellings`](./rule-examples.mdx#common-misspellings) | 指摘       | -        | 一覧にある誤綴りと正しい表記を示す                                                                                        |
| [`write-good`](./rule-examples.mdx#write-good)                   | 指摘       | -        | 曖昧な語、受け身、冗長な句などを指摘する                                                                                  |

## 利用者の置き換えとfilter {#custom-rules-and-filters}

プロジェクト固有の表記や禁止語は、`[builtin]` に辞書やパターンを書いて指定できます。

| ルールID                                                             | 種類       | 初期状態 | 内容                                                                |
| -------------------------------------------------------------------- | ---------- | -------- | ------------------------------------------------------------------- |
| [`prh`](./rule-examples.mdx#prh)                                      | 修正と指摘 | -        | `rulePaths` に指定したprh辞書に従って、表記を置き換える             |
| [`@textlint-rule/pattern`](./rule-examples.mdx#textlint-rule-pattern) | 修正と指摘 | -        | `patterns` の一致を、`replace` があれば置き換え、省略すれば指摘する |

`[filters]` の `comments` はHTMLコメントで指定した範囲を、`allowlist` はパターンに一致した範囲を修正や指摘の対象から外します。
