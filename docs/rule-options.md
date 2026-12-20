# ルールのオプション

設定ファイルの `[builtin]` に指定できるオプションと既定値をルールIDごとに示します。日本語の技術文書とAIが多用する書き方の節では、既定値をコード例に示しています。実際に使われる値は校正のレベルや設定ファイルによって変わります。 [設定の書き方](./configuration.md#rules) · [ルールの種類と初期状態](./rules.md) · [ルールの例](./rule-examples.mdx)

## 目的ごとにまとめたルールと旧ID {#groups}

ルールに`true`を指定すると全項目が有効になり、`false`で全項目が無効になります。表を指定すると、presetや共通設定で有効だった項目も含めて、書いた項目だけを選び直します。たとえば次の設定では、コードとリンクの前後だけを調べます。

```toml
[builtin]
ja-inline-spacing = { code = true, link = true }
```

`jafix rules`は1項目でも有効ならルールを「有効」と表示します。指摘と無効化コメントには、設定キーの最初のドットより前のルールIDを使います。たとえば`ja-inline-spacing`を無効にするとコードとリンクの両方が対象外になります。

同じ箇所に複数の判定が当たる場合、閉じ忘れは文単位の判定を、ひらがな表記は品詞を示す指摘を優先します。禁止した感嘆符や疑問符には、字幅や直後の空白を指摘しません。

| 設定キー | 旧ID | 有効にするpreset | 判定内容 |
| --- | --- | --- | --- |
| `ja-alnum-spacing.outer` | `space-between-ja-and-alnum` | 既定 | 日本語の文字と半角英数字の間の空白を削除する |
| `ja-alnum-spacing.boundary` | `ja-space-between-half-and-full-width` | `preset-ja-spacing` | 設定に応じて全角文字と半角英数字の間の空白を削除するか、空白が必要な箇所を指摘する |
| `ja-alnum-spacing.ascii` | `3.1.1.全角文字と半角文字の間` | `preset-jtf-style` | 和文の文字と半角英数字の間の半角空白を削除する |
| `ja-paren-spacing.outer` | `space-between-ja-and-paren` | 既定 | 日本語の文字と括弧の間の空白を削除する |
| `ja-paren-spacing.brackets` | `ja-no-space-around-parentheses` | `preset-ja-spacing` | 対象の括弧の内側と外側の空白を削除する |
| `ja-paren-spacing.all` | `3.3.かっこ類と隣接する文字の間のスペースの有無` | `preset-jtf-style` | 括弧の内側と外側の空白を削除する。設定によっては半角丸括弧の外側に空白が必要な箇所も指摘する |
| `ja-inline-spacing.code` | `ja-space-around-code` | `preset-ja-spacing` | 日本語の文字とインラインコードの間の空白を、前後それぞれの設定に従って扱う |
| `ja-inline-spacing.emphasis` | `ja-space-around-emphasis` | - | 日本語の文字と強調の間の空白を、前後それぞれの設定に従って扱う |
| `ja-inline-spacing.link` | `ja-space-around-link` | `preset-ja-spacing` | 日本語の文字とリンクの間の空白を、前後それぞれの設定に従って扱う |
| `ja-inline-spacing.strong` | `ja-space-around-strong` | - | 日本語の文字と太字の間の空白を、前後それぞれの設定に従って扱う |
| `ja-sentence-marks.prohibit` | `no-exclamation-question-mark` | `preset-ja-technical-writing` | 感嘆符と疑問符を指摘する |
| `ja-sentence-marks.afterExclamation` | `ja-space-after-exclamation` | `preset-ja-spacing` | 文末の全角感嘆符の後に別の文が続く箇所で、半角空白を指摘する |
| `ja-sentence-marks.afterQuestion` | `ja-space-after-question` | `preset-ja-spacing` | 文末の全角疑問符の後に別の文が続く箇所で、半角空白を指摘する |
| `ja-sentence-marks.exclamation` | `4.2.1.感嘆符(！)` | `preset-jtf-style` | 和文の半角感嘆符や、文末の全角感嘆符に続く半角空白を指摘する |
| `ja-sentence-marks.question` | `4.2.2.疑問符(？)` | `preset-jtf-style` | 和文の半角疑問符や、文末の全角疑問符に続く半角空白を指摘する |
| `ja-pairs.sentence` | `no-unmatched-pair` | 既定, `preset-ja-technical-writing` | 対になる括弧や引用符の片方が欠けている箇所を指摘する |
| `ja-pairs.quotes` | `4.3.3.かぎかっこ「」` | `preset-jtf-style` | 段落内で対にならないかぎ括弧を指摘する |
| `ja-pairs.doubleQuotes` | `4.3.4.二重かぎかっこ『』` | `preset-jtf-style` | 段落内で対にならない二重かぎ括弧を指摘する |
| `ja-pairs.asciiQuotes` | `4.3.5.二重引用符` | `preset-jtf-style` | 段落内で半角の二重引用符が奇数個なら指摘する |
| `ja-pairs.braces` | `4.3.6.中かっこ{ }` | `preset-jtf-style` | 段落内で対にならない波括弧を指摘する |
| `ja-pairs.angles` | `4.3.7.山かっこ<>` | `preset-jtf-style` | 段落内で対にならない山括弧を指摘する。矢印や `<=` などは対象から外す |
| `ja-style.consistency` | `no-mix-dearu-desumasu` | `preset-ja-technical-writing` | 見出し、本文、箇条書きのそれぞれで敬体と常体の混在を指摘する |
| `ja-style.body` | `1.1.1.本文` | `preset-jtf-style` | 本文の敬体と常体を数え、混在していれば少数側を指摘する |
| `ja-style.list` | `1.1.3.箇条書き` | `preset-jtf-style` | リスト項目間で、末尾の句点の有無や文体がそろっていない箇所を指摘する |
| `ja-style.caption` | `1.1.5.図表のキャプション` | `preset-jtf-style` | 画像の代替テキストで敬体と常体の混在を指摘する |
| `ja-hiragana.auxiliary` | `ja-hiragana-hojodoushi` | - | 「お願い致します」の「致し」など、補助動詞を漢字で書いた箇所を指摘する |
| `ja-hiragana.noun` | `ja-keishikimeishi` | - | 形式名詞を漢字で書いた箇所を指摘する。「ほう」と「うえ」は設定で対象から外せる |
| `ja-hiragana.adverb` | `ja-hiragana-fukushi` | - | 「既に」など、ひらがなで書く副詞を漢字で書いた箇所を指摘する |
| `ja-hiragana.pronoun` | `ja-hiragana-daimeishi` | - | 「何処」など、ひらがなで書く代名詞を漢字で書いた箇所を指摘する |
| `ja-hiragana.dictionary` | `2.2.1.ひらがなと漢字の使い分け` | - | 「予め」など、ひらがなで書く語を漢字で表した箇所を指摘する |
| `ja-dash.decoration` | `yomiyasu-dash-decoration` | - | 補足や余韻のために置いたダッシュ(`——`)を指摘する |
| `ja-dash.insertion` | `yomiyasu-dash-insertion` | - | 「今日——正確には昨日——」のように、ダッシュで挟んだ挿入句を指摘する |
| `ja-dash.listEnding` | `yomiyasu-dash-list-ending` | - | 「速さ、軽さ、静けさ──。」のように、名詞の並びをダッシュで終える文を指摘する |
| `ja-dash.character` | `4.2.9.ダッシュ(-)` | `preset-jtf-style` | 和文のダッシュ(U+2012〜U+2015)を指摘する |
| `draft-residue.instruction` | `yomiyasu-instruction-residue` | `preset-anti-ai-slop` | 本文に残った執筆時の指示や、参照先のない範囲の除外を指摘する |
| `draft-residue.placeholder` | `yomiyasu-placeholder-residue` | `preset-anti-ai-slop` | `〇〇`・`XXX`・`[ここに〜]`・`【要確認】` など、本文に残った仮置きの文字を指摘する |
| `draft-residue.chat` | `yomiyasu-chat-response` | `preset-anti-ai-slop` | 「ご質問ありがとうございます」など、本文に残ったチャット応答の定型句を指摘する |
| `ja-comma-count.ascii` | `max-comma` | `preset-ja-technical-writing` | 1文の中の半角カンマが上限を超えると指摘する |
| `ja-comma-count.japanese` | `max-ten` | `preset-ja-technical-writing` | 1文の中の読点が上限を超えると指摘する |
| `alphabet-width.preferWidth` | `no-mixed-zenkaku-and-hankaku-alphabet` | - | アルファベットを設定に従って半角か全角にそろえる |
| `alphabet-width.half` | `2.1.9.アルファベット` | `preset-jtf-style` | 全角のアルファベットを半角にする |
| `ja-katakana.width` | `no-hankaku-kana` | `preset-ja-technical-writing` | 半角カナを全角カナにする |
| `ja-katakana.spelling` | `2.1.5.カタカナ` | - | 半角カナを全角にし、辞書にあるカタカナ語の表記を指摘する |
| `ja-katakana.middleDot` | `4.2.4.中黒(・)` | `preset-jtf-style` | 半角の中黒を全角にする |

## 日本語の技術文書 {#technical-writing}

### `sentence-length` {#sentence-length}

```toml
[builtin.sentence-length]
max = 100
skipPatterns = []
skipUrlStringLink = true
countBy = "codeunits"
```

`countBy` に `"codepoints"` を指定すると、UTF-16のコードユニットの代わりに文字数で数えます。`skipPatterns` は数えたくない文字列の[パターン](./configuration.md#patterns)です。 [設定例](./configuration.md#rules)

### `ja-comma-count.ascii` {#ja-comma-count-ascii}

```toml
[builtin.ja-comma-count.ascii]
max = 3
```

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

```toml
[builtin.max-kanji-continuous-len]
max = 6
allow = []
```

`allow` には漢字の連続全体と一致する文字列を書きます。 [設定例](./configuration.md#rules)

### `ja-no-mixed-period` {#ja-no-mixed-period}

```toml
[builtin.ja-no-mixed-period]
periodMark = "。"
allowPeriodMarks = []
allowEmojiAtEnd = false
```

### `no-invalid-control-character` {#no-invalid-control-character}

```toml
[builtin.no-invalid-control-character]
allow = []
```

`allow` には許可する文字を1文字ずつ書きます。

### `ja-sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

```toml
[builtin.ja-sentence-marks.prohibit]
allow = []
allowHalfWidthExclamation = false
allowFullWidthExclamation = false
allowHalfWidthQuestion = false
allowFullWidthQuestion = false
```

`allow` には、例外にする[パターン](./configuration.md#patterns)を書きます。各 `allowHalfWidth…` や `allowFullWidth…` の設定を `true` にすると、対応する記号を許可します。

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

```toml
[builtin.ja-unnatural-alphabet]
allow = ["a", "i", "u", "e", "o", "n", "/[A-Z]/"]
allowCommonCase = true
```

`allow` には、例外にする[パターン](./configuration.md#patterns)を書きます。

### `ja-comma-count.japanese` {#ja-comma-count-japanese}

```toml
[builtin.ja-comma-count.japanese]
max = 3
strict = false
touten = "、"
kuten = "。"
```

`ja-comma-count.japanese`の`max`は0以上の整数です。`touten`と`kuten`は空でない文字列で、`kuten`は読点の数を0に戻す記号を決めるだけです。文の区切り方は変えません。

### `no-doubled-joshi` {#no-doubled-joshi}

```toml
[builtin.no-doubled-joshi]
min_interval = 1
strict = false
allow = []
separatorCharacters = [".", "．", "。", "?", "!", "？", "！"]
commaCharacters = ["、", "，"]
```

`no-doubled-joshi` の `min_interval` は1以上の整数です。`allow` の要素は、指摘しない助詞の文字列です。`separatorCharacters` は数えるトークンを選ぶときだけ使い、文の区切り方は変えません。

### `ja-style.consistency` {#ja-style-consistency}

```toml
[builtin.ja-style.consistency]
preferInHeader = ""
preferInBody = "ですます"
preferInList = "である"
strict = false
```

`ja-style.consistency`の`preferInHeader`・`preferInBody`・`preferInList`は、`""`(多いほうに合わせる)・`"ですます"`・`"である"`のどれかです。

### `ja-no-successive-word` {#ja-no-successive-word}

```toml
[builtin.ja-no-successive-word]
allowOnomatopee = true
allow = []
```

`ja-no-successive-word` の `allow` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書き、2つ目の語に当たれば指摘しません。

### `ja-no-redundant-expression` {#ja-no-redundant-expression}

```toml
[builtin.ja-no-redundant-expression]
allowNodeTypes = ["BlockQuote", "Link", "ReferenceDef", "Code"]
dictOptions = {}
```

`ja-no-redundant-expression` の `allowNodeTypes` の要素は、`BlockQuote`・`ListItem`・`Link`・`LinkReference`・`Image`・`Emphasis`・`Strong`・`Delete`・`Code`・`ReferenceDef` のどれかです。`BlockQuote` と `ListItem` は、引用とリスト項目の中の段落を対象から外します。`Link` から `Delete` までは、一致の先頭がその要素の中にあれば指摘しません。`Code` と `ReferenceDef` は書けますが、何も変えません。

`ja-no-redundant-expression` の `dictOptions` は、`dict1` から `dict6` をキーにする表です。各キーの値は `disabled`(真偽値)と `allows`(パターンの配列)を指定できる表です。`allows` を指定した項目では既定の `allows` を上書きします。 [設定例](./configuration.md#rules)

## AIが多用する書き方 {#ai-writing-options}

`allows` の[パターン](./configuration.md#patterns)がルールの判定単位に当たると、その単位の指摘を外します。`disable…` を `true` にすると、対応する型の指摘を止めます。

### `no-ai-list-formatting` {#no-ai-list-formatting}

```toml
[builtin.no-ai-list-formatting]
allows = []
disableBoldListItems = false
disableEmojiListItems = false
```

`allows` はリスト項目ごとに適用します。

### `no-ai-hype-expressions` {#no-ai-hype-expressions}

```toml
[builtin.no-ai-hype-expressions]
allows = []
disableAbsolutenessPatterns = false
disableAbstractPatterns = false
disabledPredictivePatterns = false
```

`allows` は本文の範囲ごとに適用します。`disabledPredictivePatterns` は、元のtextlintルールと同じオプション名です。

### `no-ai-emphasis-patterns` {#no-ai-emphasis-patterns}

```toml
[builtin.no-ai-emphasis-patterns]
allows = []
disableEmojiEmphasisPatterns = false
disableInfoPatterns = false
disableHeadingEmphasisPatterns = false
```

`allows` は段落、見出し、または段落を含む最も内側のリスト項目ごとに適用します。

### `no-ai-colon-continuation` {#no-ai-colon-continuation}

```toml
[builtin.no-ai-colon-continuation]
allows = []
disableCodeBlock = false
disableList = false
disableQuote = false
disableTable = false
```

`allows` は段落ごとに適用します。

### `ai-tech-writing-guideline` {#ai-tech-writing-guideline}

```toml
[builtin.ai-tech-writing-guideline]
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

### `no-ai-words` {#no-ai-words}

```toml
[builtin.no-ai-words]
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

### `no-short-topic-comma` {#no-short-topic-comma}

```toml
[builtin.no-short-topic-comma]
maxLength = 5
```

`maxLength` は1以上の整数です。文頭から読点の手前までの文字数がこの値以下なら指摘します。

## 空白と字種 {#spacing}

前後の空白を調べる4ルールでは、前後の空白を削除する側は `false`、空白がなければ指摘する側は `true` を指定します。

### `ja-alnum-spacing.boundary` {#ja-alnum-spacing-boundary}

既定値は `space` が `"never"`、`lintStyledNode` が `false`、`allows` が `[]` です。

`space` は `"never"`、`"always"` または `"alphabets"`・`"numbers"`・`"punctuation"` を選んだ配列です。`"always"` は `["alphabets", "numbers"]` と同じです。`"punctuation"` を含めると、`、`・`。` と半角英数字の間も判定します。

`lintStyledNode` を `true` にすると、見出しや強調などの本文も判定します。`allows` は、判定する並びの先頭が[パターン](./configuration.md#patterns)の一致範囲にあれば、その箇所を外す設定です。

### `ja-inline-spacing.code` {#ja-inline-spacing-code}

インラインコードの手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `ja-inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

強調の手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `ja-inline-spacing.link` {#ja-inline-spacing-link}

リンクの手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `ja-inline-spacing.strong` {#ja-inline-spacing-strong}

太字の手前は `before`、直後は `after` で指定します。既定値はどちらも `false` です。

### `alphabet-width.preferWidth` {#alphabet-width-preferWidth}

`alphabet-width.preferWidth`の`prefer`は、全角英字を半角にする`"半角"`か、半角英字を全角にする`"全角"`です。既定値は`"半角"`です。`"全角"`は、インラインコードとURLを除く本文の英字をすべて全角にします。元のソースの英字を置き換えるので、`&amp;`のような文字参照の英字も全角になり、文字参照として読まれなくなります。

## JTFスタイルガイド {#jtf-style}

### `ja-paren-spacing.all` {#3.3}

`3.3` のオプションは、`allowOutsideHalfParentheses`(真偽値、既定値 `true`)と `requireOutsideHalfParentheses`(真偽値、既定値 `false`)です。`allowOutsideHalfParentheses = true` は、半角の `(` の前と `)` の後ろの空白のうち、括弧に接する文字が半角空白のものを削除しません。`日本語 (補足) です` の空白は残り、`日本語　(補足)` の全角空白は削除します。`requireOutsideHalfParentheses = true` は、日本語の文字に接した半角の `(` と `)` を、外側に半角空白を入れるよう指摘します。2つを `allowOutsideHalfParentheses = false` と `requireOutsideHalfParentheses = true` の組で書くと、削除した空白を求め続けるので、設定の不正です。

## ひらがな・同義語 {#japanese-wording}

### `ja-hiragana.auxiliary` {#ja-hiragana-auxiliary}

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

`message` は空でない文字列で、指摘の文面の先頭に使います(`ひらがなで書く補助動詞: 「致し」を「いたし」にする`)。`dict` は空でない配列です。各項目は、置き換え後の語の `expected` (文字列)と、期待するトークンの並びの `tokens` (空でない配列)を持ちます。項目のほかのキー(`extensions` など)は読みません。`tokens` の要素は、`no-ai-words` の利用者の辞書と同じく読みます。 [トークンの書き方](#ai-word-dictionary)

### `ja-hiragana.noun` {#ja-hiragana-noun}

`ja-hiragana.noun`の`detection_hou_kata`を`false`にすると`ほう`にする項目を、`detection_ue`を`false`にすると`うえ`にする項目を当てません。どちらも既定値は`true`です。

### `ja-hiragana.adverb` {#ja-hiragana-adverb}

`rulePath`にYAMLファイルのパスを書くと、組み込みの副詞の辞書を置き換えます。省くと組み込みの辞書を使います。 [パスとYAMLの書き方](#ja-hiragana-auxiliary)

### `@textlint-ja/no-synonyms` {#textlint-ja-no-synonyms}

`allows` と `preferWords` は、辞書の見出しと比べる文字列の配列です。既定値はどちらも空です。

- `allows` に書いた表記は指摘から外します。その表記を含む集まりには `preferWords` の指定も適用しません。
- `preferWords` に書いた表記と同じ集まりでは、ほかの表記を指摘します。同じ集まりに複数書いた場合は、配列で先にある表記を優先します。
- `allowAlphabet` と `allowNumber` は、`true` なら、英字の表記と、数字を含む表記や漢数字1字の表記をそれぞれ対象から外します。
- `allowLexeme` は、`true` なら同義語を語彙番号ごとの集まりに分けます。

3つの `allow…` の既定値はすべて `true` です。

```toml
[builtin]
"@textlint-ja/no-synonyms" = { preferWords = ["サーバー"] }
```

## 日付とリンク {#general}

### `date-weekday-mismatch` {#date-weekday-mismatch}

- `lang` は `"ja"` か `"en"` で、書くとその言語の曜日だけを確かめます。書かなければ両方を確かめます
- `useCurrentYearIfMissing` を `true` にすると、年の無い日付(`4月23日`・`4/23`・`April 23`)を `currentYear` の年として確かめます。既定値は `false` です
- `currentYear` は1以上の整数で、`今年`・`本年` の日付と、年を補う日付に使う年です。書かなければ、実行した時点のシステムの年(UTC)です

### `no-dead-link` {#no-dead-link}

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

### `terminology` {#terminology}

`terms` に英語の用語と置き換え先を指定すると、`jafix fix` とhookで該当箇所を直せます。組み込みの辞書に当たった箇所は指摘になります。

- `terms` は、項目の配列か、項目の配列を書いたファイルのパスです。既定値は空の配列です。ファイルはJSONか、`//` と `/* */` のコメントを持つJSONで、末尾のカンマは書けません。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。項目の正規表現は、`i`・`m`・`u` を付けたJavaScriptの正規表現として読みます
- `skip` は、対象から外す型の名前の配列です。型の名前は `@textlint-rule/pattern` の `allowNodeTypes` と同じで、書くと既定の `["BlockQuote"]` を置き換えます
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

[設定例](./rule-examples.mdx#terminology) · [置き換えの適用順](./rule-behavior.md#application)

### `spelling` {#spelling}

プロジェクトで使う技術用語や固有名詞が指摘されたら、`skipPatterns` に書いて除外できます。
次の例は、`spelling` を有効にし、列挙した語を大文字と小文字の区別なく除外します。

```toml
[builtin.spelling]
skipPatterns = [
  '/\b(?:strikethrough|profiler|bicubic|grayscale|keypoints|monospaced|Linux)\b/i',
]
```

- `language` は `"en"` だけを書けます
- `skipPatterns` の既定値は空の配列です。要素は、「[パターン](./configuration.md#patterns)」の書き方で書きます。本文の範囲かaltに当てた一致と重なる語は、端が接するだけでも指摘しません
- `wordDefinitionRegexp` は、`/source/flags` の形の文字列です。既定値は `/\b[\w']+\b/g` です。書いたフラグ(`i`・`m`・`s`)のまま当て、`g` の有無は結果を変えません。空の一致は語にしません
- `suggestCorrections` の既定値は `true` です。`false` にすると、候補を文面に入れません

### `common-misspellings` {#common-misspellings}

`ignore` に書いた語は大文字と小文字を区別せずに対象から外します。既定値は空の配列です。

### `write-good` {#write-good}

`write-good` は、段落の直下にあり引用の中でない本文の範囲に、次の9つの判定を当てます。リスト項目の中の段落も見て、見出し・表のセル・リンクの文字列・強調・太字の中は見ません。`eprime` 以外の8つは、設定に書かなくても当てます。判定の名前のキーを `false` にすると、その判定を止めます。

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

### `prh` {#prh}

#### 辞書ファイルと対象の設定 {#prh-options}

辞書ファイルのパスは `rulePaths`、辞書を直接書く場合は `ruleContents` に指定します。どちらかに辞書を1つ以上指定してください。`prh = true` だけの設定は不正です。

| オプション | 指定する値と動作 |
| --- | --- |
| `rulePaths` | 空でないパス文字列の配列。相対パスは設定ファイルのあるディレクトリを基準にし、`~/` はホームディレクトリに展開します。 |
| `ruleContents` | 辞書を書いた文字列の配列。 |
| `checkLink`、`checkBlockQuote`、`checkEmphasis` | `true` にすると、それぞれリンクの文字列、引用、強調(`*x*`)を対象にします。既定値は3つとも `false` です。 |
| `checkHeader`、`checkParagraph` | `false` にすると、それぞれ見出し、段落を対象から外します。既定値は2つとも `true` です。 |

裸のURLと自動リンクの文字列は対象外です。textlint-rule-prhの `checkCodeComment` と `debug` は指定できません。

```toml
[builtin.prh]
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

### `@textlint-rule/pattern` {#textlint-rule-pattern}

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
[[builtin."@textlint-rule/pattern".patterns]]
message = "日付はYYYY-MM-DDで書く"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
allows = ["/1000/01/01/"]
allowNodeTypes = ["BlockQuote"]

[[builtin."@textlint-rule/pattern".patterns]]
message = "TODOを残さない"
pattern = "/TODO:/i"
```

### 正規表現 {#regex}

正規表現は `/source/flags` の形で書きます。認識するフラグはルールによって異なります。正規表現の書き方は[パターン](./configuration.md#patterns)を参照してください。

| 設定 | 正規表現を見分ける形 | 常に付く | 書いたときに付く | 無視する |
| --- | --- | --- | --- | --- |
| `prh` | `^/(.*)/([gimsuy]*)$` | `g`、`m`、`u` | `i`、`s` | `y` |
| `@textlint-rule/pattern` | `^/(.+)/([guimysd]*)$` | `g`、`u` | `i`、`m`、`s` | `d` |

`@textlint-rule/pattern` に `y` を指定すると、設定が不正になります。

[置き換えの適用順と競合](./rule-behavior.md#application)

## yomiyasu由来のルール {#yomiyasu}

個別のオプションはありません。`[builtin]` にルールIDと `true` または `false` を書いて、有効か無効かを指定します。 [ルール一覧](./rules.md#yomiyasu) · [yomiyasuとの違い](./rule-behavior.md#yomiyasu)
