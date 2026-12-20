# ルールのオプション

設定ファイルの `[rules]` に指定できるオプションと既定値をルールIDごとに示します。日本語の技術文書とAIが多用する書き方の節では、既定値をコード例に示しています。実際に使われる値は校正のレベルや設定ファイルによって変わります。 [設定の書き方](./configuration.md#rules) · [ルールの種類と初期状態](./rules.md) · [ルールの例](./rule-examples.mdx)

## 目的別の設定項目 {#groups}

ルールに`true`を指定すると全項目が有効になり、`false`で全項目が無効になります。表を指定すると、presetや共通設定で有効だった項目も含めて、書いた項目だけを選び直します。たとえば次の設定では、コードとリンクの前後だけを調べます。

```toml
[rules]
typography.inline-spacing = { code = true, link = true }
```

`jafix rules`は1項目でも有効ならルールを「有効」と表示します。指摘と無効化コメントには、「分野.ルール」の2階層のIDを使います。たとえば`typography.inline-spacing`を無効にするとコードとリンクの両方が対象外になります。

同じ箇所に複数の判定が当たる場合、閉じ忘れは文単位の判定を、ひらがな表記は品詞を示す指摘を優先します。禁止した感嘆符や疑問符には、字幅や直後の空白を指摘しません。

### 丸括弧の字幅とAI語の選び方

`typography.brackets = true`は丸括弧を半角に直し、ほかの括弧の判定も有効にします。和文の半角丸括弧を指摘するには`prefer = "全角"`を選びます。字幅を調べない場合は表から`prefer`を省きます。次の例では、和文の丸括弧と閉じ忘れを調べ、AI語は語彙と言い回しだけを指摘します。

```toml
[rules]
typography.brackets = { prefer = "全角", sentence = true }
expression.ai-vocabulary = { words = true, phrases = true }
```

### 判定ごとの設定キー

旧IDは移行時の参考です。設定には左端のキーを使います。

| 設定キー | 判定内容 | 有効にするpreset | 旧ID |
| --- | --- | --- | --- |
| `expression.ai-vocabulary.hype` | `革命的な` など、一覧にある誇張表現を指摘する | `@textlint-ja/preset-ai-writing`, `preset-anti-ai-slop` | `no-ai-hype-expressions` |
| `expression.ai-vocabulary.loanwords` | 「シナジー」「ロードマップ」など、意味の薄くなりやすいカタカナ語を指摘する | - | `yomiyasu-katakana-term` |
| `expression.ai-vocabulary.metaphors` | 「解像度」「手触り」「羅針盤」など、AIが多用する比喩的な語を指摘する | `preset-anti-ai-slop` | `yomiyasu-slop-vocabulary` |
| `expression.ai-vocabulary.phrases` | 「多岐にわたる」「が求められている」など、AIの文章によく出る言い回しを指摘する | `preset-anti-ai-slop` | `yomiyasu-ai-phrase` |
| `expression.ai-vocabulary.words` | AIが多用する語を、品詞と原形に基づいて指摘する | `preset-ai-words-ja` | `no-ai-words` |
| `typography.alphabet-width.half` | 全角のアルファベットを半角にする | `preset-jtf-style` | `2.1.9.アルファベット` |
| `typography.alphabet-width.preferWidth` | アルファベットを設定に従って半角か全角にそろえる | - | `no-mixed-zenkaku-and-hankaku-alphabet` |
| `expression.draft-residue.chat` | 「ご質問ありがとうございます」など、本文に残ったチャット応答の定型句を指摘する | `preset-anti-ai-slop` | `yomiyasu-chat-response` |
| `expression.draft-residue.instruction` | 本文に残った執筆時の指示や、参照先のない範囲の除外を指摘する | `preset-anti-ai-slop` | `yomiyasu-instruction-residue` |
| `expression.draft-residue.placeholder` | `〇〇`・`XXX`・`[ここに〜]`・`【要確認】` など、本文に残った仮置きの文字を指摘する | `preset-anti-ai-slop` | `yomiyasu-placeholder-residue` |
| `expression.draft-residue.todo` | `TODO:` や未完了のタスク項目を指摘する | - | `no-todo` |
| `characters.invisible.control` | 許可されていない制御文字を削除する | 既定, `preset-ja-technical-writing` | `no-invalid-control-character` |
| `characters.invisible.zeroWidth` | ゼロ幅スペースを削除する | 既定, `preset-ja-technical-writing` | `no-zero-width-spaces` |
| `expression.boilerplate.count` | 「ポイントは3つです」のような数の宣言を指摘する | `preset-anti-ai-slop` | `yomiyasu-count-declaration` |
| `expression.boilerplate.filler` | 「重要なのは」「いかがでしたでしょうか」など、本文に残った定型の前置きと結びを指摘する | `preset-anti-ai-slop` | `yomiyasu-meta-filler` |
| `expression.boilerplate.intro` | 「本記事では」で始まる予告を指摘する | - | `yomiyasu-meta-intro` |
| `expression.boilerplate.ofCourse` | 文頭の「もちろん、」の後に数語だけが続く短い文を指摘する | - | `yomiyasu-short-mochiron` |
| `expression.boilerplate.summary` | 文頭の「まとめると、」「総じて、」による言い直しを指摘する | `preset-anti-ai-slop` | `yomiyasu-summary-restatement` |
| `typography.brackets.adjacent` | 括弧の内側と外側の空白を削除する。設定によっては半角丸括弧の外側に空白が必要な箇所も指摘する | `preset-jtf-style` | `3.3.かっこ類と隣接する文字の間のスペースの有無` |
| `typography.brackets.angles` | 段落内で対にならない山括弧を指摘する。矢印や `<=` などは対象から外す | `preset-jtf-style` | `4.3.7.山かっこ<>` |
| `typography.brackets.asciiQuotes` | 段落内で半角の二重引用符が奇数個なら指摘する | `preset-jtf-style` | `4.3.5.二重引用符` |
| `typography.brackets.braces` | 段落内で対にならない波括弧を指摘する | `preset-jtf-style` | `4.3.6.中かっこ{ }` |
| `typography.brackets.doubleQuotes` | 段落内で対にならない二重かぎ括弧を指摘する | `preset-jtf-style` | `4.3.4.二重かぎかっこ『』` |
| `typography.brackets.outer` | 日本語の文字と括弧の間の空白を削除する | 既定 | `space-between-ja-and-paren` |
| `typography.brackets.prefer = "全角"` | 和文の半角丸括弧を指摘する | `preset-jtf-style` | `4.3.1.丸かっこ（）` |
| `typography.brackets.prefer = "半角"` | 全角括弧を半角にする | 既定 | `fullwidth-paren` |
| `typography.brackets.quotes` | 段落内で対にならないかぎ括弧を指摘する | `preset-jtf-style` | `4.3.3.かぎかっこ「」` |
| `typography.brackets.sentence` | 対になる括弧や引用符の片方が欠けている箇所を指摘する | 既定, `preset-ja-technical-writing` | `no-unmatched-pair` |
| `typography.brackets.spacing` | 対象の括弧の内側と外側の空白を削除する | `preset-ja-spacing` | `ja-no-space-around-parentheses` |
| `typography.brackets.square` | 和文の半角角括弧を指摘する | `preset-jtf-style` | `4.3.2.大かっこ［］` |
| `punctuation.comma-count.ascii` | 1文の中の半角カンマが上限を超えると指摘する | `preset-ja-technical-writing` | `max-comma` |
| `punctuation.comma-count.japanese` | 1文の中の読点が上限を超えると指摘する | `preset-ja-technical-writing` | `max-ten` |
| `characters.common-kanji` | 常用漢字表にない漢字を指摘する | - | `2.1.2.漢字` |
| `punctuation.dash.character` | 和文のダッシュ(U+2012〜U+2015)を指摘する | `preset-jtf-style` | `4.2.9.ダッシュ(-)` |
| `punctuation.dash.decoration` | 補足や余韻のために置いたダッシュ(`——`)を指摘する | - | `yomiyasu-dash-decoration` |
| `punctuation.dash.hyphen` | 和文のハイフンを指摘する | `preset-jtf-style` | `4.2.6.ハイフン(-)` |
| `punctuation.dash.insertion` | 「今日——正確には昨日——」のように、ダッシュで挟んだ挿入句を指摘する | - | `yomiyasu-dash-insertion` |
| `punctuation.dash.listEnding` | 「速さ、軽さ、静けさ──。」のように、名詞の並びをダッシュで終える文を指摘する | - | `yomiyasu-dash-list-ending` |
| `sentence.enumeration.commaNoun` | 「軽い、美しい仕様。」のように、修飾語と短い名詞の間に読点を打って名詞で終える文を指摘する | - | `yomiyasu-copy-comma-noun` |
| `sentence.enumeration.fragments` | 「速い。軽い。安い。」のように、短い文を3つ以上続ける書き方を指摘する | - | `yomiyasu-fragment-run` |
| `sentence.enumeration.nouns` | 「〜のは、」の後に名詞を並べ、述語を書かずに終える文を指摘する | - | `yomiyasu-cleft-list-ending` |
| `sentence.enumeration.verbs` | 「書く、試す、直す。」のように、主語も目的語もない動詞を読点で並べる文を指摘する | - | `yomiyasu-bare-verb-chain` |
| `wording.hedging.ending` | 文末の「と言えるでしょう」を指摘する | - | `yomiyasu-say-hedge` |
| `wording.hedging.weak` | `かも` や `思う` など、言い切りを弱める表現を指摘する | `preset-ja-technical-writing` | `ja-no-weak-phrase` |
| `characters.hiragana.adverb` | 「既に」など、ひらがなで書く副詞を漢字で書いた箇所を指摘する | - | `ja-hiragana-fukushi` |
| `characters.hiragana.auxiliary` | 「お願い致します」の「致し」など、補助動詞を漢字で書いた箇所を指摘する | - | `ja-hiragana-hojodoushi` |
| `characters.hiragana.dictionary` | 「予め」など、ひらがなで書く語を漢字で表した箇所を指摘する | - | `2.2.1.ひらがなと漢字の使い分け` |
| `characters.hiragana.noun` | 形式名詞を漢字で書いた箇所を指摘する。「ほう」と「うえ」は設定で対象から外せる | - | `ja-keishikimeishi` |
| `characters.hiragana.pronoun` | 「何処」など、ひらがなで書く代名詞を漢字で書いた箇所を指摘する | - | `ja-hiragana-daimeishi` |
| `sentence.inflection.ra` | `見れる` などのら抜き言葉を指摘する | `preset-ja-technical-writing` | `no-dropping-the-ra` |
| `sentence.inflection.sa` | `辛さそう` のようなさ入れと、`良そう` のようなさ抜きを指摘する | - | `@textlint-ja/no-insert-dropping-sa` |
| `typography.inline-spacing.code` | 日本語の文字とインラインコードの間の空白を、前後それぞれの設定に従って扱う | `preset-ja-spacing` | `ja-space-around-code` |
| `typography.inline-spacing.emphasis` | 日本語の文字と強調の間の空白を、前後それぞれの設定に従って扱う | - | `ja-space-around-emphasis` |
| `typography.inline-spacing.link` | 日本語の文字とリンクの間の空白を、前後それぞれの設定に従って扱う | `preset-ja-spacing` | `ja-space-around-link` |
| `typography.inline-spacing.strong` | 日本語の文字と太字の間の空白を、前後それぞれの設定に従って扱う | - | `ja-space-around-strong` |
| `typography.katakana.longVowel` | カタカナ語の末尾の長音表記を辞書に従って指摘する | - | `2.1.6.カタカナの長音` |
| `typography.katakana.middleDot` | 半角の中黒を全角にする | `preset-jtf-style` | `4.2.4.中黒(・)` |
| `typography.katakana.spacing` | カタカナ語を全角空白で区切ると指摘する | `preset-ja-spacing`, `preset-jtf-style` | `ja-nakaguro-or-halfwidth-space-between-katakana` |
| `typography.katakana.spelling` | 半角カナを全角にし、辞書にあるカタカナ語の表記を指摘する | - | `2.1.5.カタカナ` |
| `typography.katakana.width` | 半角カナを全角カナにする | `preset-ja-technical-writing` | `no-hankaku-kana` |
| `characters.number.counter` | 数字に続く「ヶ月」など、辞書にある助数詞の表記を指摘する | `preset-jtf-style` | `2.2.3.一部の助数詞の表記` |
| `characters.number.decimal` | カンマを小数点に使った箇所を指摘する | `preset-jtf-style` | `2.1.10.算用数字の位取りの表記` |
| `characters.number.notation` | 算用数字と漢数字の使い分けを確認する | `preset-ja-technical-writing`, `preset-jtf-style` | `arabic-kanji-numbers` |
| `characters.number.range` | 数値の範囲に半角のチルダを使うと指摘する | `preset-jtf-style` | `4.2.5.波線(〜)` |
| `characters.number.width` | 全角の算用数字を半角にする | `preset-jtf-style` | `2.1.8.算用数字` |
| `punctuation.period.beforeClosing` | 閉じ括弧の直前の句点を指摘する | `preset-jtf-style` | `4.1.1.句点(。)` |
| `punctuation.period.heading` | 見出しの末尾の句点を指摘する | `preset-jtf-style` | `1.1.2.見出し` |
| `punctuation.period.paragraph` | 段落の末尾に必要な句点がない場合などを指摘する | `preset-ja-technical-writing` | `ja-no-mixed-period` |
| `punctuation.marks.colon` | 和文の半角コロンを指摘する | `preset-jtf-style` | `4.2.7.コロン(：)` |
| `punctuation.marks.japanese` | 和文で句読点として使った半角のカンマやピリオドを指摘する | `preset-jtf-style` | `1.2.1.句点(。)と読点(、)` |
| `punctuation.marks.semicolon` | 和文のセミコロンを指摘する | `preset-jtf-style` | `4.2.8.セミコロン(;)` |
| `punctuation.marks.width` | 全角のカンマやピリオドを指摘する | `preset-jtf-style` | `1.2.2.ピリオド(.)とカンマ(,)` |
| `sentence.repetition.conjunctions` | 同じ段落で、接続詞を含む文の最初の接続詞が繰り返されると指摘する | `preset-ja-technical-writing` | `no-doubled-conjunction` |
| `sentence.repetition.ga` | 1文の中で逆接の接続助詞「が」が2回以上現れると指摘する | `preset-ja-technical-writing` | `no-doubled-conjunctive-particle-ga` |
| `sentence.repetition.particles` | 1文の中で近接して繰り返す助詞を指摘する | `preset-ja-technical-writing` | `no-doubled-joshi` |
| `punctuation.sentence-marks.afterExclamation` | 文末の全角感嘆符の後に別の文が続く箇所で、半角空白を指摘する | `preset-ja-spacing` | `ja-space-after-exclamation` |
| `punctuation.sentence-marks.afterQuestion` | 文末の全角疑問符の後に別の文が続く箇所で、半角空白を指摘する | `preset-ja-spacing` | `ja-space-after-question` |
| `punctuation.sentence-marks.exclamation` | 和文の半角感嘆符や、文末の全角感嘆符に続く半角空白を指摘する | `preset-jtf-style` | `4.2.1.感嘆符(！)` |
| `punctuation.sentence-marks.prohibit` | 感嘆符と疑問符を指摘する | `preset-ja-technical-writing` | `no-exclamation-question-mark` |
| `punctuation.sentence-marks.question` | 和文の半角疑問符や、文末の全角疑問符に続く半角空白を指摘する | `preset-jtf-style` | `4.2.2.疑問符(？)` |
| `typography.spacing.ascii` | 和文の文字と半角英数字の間の半角空白を削除する | `preset-jtf-style` | `3.1.1.全角文字と半角文字の間` |
| `typography.spacing.boundary` | 設定に応じて全角文字と半角英数字の間の空白を削除するか、空白が必要な箇所を指摘する | `preset-ja-spacing` | `ja-space-between-half-and-full-width` |
| `typography.spacing.fullWidth` | 全角文字どうしの間の半角空白を削除する | `preset-ja-spacing`, `preset-jtf-style` | `ja-no-space-between-full-width` |
| `typography.spacing.outer` | 日本語の文字と半角英数字の間の空白を削除する | 既定 | `space-between-ja-and-alnum` |
| `typography.spacing.slash` | スラッシュの前後の空白を削除する | `preset-ja-spacing` | `ja-no-space-around-slash` |
| `sentence.style.body` | 本文の敬体と常体を数え、混在していれば少数側を指摘する | `preset-jtf-style` | `1.1.1.本文` |
| `sentence.style.caption` | 画像の代替テキストで敬体と常体の混在を指摘する | `preset-jtf-style` | `1.1.5.図表のキャプション` |
| `sentence.style.consistency` | 見出し、本文、箇条書きのそれぞれで敬体と常体の混在を指摘する | `preset-ja-technical-writing` | `no-mix-dearu-desumasu` |
| `sentence.style.list` | リスト項目間で、末尾の句点の有無や文体がそろっていない箇所を指摘する | `preset-jtf-style` | `1.1.3.箇条書き` |
| `wording.synonyms` | 「サーバ」と「サーバー」のような同義語の表記が文書内で混在すると指摘する | - | `@textlint-ja/no-synonyms` |
| `wording.verbal-noun` | 「結果の確かめ」のように、動詞の連用形を名詞にした語を「の」で受ける形を指摘する | - | `yomiyasu-renyo-noun` |
| `markdown.colon` | 述語とコロンで終わる段落に、コードブロックやリストなどを続ける書き方を指摘する | `@textlint-ja/preset-ai-writing` | `no-ai-colon-continuation` |
| `markdown.emphasis.bold` | 太字にならず、本文に表示される `**` の組を直し、直せない組を指摘する | - | `yomiyasu-bold-not-rendered` |
| `markdown.emphasis.emoji` | 本文の絵文字を指摘する | - | `yomiyasu-emoji-prohibited` |
| `markdown.emphasis.emphasis` | 絵文字と太字の組み合わせや、見出し内の太字などを指摘する | `@textlint-ja/preset-ai-writing` | `no-ai-emphasis-patterns` |
| `markdown.emphasis.list` | リスト項目の先頭にある太字とコロンなどの組み合わせや、項目内の絵文字を指摘する | `@textlint-ja/preset-ai-writing`, `preset-anti-ai-slop` | `no-ai-list-formatting` |
| `english.spelling.common` | 一覧にある誤綴りと正しい表記を示す | - | `common-misspellings` |
| `english.spelling.dictionary` | 米国英語のHunspell辞書にない語を指摘する。設定に従って修正候補を出す | - | `spelling` |
| `wording.technical-style` | 冗長な表現、受け身、具体性を欠く語、表記の揺れなどを指摘する | `@textlint-ja/preset-ai-writing` | `ai-tech-writing-guideline` |

## 日本語の技術文書 {#technical-writing}

### `sentence.length` {#sentence-length}

```toml
[rules.sentence.length]
max = 100
skipPatterns = []
skipUrlStringLink = true
countBy = "codeunits"
```

`countBy` に `"codepoints"` を指定すると、UTF-16のコードユニットの代わりに文字数で数えます。`skipPatterns` は数えたくない文字列の[パターン](./configuration.md#patterns)です。 [設定例](./configuration.md#rules)

### `punctuation.comma-count.ascii` {#ja-comma-count-ascii}

```toml
[rules.punctuation.comma-count.ascii]
max = 3
```

### `sentence.kanji-run` {#max-kanji-continuous-len}

```toml
[rules.sentence.kanji-run]
max = 6
allow = []
```

`allow` には漢字の連続全体と一致する文字列を書きます。 [設定例](./configuration.md#rules)

### `punctuation.period.paragraph` {#ja-period-paragraph}

```toml
[rules.punctuation.period.paragraph]
periodMark = "。"
allowPeriodMarks = []
allowEmojiAtEnd = false
```

### `characters.invisible.control` {#invisible-characters-control}

```toml
[rules.characters.invisible.control]
allow = []
```

`allow` には許可する文字を1文字ずつ書きます。

### `punctuation.sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

```toml
[rules.punctuation.sentence-marks.prohibit]
allow = []
allowHalfWidthExclamation = false
allowFullWidthExclamation = false
allowHalfWidthQuestion = false
allowFullWidthQuestion = false
```

`allow` には、例外にする[パターン](./configuration.md#patterns)を書きます。各 `allowHalfWidth…` や `allowFullWidth…` の設定を `true` にすると、対応する記号を許可します。

### `characters.unnatural-alphabet` {#ja-unnatural-alphabet}

```toml
[rules.characters.unnatural-alphabet]
allow = ["a", "i", "u", "e", "o", "n", "/[A-Z]/"]
allowCommonCase = true
```

`allow` には、例外にする[パターン](./configuration.md#patterns)を書きます。

### `punctuation.comma-count.japanese` {#ja-comma-count-japanese}

```toml
[rules.punctuation.comma-count.japanese]
max = 3
strict = false
touten = "、"
kuten = "。"
```

`punctuation.comma-count.japanese`の`max`は0以上の整数です。`touten`と`kuten`は空でない文字列で、`kuten`は読点の数を0に戻す記号を決めるだけです。文の区切り方は変えません。

### `sentence.repetition.particles` {#ja-repetition-particles}

```toml
[rules.sentence.repetition.particles]
min_interval = 1
strict = false
allow = []
separatorCharacters = [".", "．", "。", "?", "!", "？", "！"]
commaCharacters = ["、", "，"]
```

`sentence.repetition.particles` の `min_interval` は1以上の整数です。`allow` の要素は、指摘しない助詞の文字列です。`separatorCharacters` は数えるトークンを選ぶときだけ使い、文の区切り方は変えません。

### `sentence.style.consistency` {#ja-style-consistency}

```toml
[rules.sentence.style.consistency]
preferInHeader = ""
preferInBody = "ですます"
preferInList = "である"
strict = false
```

`sentence.style.consistency`の`preferInHeader`・`preferInBody`・`preferInList`は、`""`(多いほうに合わせる)・`"ですます"`・`"である"`のどれかです。

### `sentence.successive-word` {#ja-no-successive-word}

```toml
[rules.sentence.successive-word]
allowOnomatopee = true
allow = []
```

`sentence.successive-word` の `allow` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書き、2つ目の語に当たれば指摘しません。

### `wording.redundancy` {#ja-no-redundant-expression}

```toml
[rules.wording.redundancy]
allowNodeTypes = ["BlockQuote", "Link", "ReferenceDef", "Code"]
dictOptions = {}
```

`wording.redundancy` の `allowNodeTypes` の要素は、`BlockQuote`・`ListItem`・`Link`・`LinkReference`・`Image`・`Emphasis`・`Strong`・`Delete`・`Code`・`ReferenceDef` のどれかです。`BlockQuote` と `ListItem` は、引用とリスト項目の中の段落を対象から外します。`Link` から `Delete` までは、一致の先頭がその要素の中にあれば指摘しません。`Code` と `ReferenceDef` は書けますが、何も変えません。

`wording.redundancy` の `dictOptions` は、`dict1` から `dict6` をキーにする表です。各キーの値は `disabled`(真偽値)と `allows`(パターンの配列)を指定できる表です。`allows` を指定した項目では既定の `allows` を上書きします。 [設定例](./configuration.md#rules)

## AIが多用する書き方 {#ai-writing-options}

`allows` の[パターン](./configuration.md#patterns)がルールの判定単位に当たると、その単位の指摘を外します。`disable…` を `true` にすると、対応する型の指摘を止めます。

### `markdown.emphasis.list` {#markdown-emphasis-list}

```toml
[rules.markdown.emphasis.list]
allows = []
disableBoldListItems = false
disableEmojiListItems = false
```

`allows` はリスト項目ごとに適用します。

### `expression.ai-vocabulary.hype` {#ai-vocabulary-hype}

```toml
[rules.expression.ai-vocabulary.hype]
allows = []
disableAbsolutenessPatterns = false
disableAbstractPatterns = false
disabledPredictivePatterns = false
```

`allows` は本文の範囲ごとに適用します。`disabledPredictivePatterns` は、元のtextlintルールと同じオプション名です。

### `markdown.emphasis.emphasis` {#markdown-emphasis-emphasis}

```toml
[rules.markdown.emphasis.emphasis]
allows = []
disableEmojiEmphasisPatterns = false
disableInfoPatterns = false
disableHeadingEmphasisPatterns = false
```

`allows` は段落、見出し、または段落を含む最も内側のリスト項目ごとに適用します。

### `markdown.colon` {#markdown-colon}

```toml
[rules.markdown.colon]
allows = []
disableCodeBlock = false
disableList = false
disableQuote = false
disableTable = false
```

`allows` は段落ごとに適用します。

### `wording.technical-style` {#technical-style}

```toml
[rules.wording.technical-style]
allows = []
disableRedundancyGuidance = false
disableVoiceGuidance = false
disableClarityGuidance = false
disableConsistencyGuidance = false
disableStructureGuidance = false
enableDocumentAnalysis = false
```

5つの `disable…Guidance` は順に、簡潔性、明確性、具体性、一貫性、構造化の判定を止めます。`allows` は段落ごとに適用します。

`enableDocumentAnalysis` を `true` にすると、指摘がある文書の先頭に指摘の件数とカテゴリ別の内訳を1件の指摘として出します。hookでは1行目が対象行のときだけ出します。

### `expression.ai-vocabulary.words` {#ai-vocabulary-words}

```toml
[rules.expression.ai-vocabulary.words]
allows = []
dictionaryMode = "append"
```

`allows` は、辞書に一致した箇所を除外する[パターン](./configuration.md#patterns)です。`dictionaryPath` にはJSONファイルのパスを書きます。相対パスは設定ファイルのあるディレクトリを基準にし、`~/` はホームディレクトリに展開します。`dictionaryMode` は、組み込みの辞書に足す `"append"` か、利用者の辞書だけを使う `"override"` です。

#### 辞書の書き方 {#ai-word-dictionary}

利用者の辞書は、textlintの `textlint-rule-preset-ai-words-ja` と同じ形のJSONです。

```json
{
  "entries": [
    { "message": "「再考」は言い換える", "tokens": [{ "pos": "名詞", "basic_form": "再考" }] }
  ]
}
```

`entries` の各項目は、指摘の文面の `message` (空でない文字列)と、期待するトークンの並びの `tokens` (空でない配列)を持ちます。項目のほかのキーは読みません。

`tokens` の要素は、トークンの項目の名前をキーにした表で、値は文字列か文字列の配列(どれかに一致)です。キーには `surface_form`・`pos`・`pos_detail_1`・`pos_detail_2`・`pos_detail_3`・`conjugated_type`・`conjugated_form`・`basic_form`・`reading`・`pronunciation` を書けます。`_` で始まるキーは一致を調べるときに使わず、`_skippable` (真偽値)が `true` のトークンは、一致しなければ飛ばして次のトークンを当てます。

### `punctuation.short-topic-comma` {#no-short-topic-comma}

```toml
[rules.punctuation.short-topic-comma]
maxLength = 5
```

`maxLength` は1以上の整数です。文頭から読点の手前までの文字数がこの値以下なら指摘します。

## 空白と字種 {#spacing}

`typography.inline-spacing`の4項目では、前後の空白を削除する側は `false`、空白がなければ指摘する側は `true` を指定します。

### `typography.spacing.boundary` {#ja-spacing-boundary}

既定値は `space` が `"never"`、`lintStyledNode` が `false`、`allows` が `[]` です。

`space` は `"never"`、`"always"` または `"alphabets"`・`"numbers"`・`"punctuation"` を選んだ配列です。`"always"` は `["alphabets", "numbers"]` と同じです。`"punctuation"` を含めると、`、`・`。` と半角英数字の間も判定します。

`lintStyledNode` を `true` にすると、見出しや強調などの本文も判定します。`allows` は、判定する並びの先頭が[パターン](./configuration.md#patterns)の一致範囲にあれば、その箇所を外す設定です。

### `typography.inline-spacing.code` {#ja-inline-spacing-code}

インラインコードの手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `typography.inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

強調の手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `typography.inline-spacing.link` {#ja-inline-spacing-link}

リンクの手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `typography.inline-spacing.strong` {#ja-inline-spacing-strong}

太字の手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `typography.alphabet-width.preferWidth` {#alphabet-width-preferWidth}

`typography.alphabet-width.preferWidth`の`prefer`は、全角英字を半角にする`"半角"`か、半角英字を全角にする`"全角"`です。既定値は`"半角"`です。`"全角"`は、インラインコードとURLを除く本文の英字をすべて全角にします。元のソースの英字を置き換えるので、`&amp;`のような文字参照の英字も全角になり、文字参照として読まれなくなります。

## 括弧の空白 {#jtf-style}

### `typography.brackets.adjacent` {#3.3}

`typography.brackets.adjacent`のオプションは、`allowOutsideHalfParentheses`(真偽値、既定値 `true`)と `requireOutsideHalfParentheses`(真偽値、既定値 `false`)です。`allowOutsideHalfParentheses = true` は、半角の `(` の前と `)` の後ろの空白のうち、括弧に接する文字が半角空白のものを削除しません。`日本語 (補足) です` の空白は残り、`日本語　(補足)` の全角空白は削除します。`requireOutsideHalfParentheses = true` は、日本語の文字に接した半角の `(` と `)` を、外側に半角空白を入れるよう指摘します。2つを `allowOutsideHalfParentheses = false` と `requireOutsideHalfParentheses = true` の組で書くと、削除した空白を求め続けるので、設定の不正です。

## ひらがな・同義語 {#japanese-wording}

### `characters.hiragana.auxiliary` {#ja-hiragana-auxiliary}

`rulePath` にYAMLファイルのパスを書くと、組み込みの辞書を置き換えます。省くと組み込みの辞書を使います。相対パスは設定ファイルのあるディレクトリを基準にし、`~/` はホームディレクトリに展開します。

`rulePath` の辞書は、textlintと同じ形のYAMLです。

```yaml
message: ひらがなで書く補助動詞
dict:
  - expected: いたし
    tokens:
      - surface_form: 致し
        pos: 動詞
        pos_detail_1: 非自立
```

`message` は空でない文字列で、指摘の文面の先頭に使います(`ひらがなで書く補助動詞: 「致し」を「いたし」にする`)。`dict` は空でない配列です。各項目は、置き換え後の語の `expected` (文字列)と、期待するトークンの並びの `tokens` (空でない配列)を持ちます。項目のほかのキー(`extensions` など)は読みません。`tokens` の要素は、`expression.ai-vocabulary.words` の利用者の辞書と同じく読みます。 [トークンの書き方](#ai-word-dictionary)

### `characters.hiragana.noun` {#ja-hiragana-noun}

`characters.hiragana.noun`の`detection_hou_kata`を`false`にすると`ほう`にする項目を、`detection_ue`を`false`にすると`うえ`にする項目を当てません。どちらも既定値は`true`です。

### `characters.hiragana.adverb` {#ja-hiragana-adverb}

`rulePath`にYAMLファイルのパスを書くと、組み込みの副詞の辞書を置き換えます。省くと組み込みの辞書を使います。 [パスとYAMLの書き方](#ja-hiragana-auxiliary)

### `wording.synonyms` {#ja-synonyms}

`allows` と `preferWords` は、辞書の見出しと比べる文字列の配列です。既定値はどちらも空です。

- `allows` に書いた表記は指摘から外します。その表記を含む集まりには `preferWords` の指定も適用しません。
- `preferWords` に書いた表記と同じ集まりでは、ほかの表記を指摘します。同じ集まりに複数書いた場合は、配列で先にある表記を優先します。
- `allowAlphabet` と `allowNumber` は、`true` なら、英字の表記と、数字を含む表記や漢数字1字の表記をそれぞれ対象から外します。
- `allowLexeme` は、`true` なら同義語を語彙番号ごとの集まりに分けます。

3つの `allow…` の既定値はすべて `true` です。

```toml
[rules]
wording.synonyms = { preferWords = ["サーバー"] }
```

## 日付とリンク {#general}

### `markdown.date-weekday-mismatch` {#date-weekday-mismatch}

- `lang` は `"ja"` か `"en"` で、書くとその言語の曜日だけを確かめます。書かなければ両方を確かめます
- `useCurrentYearIfMissing` を `true` にすると、年の無い日付(`4月23日`・`4/23`・`April 23`)を `currentYear` の年として確かめます。既定値は `false` です
- `currentYear` は1以上の整数で、`今年`・`本年` の日付と、年を補う日付に使う年です。書かなければ、実行した時点のシステムの年(UTC)です

### `markdown.links` {#no-dead-link}

外部URLへの接続は `jafix check` で行います。`jafix fix` とhookではローカルのファイルだけを確認します。

- `checkRelative` の既定値は `true` です。`false` にすると、相対のリンクを確かめません。`/` で始まる絶対パスは確かめます
- `baseURI` は、相対のリンクを解決する基準で、空でない文字列です。`http://`・`https://`・`file://` で始まればURL、それ以外はパスです。パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。末尾の `/` の有無によらず、ディレクトリとして扱います
- `ignore` は、確かめない宛先のglobの配列です。既定値は空の配列です。解決する前の宛先の文字列に当てます。`exclude` と同じく、`*` と `?` は `/` をまたがず、`**` はまたぎます
- `ignoreRedirects` を `true` にすると、リダイレクトする宛先を指摘しません
- `preferGET` は、最初から `GET` で要求するoriginのURLの配列です(`["https://example.com"]`)。既定値は空の配列です
- `retry` は再試行の上限(0以上の整数、既定値は3)です。`concurrency` は同時に確かめる数(1以上の整数、既定値は8)です
- `userAgent` は要求の `User-Agent` で、空でない文字列です。書かなければ `jafix-no-dead-link/<jafixのversion>` です
- `maxRetryTime` と `maxRetryAfterTime` は、再試行の前に待つ時間の上限です。秒数を0以上の整数で指定します。既定値はどちらも10秒です。応答に `Retry-After` があればその秒数を `maxRetryAfterTime` まで待ちます。無ければ、`回数 ** 2 * 100` ミリ秒を `maxRetryTime` まで待ちます。上限を超えれば、待たずに再試行します
- `httpOnly` を `true` にすると、すべての宛先を `baseURI` を基準にURLとして解決します。`baseURI` が無ければ、相対のリンクと `/` で始まる絶対パスを確かめません

## 英語の文章 {#english}

### `english.terminology` {#terminology}

`terms` に英語の用語と置き換え先を指定すると、`jafix fix` とhookで該当箇所を直せます。組み込みの辞書に当たった箇所は指摘になります。

- `terms` は、項目の配列か、項目の配列を書いたファイルのパスです。既定値は空の配列です。ファイルはJSONか、`//` と `/* */` のコメントを持つJSONで、末尾のカンマは書けません。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。項目の正規表現は、`i`・`m`・`u` を付けたJavaScriptの正規表現として読みます
- `skip` は、対象から外す型の名前の配列です。型の名前は `custom.pattern` の `allowNodeTypes` と同じで、書くと既定の `["BlockQuote"]` を置き換えます
- `defaultTerms` の既定値は `true` です。`false` にすると、組み込みの辞書を使いません
- `exclude` は、使わない項目を書いた文字列の配列です。既定値は空の配列です。文字列の項目は項目の全体と、配列の項目は1つ目の要素と比べます

`terms` のファイルは、次のように書きます。

```json
[
  // 文字列の項目は、正しい表記を書く
  "jafix",
  // 配列の項目は、正規表現と置き換え後の文字列を書く
  ["front[- ]end(\\w*)", "frontend$1"]
]
```

[設定例](./rule-examples.mdx#english.terminology) · [置き換えの適用順](./rule-behavior.md#application)

### `english.spelling.dictionary` {#spelling}

辞書と頻出する誤綴りの両方に当たる場合は、正しい綴りを示す指摘だけを表示します。

プロジェクトで使う技術用語や固有名詞が指摘されたら、`skipPatterns` に書いて除外できます。
次の例は、`english.spelling.dictionary` を有効にし、列挙した語を大文字と小文字の区別なく除外します。

```toml
[rules.english.spelling.dictionary]
skipPatterns = [
  '/\b(?:strikethrough|profiler|bicubic|grayscale|keypoints|monospaced|Linux)\b/i',
]
```

- `language` は `"en"` だけを書けます
- `skipPatterns` の既定値は空の配列です。要素は、「[パターン](./configuration.md#patterns)」の書き方で書きます。本文の範囲かaltに当てた一致と重なる語は、端が接するだけでも指摘しません
- `wordDefinitionRegexp` は、`/source/flags` の形の文字列です。既定値は `/\b[\w']+\b/g` です。書いたフラグ(`i`・`m`・`s`)のまま当て、`g` の有無は結果を変えません。空の一致は語にしません
- `suggestCorrections` の既定値は `true` です。`false` にすると、候補を文面に入れません

### `english.spelling.common` {#spelling-common}

`ignore` に書いた語は大文字と小文字を区別せずに対象から外します。既定値は空の配列です。

### `english.write-good` {#write-good}

`english.write-good` は、段落の直下にあり引用の中でない本文の範囲に、次の9つの判定を当てます。リスト項目の中の段落も見て、見出し・表のセル・リンクの文字列・強調・太字の中は見ません。`eprime` 以外の8つは、設定に書かなくても当てます。判定の名前のキーを `false` にすると、その判定を止めます。

- `weasel`: 曖昧な語(`very`・`clearly` など)
- `illusion`: 直前の語の繰り返し(`the the`)
- `so`: 文頭の `so`
- `thereIs`: 文頭の `there is`・`there are`
- `passive`: 受動態の形の句(`was done`)
- `adverb`: 意味を弱める語(`really`・`just` など)
- `tooWordy`: 冗長か不要な句
- `cliches`: 決まり文句
- `eprime`: be動詞の形

`whitelist` は、指摘から外す文字列の配列です。出現と重なる指摘を除き、大文字と小文字は区別します。既定値は空の配列です。

## 辞書とパターン {#custom-rules}

英語の用語を辞書でそろえる設定は、[terminology](#terminology)を参照してください。

### `custom.prh` {#prh}

#### 辞書ファイルと対象の設定 {#prh-options}

辞書ファイルのパスは `rulePaths`、辞書を直接書く場合は `ruleContents` に指定します。どちらかに辞書を1つ以上指定してください。`custom.prh = true` だけの設定は不正です。

| オプション | 指定する値と動作 |
| --- | --- |
| `rulePaths` | 空でないパス文字列の配列。相対パスは設定ファイルのあるディレクトリを基準にし、`~/` はホームディレクトリに展開します。 |
| `ruleContents` | 辞書を書いた文字列の配列。 |
| `checkLink`、`checkBlockQuote`、`checkEmphasis` | `true` にすると、それぞれリンクの文字列、引用、強調(`*x*`)を対象にします。既定値は3つとも `false` です。 |
| `checkHeader`、`checkParagraph` | `false` にすると、それぞれ見出し、段落を対象から外します。既定値は2つとも `true` です。 |

裸のURLと自動リンクの文字列は対象外です。textlint-rule-prhの `checkCodeComment` と `debug` は指定できません。

```toml
[rules.custom.prh]
rulePaths = ["dict/prh.yml", "~/dict/shared.yml"]
ruleContents = ["rules:\n  - expected: JavaScript\n"]
checkBlockQuote = true
```

#### 辞書のYAMLと指定できるキー {#prh-dictionary-format}

辞書はprh 6.1.0のYAMLで書きます。`expected` に置き換え後の文字列を、`pattern` に置き換え前の正規表現か文字列を書きます。

```yaml
imports:
  - path: ./common.yml
    ignoreRules:
      - expected: サーバ
rules:
  - expected: サーバー
    pattern: /サーバ(?!ー)/
    prh: 長音符を付ける
    specs:
      - from: サーバの設定
        to: サーバーの設定
  - expected: JavaScript
```

`rules` の各要素には、文字列か次のキーを持つ表を書けます。文字列だけを書いた場合は、その文字列を `expected` として使います。`expected` だけのルールは、英数字の大文字・小文字と全角・半角を区別せずに当て、英数字以外の正規表現の記号は文字そのものとして扱います。

| キー | 内容 |
| --- | --- |
| `expected` | 置き換え後の文字列(必須)。`$1` から `$99` で捕捉グループを参照できます。 |
| `pattern` | 置き換え前の正規表現または文字列。文字列の配列も指定できます。 |
| `patterns` | `pattern` と同じ形式。`pattern` を省いた場合に使います。 |
| `regexpMustEmpty` | `$1` の形で番号を指定します。指定したグループが空でない一致は対象から外します。 |
| `options` | 真偽値の `wordBoundary` を指定できます。`true` の場合は、正規表現全体を `\b` で挟みます。 |
| `specs` | `from` と `to` の組の配列。辞書を読み込むときに、そのルールを `from` に当てた結果が `to` と等しいかを確かめます。 |
| `prh` | 指摘の文面に添える補足。 |

`expected` で捕捉グループを参照するときは、`$` の後ろの2桁までを1つの番号として読みます。`$01` は1番目のグループです。`$0` と捕捉グループの数を超える番号は、書いたまま残します。

`version`、`meta`、`targets` と未知のキーは読み飛ばします。

#### 辞書の読み込み順と取り込み {#prh-imports}

jafixは `rulePaths`、`ruleContents` の順に辞書を読みます。それぞれ、配列に書いた順です。辞書に `imports` があれば、その辞書のルールを読んだ後、参照先を `imports` の順に取り込みます。

複数の辞書で `expected` が同じなら、先に読んだ辞書のルールを残します。`imports` で取り込む辞書との重複も同じです。同じ辞書の中の重複は、prh 6.1.0と同じくすべて残します。

`imports` の相対パスは、取り込む側の辞書ファイルがあるディレクトリを基準にします。`ruleContents` に書いた辞書の中では、設定ファイルのあるディレクトリを基準にします。`imports` の要素に `disableImports = true` を書くと、取り込む辞書の `imports` は読み飛ばします。`ignoreRules` は、取り込む辞書から `expected` または `pattern` の文字列が等しいルールを外します。

### `custom.pattern` {#textlint-rule-pattern}

#### パターンのキーと対象範囲 {#pattern-options}

`patterns` に、パターンと指摘の文面を持つ表を1つ以上書きます。

| キー | 内容 |
| --- | --- |
| `message` | 指摘の文面に使う空でない文字列(必須)。 |
| `pattern` | 本文と比べる空でない文字列(必須)。 |
| `replace` | 置き換え後の文字列。`""` を指定すると一致を削除します。 |
| `allows` | 一致した文字列を指摘から外すパターンの配列。 |
| `allowNodeTypes` | この要素の対象から外す型の名前の配列。 |

`replace` を持つ要素は修正になります。`$1` から `$9` で捕捉グループを参照でき、参加しなかったグループと存在しない番号は書いたまま残します。`replace` を省いた要素は指摘になります。

`allowNodeTypes` には、`Paragraph`、`Header`、`BlockQuote`、`List`、`ListItem`、`Table`、`TableRow`、`TableCell`、`Emphasis`、`Strong`、`Delete`、`Link`、`LinkReference` を書けます。配列の要素ごとに、指定した型を除く本文を調べます。

#### 日付の置き換えとTODOの指摘の例 {#pattern-examples}

```toml
[[rules.custom.pattern.patterns]]
message = "日付はYYYY-MM-DDで書く"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
allows = ["/1000/01/01/"]
allowNodeTypes = ["BlockQuote"]

[[rules.custom.pattern.patterns]]
message = "TODOを残さない"
pattern = "/TODO:/i"
```

### 正規表現 {#regex}

正規表現は `/source/flags` の形で書きます。認識するフラグはルールによって異なります。正規表現の書き方は[パターン](./configuration.md#patterns)を参照してください。

| 設定 | 正規表現を見分ける形 | 常に付く | 書いたときに付く | 無視する |
| --- | --- | --- | --- | --- |
| `custom.prh` | `^/(.*)/([gimsuy]*)$` | `g`、`m`、`u` | `i`、`s` | `y` |
| `custom.pattern` | `^/(.+)/([guimysd]*)$` | `g`、`u` | `i`、`m`、`s` | `d` |

`custom.pattern` に `y` を指定すると、設定が不正になります。

[置き換えの適用順と競合](./rule-behavior.md#application)
