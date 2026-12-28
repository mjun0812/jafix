# ルールのオプション

設定ファイルの`[rules]`に指定できるオプションと既定値を、ルール一覧と同じ分野順で示します。実際に使われる値はプリセットやルールの指定によって変わります。 [設定とプリセット](../guides/configuration.md#rules) · [ルール一覧](../rules/index.md) · [ルールの例](../rules/examples.mdx)

## 目的別の設定項目 {#groups}

ルールに`true`を指定すると全項目が有効になり、`false`で全項目が無効になります。表を指定すると、presetや共通設定で有効だった項目も含めて、書いた項目だけを選び直します。たとえば次の設定では、コードとリンクの前後だけを調べます。

```toml
[rules]
typography.inline-spacing = { code = true, link = true }
```

`jafix rules`は1項目でも有効ならルールを「有効」と表示します。指摘と無効化コメントには、「分野.ルール」の2階層のIDを使います。たとえば`typography.inline-spacing`を無効にするとコードとリンクの両方が対象外になります。

同じ箇所に複数の判定が当たる場合、閉じ忘れは文単位の判定を、ひらがな表記は品詞を示す指摘を優先します。禁止した感嘆符や疑問符には、字幅や直後の空白を指摘しません。

### 丸括弧の字幅とAI語の選び方

`typography.brackets = true`は丸括弧を半角に直し、ほかの括弧の判定も有効にします。和文の半角丸括弧を指摘するには`prefer = "全角"`を選びます。字幅を調べない場合は表から`prefer`を省きます。次の例では和文の丸括弧と括弧の外側の空白、閉じ忘れを調べ、AI語は語彙と言い回しだけを指摘します。

```toml
[rules]
typography.brackets = { prefer = "全角", outer = true, sentence = true }
expression.ai-vocabulary = { words = true, phrases = true }
```

### 判定ごとの設定キー

ドットで区切ったキーも、`[rules.characters.invisible.control]`のような見出しも表を作ります。以下の例で1項目だけを書くと、同じルールのほかの判定は既定やプリセット、共通設定で有効でも無効になります。たとえば`typography.brackets.outer = false`だけを書くと、括弧の判定はすべて止まります。残したい判定も同じ表に書いてください。

各分野の節に、その分野の設定キー一覧とオプション詳細をまとめています。

## 括弧・空白・字幅 {#spacing}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| [`typography.alphabet-width`](#alphabet-width) | アルファベットを設定に従って半角か全角にそろえる | - |
| [`typography.brackets.adjacent`](#3.3) | 括弧の内側と外側の空白を削除する。設定によっては半角丸括弧の外側に空白が必要な箇所も指摘する | - |
| `typography.brackets.angles` | 段落内で対にならない山括弧を指摘する。矢印や `<=` などは対象から外す | - |
| `typography.brackets.asciiQuotes` | 段落内で半角の二重引用符が奇数個なら指摘する | - |
| `typography.brackets.braces` | 段落内で対にならない波括弧を指摘する | - |
| `typography.brackets.doubleQuotes` | 段落内で対にならない二重かぎ括弧を指摘する | - |
| `typography.brackets.outer` | 日本語の文字と括弧の間の空白を削除する | - |
| `typography.brackets.prefer = "全角"` | 和文の半角丸括弧を指摘する | - |
| `typography.brackets.prefer = "半角"` | 全角括弧を半角にする | - |
| `typography.brackets.quotes` | 段落内で対にならないかぎ括弧を指摘する | - |
| `typography.brackets.sentence` | 対になる括弧や引用符の片方が欠けている箇所を指摘する | `technical` |
| `typography.brackets.spacing` | 対象の括弧の内側と外側の空白を削除する | - |
| `typography.brackets.square` | 和文の半角角括弧を指摘する | - |
| [`typography.inline-spacing.code`](#ja-inline-spacing-code) | 日本語の文字とインラインコードの間の空白を、前後それぞれの設定に従って扱う | - |
| [`typography.inline-spacing.emphasis`](#ja-inline-spacing-emphasis) | 日本語の文字と強調の間の空白を、前後それぞれの設定に従って扱う | - |
| [`typography.inline-spacing.link`](#ja-inline-spacing-link) | 日本語の文字とリンクの間の空白を、前後それぞれの設定に従って扱う | - |
| [`typography.inline-spacing.strong`](#ja-inline-spacing-strong) | 日本語の文字と太字の間の空白を、前後それぞれの設定に従って扱う | - |
| `typography.katakana.longVowel` | カタカナ語の末尾の長音表記を辞書に従って指摘する | - |
| `typography.katakana.middleDot` | 半角の中黒を全角にする | - |
| `typography.katakana.spacing` | カタカナ語を全角空白で区切ると指摘する | - |
| `typography.katakana.spelling` | 半角カナを全角にし、辞書にあるカタカナ語の表記を指摘する | - |
| `typography.katakana.width` | 半角カナを全角カナにする | `technical` |
| `typography.spacing.ascii` | 和文の文字と半角英数字の間の半角空白を削除する | - |
| [`typography.spacing.boundary`](#ja-spacing-boundary) | 設定に応じて全角文字と半角英数字の間の空白を削除するか、空白が必要な箇所を指摘する | - |
| `typography.spacing.fullWidth` | 全角文字どうしの間の半角空白を削除する | - |
| `typography.spacing.outer` | 日本語の文字と半角英数字の間の空白を削除する | - |
| `typography.spacing.slash` | スラッシュの前後の空白を削除する | - |

`typography.inline-spacing`の4項目では、前後の空白を削除する側は`false`、空白がなければ指摘する側は`true`を指定します。

### `typography.brackets.adjacent` {#3.3}

`typography.brackets.adjacent`のオプションは`allowOutsideHalfParentheses`(真偽値、既定値`true`)と`requireOutsideHalfParentheses`(真偽値、既定値`false`)です。`allowOutsideHalfParentheses = true`は、半角の`(`の前と`)`の後ろの空白のうち、括弧に接する文字が半角空白のものを削除しません。`日本語 (補足) です`の空白は残り、`日本語　(補足)`の全角空白は削除します。`requireOutsideHalfParentheses = true`は、日本語の文字に接した半角の`(`と`)`を、外側に半角空白を入れるよう指摘します。2つを`allowOutsideHalfParentheses = false`と`requireOutsideHalfParentheses = true`の組で書くと、削除した空白を求め続けるため設定の不正になります。

### `typography.spacing.boundary` {#ja-spacing-boundary}

既定値は`space`が`"never"`、`lintStyledNode`が`false`、`allows`が`[]`です。

`space`は`"never"`、`"always"`または`"alphabets"`・`"numbers"`・`"punctuation"`を選んだ配列です。`"always"`は`["alphabets", "numbers"]`と同じです。`"punctuation"`を含めると、`、`・`。`と半角英数字の間も判定します。

`lintStyledNode`を`true`にすると、見出しや強調などの本文も判定します。`allows`は、判定する並びの先頭が[パターン記法](./config.md#patterns)の一致範囲にあれば、その箇所を外す設定です。

### `typography.inline-spacing.code` {#ja-inline-spacing-code}

インラインコードの手前は`before`、直後は`after`で指定します。既定値はどちらも`false`です。

### `typography.inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

強調の手前は`before`、直後は`after`で指定します。既定値はどちらも`false`です。

### `typography.inline-spacing.link` {#ja-inline-spacing-link}

リンクの手前は`before`、直後は`after`で指定します。既定値はどちらも`false`です。

### `typography.inline-spacing.strong` {#ja-inline-spacing-strong}

太字の手前は`before`、直後は`after`で指定します。既定値はどちらも`false`です。

### `typography.alphabet-width` {#alphabet-width}

`typography.alphabet-width`の`prefer`には全角英字を半角にする`"半角"`か、半角英字を全角にする`"全角"`を指定します。既定値は`"半角"`です。`"全角"`を指定すると、インラインコードとURLを除く本文の英字をすべて全角にします。元のソースの英字を置き換えるので、`&amp;`のような文字参照の英字も全角になり、文字参照として読まれなくなります。

## 文字と数字 {#characters}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| [`characters.invisible.control`](#invisible-characters-control) | 許可されていない制御文字を削除する | `technical` |
| `characters.invisible.zeroWidth` | ゼロ幅スペースを削除する | `technical` |
| `characters.common-kanji` | 常用漢字表にない漢字を指摘する | - |
| [`characters.hiragana.adverb`](#ja-hiragana-adverb) | 「既に」など、ひらがなで書く副詞を漢字で書いた箇所を指摘する | - |
| [`characters.hiragana.auxiliary`](#ja-hiragana-auxiliary) | 「お願い致します」の「致し」など、補助動詞を漢字で書いた箇所を指摘する | - |
| `characters.hiragana.dictionary` | 「予め」など、ひらがなで書く語を漢字で表した箇所を指摘する | - |
| [`characters.hiragana.noun`](#ja-hiragana-noun) | 形式名詞を漢字で書いた箇所を指摘する。「ほう」と「うえ」は設定で対象から外せる | - |
| `characters.hiragana.pronoun` | 「何処」など、ひらがなで書く代名詞を漢字で書いた箇所を指摘する | - |
| [`characters.katakana-lookalikes`](#katakana-lookalikes) | カタカナ語に紛れた字形の似た漢字を指摘する | - |
| `characters.number.counter` | 数字に続く「ヶ月」など、辞書にある助数詞の表記を指摘する | - |
| `characters.number.decimal` | カンマを小数点に使った箇所を指摘する | - |
| `characters.number.notation` | 算用数字と漢数字の使い分けを確認する。`一つ返事で三つ`では例外に当たらない`三つ`だけを指摘する | `technical` |
| `characters.number.range` | 数値の範囲に半角のチルダを使うと指摘する | - |
| [`characters.number-conversion`](#number-conversion) | 併記した割合・大きな数の換算を確かめる | - |
| [`characters.number-range-consistency`](#number-range-consistency) | 成立しない範囲や境界値の注記との食い違いを指摘する | - |
| `characters.number.width` | 全角の算用数字を半角にする | - |
| `characters.normalization` | 分離した濁点や半濁点を前の文字と合成し、合成できない組み合わせを指摘する | `technical` |
| [`characters.unnatural-alphabet`](#ja-unnatural-alphabet) | 日本語の文字に挟まれた1文字のアルファベットを指摘する | `technical` |

### `characters.katakana-lookalikes` {#katakana-lookalikes}

`characters.katakana-lookalikes = true`で有効にします。既定値は`false`です。

カタカナ語の辞書に基づき、漢字の「口・力・工・夕・二・一」に対して「ロ・カ・エ・タ・ニ・ー」を候補に出します。たとえば「ダウン口ード」の「口」や「エラ一処理」の「一」を指摘します。「窓口サービス」の「口」や、「サーバ一台」「サーバ一か所」のように「サーバ」に続く登録済みの数量表現の「一」は対象外です。

### `characters.hiragana.auxiliary` {#ja-hiragana-auxiliary}

`rulePath`にYAMLファイルのパスを書くと、組み込みの辞書を置き換えます。省くと組み込みの辞書を使います。相対パスは設定ファイルのあるディレクトリを基準にし、`~/`はホームディレクトリに展開します。

`rulePath`の辞書はtextlintと同じ形のYAMLです。

```yaml
message: ひらがなで書く補助動詞
dict:
  - expected: いたし
    tokens:
      - surface_form: 致し
        pos: 動詞
        pos_detail_1: 非自立
```

`message`は空でない文字列で、指摘の文面の先頭に使います(`ひらがなで書く補助動詞: 「致し」を「いたし」にする`)。`dict`は空でない配列です。各項目は置き換え後の語の`expected`(文字列)と、期待するトークンの並びの`tokens`(空でない配列)を持ちます。項目のほかのキー(`extensions`など)は読みません。`tokens`の要素は`expression.ai-vocabulary.words`の利用者の辞書と同じく読みます。 [トークンの書き方](#ai-word-dictionary)

### `characters.hiragana.noun` {#ja-hiragana-noun}

`characters.hiragana.noun`の`detection_hou_kata`を`false`にすると`ほう`にする項目を、`detection_ue`を`false`にすると`うえ`にする項目を当てません。どちらも既定値は`true`です。

### `characters.hiragana.adverb` {#ja-hiragana-adverb}

`rulePath`にYAMLファイルのパスを書くと、組み込みの副詞の辞書を置き換えます。省くと組み込みの辞書を使います。 [パスとYAMLの書き方](#ja-hiragana-auxiliary)

### `characters.invisible.control` {#invisible-characters-control}

```toml
[rules.characters.invisible]
zeroWidth = true

[rules.characters.invisible.control]
allow = []
```

`allow` には許可する文字を1文字ずつ書きます。

### `characters.unnatural-alphabet` {#ja-unnatural-alphabet}

```toml
[rules.characters.unnatural-alphabet]
allow = ["a", "i", "u", "e", "o", "n", "/[A-Z]/"]
allowCommonCase = true
```

`allow`には例外にする[パターン記法](./config.md#patterns)を書きます。

### `characters.number-conversion` {#number-conversion}

`[rules]`に`characters.number-conversion = true`と書くと有効になります。`3割(3%)`や`3万人(3,000人)`のように、括弧で併記した換算を比べます。割合は割・分・厘とパーセント、大きな数は万・億・兆を含む表記と算用数字を比べます。パーセントと併記した歩合では、「1分5厘」のように割を省いた表記も扱います。大きな数は「2千500万円」のような算用数字と位の字を組み合わせた表記も読み、単位が一致する場合に比べます。

「約」「ほぼ」などを添えた概数や、「うち学生」のように内訳を示す括弧書きは対象から外します。「約」などを太字にしても概数として扱います。小数点以下12桁までを扱い、換算結果を丸めずに比べます。指摘には換算結果を示し、数値は自動で変更しません。

### `characters.number-range-consistency` {#number-range-consistency}

`[rules]`に`characters.number-range-consistency = true`と書くと有効になります。`10件未満(10件を含む)`のように、括弧の注記と境界値を含むかどうかが食い違う条件を指摘します。`100件以上50件以下`のように、同時に満たせる値がない条件も指摘します。

同じ単位の境界を続けて書くか、「かつ」などでつなぐと、括弧の境界注記を挟んでも最も厳しい上下限を比べます。単位が「件」か「人」のときは、範囲に含まれる整数があるかを確かめます。「または」で結んだ条件、「いずれか」と明示した条件、境界の間に別の対象を示す語がある条件は比べません。

## 句読点と記号 {#punctuation}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| [`punctuation.comma-count.ascii`](#ja-comma-count-ascii) | 1文の中の半角カンマが上限を超えると指摘する | `technical` |
| [`punctuation.comma-count.japanese`](#ja-comma-count-japanese) | 1文の中の読点が上限を超えると指摘する | `standard`, `technical` |
| `punctuation.dash.character` | 和文のダッシュ(U+2012〜U+2015)を指摘する | - |
| `punctuation.dash.decoration` | 補足や余韻のために置いたダッシュ(`——`)を指摘する | - |
| `punctuation.dash.hyphen` | 和文のハイフンを指摘する | - |
| `punctuation.dash.insertion` | 「今日——正確には昨日——」のように、ダッシュで挟んだ挿入句を指摘する | - |
| `punctuation.dash.listEnding` | 「速さ、軽さ、静けさ──。」のように、名詞の並びをダッシュで終える文を指摘する | - |
| `punctuation.period.beforeClosing` | 閉じ括弧の直前の句点を指摘する | - |
| `punctuation.period.heading` | 見出しの末尾の句点を指摘する | - |
| [`punctuation.period.paragraph`](#ja-period-paragraph) | 段落の末尾に必要な句点がない場合などを指摘する | `technical` |
| `punctuation.marks.colon` | 和文の半角コロンを指摘する | - |
| `punctuation.marks.japanese` | 和文で句読点として使った半角のカンマやピリオドを指摘する | - |
| `punctuation.marks.semicolon` | 和文のセミコロンを指摘する | - |
| `punctuation.marks.width` | 全角のカンマやピリオドを指摘する | - |
| `punctuation.sentence-marks.afterExclamation` | 文末の全角感嘆符の後に別の文が続く箇所で、半角空白を指摘する | - |
| `punctuation.sentence-marks.afterQuestion` | 文末の全角疑問符の後に別の文が続く箇所で、半角空白を指摘する | - |
| `punctuation.sentence-marks.exclamation` | 和文の半角感嘆符や、文末の全角感嘆符に続く半角空白を指摘する | - |
| [`punctuation.sentence-marks.prohibit`](#ja-sentence-marks-prohibit) | 感嘆符と疑問符を指摘する | `technical` |
| `punctuation.sentence-marks.question` | 和文の半角疑問符や、文末の全角疑問符に続く半角空白を指摘する | - |

### `punctuation.period.paragraph` {#ja-period-paragraph}

```toml
[rules.punctuation.period.paragraph]
periodMark = "。"
allowPeriodMarks = []
allowEmojiAtEnd = false
```

### `punctuation.comma-count.ascii` {#ja-comma-count-ascii}

```toml
[rules.punctuation.comma-count]
japanese = true

[rules.punctuation.comma-count.ascii]
max = 3
```

### `punctuation.comma-count.japanese` {#ja-comma-count-japanese}

```toml
[rules.punctuation.comma-count]
ascii = true

[rules.punctuation.comma-count.japanese]
max = 3
strict = false
touten = "、"
kuten = "。"
```

`punctuation.comma-count.japanese`の`max`は0以上の整数です。`touten`と`kuten`は空でない文字列で、`kuten`は読点の数を0に戻す記号を決めるだけです。文の区切り方は変えません。

### `punctuation.short-topic-comma` {#no-short-topic-comma}

```toml
[rules.punctuation.short-topic-comma]
maxLength = 5
```

`maxLength`は1以上の整数です。文頭から読点の手前までの文字数がこの値以下なら指摘します。

### `punctuation.sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

```toml
[rules.punctuation.sentence-marks.prohibit]
allow = []
allowHalfWidthExclamation = false
allowFullWidthExclamation = false
allowHalfWidthQuestion = false
allowFullWidthQuestion = false
```

`allow`には例外にする[パターン記法](./config.md#patterns)を書きます。各`allowHalfWidth…`や`allowFullWidth…`の設定を`true`にすると、対応する記号を許可します。

## 文の構造と文体 {#technical-writing}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| `sentence.enumeration.commaNoun` | 「軽い、美しい仕様。」のように、修飾語と短い名詞の間に読点を打って名詞で終える文を指摘する | - |
| `sentence.enumeration.fragments` | 「速い。軽い。安い。」のように、短い文を3つ以上続ける書き方を指摘する | - |
| `sentence.enumeration.nouns` | 「〜のは、」の後に名詞を並べ、述語を書かずに終える文を指摘する | - |
| `sentence.enumeration.verbs` | 「書く、試す、直す。」のように、主語も目的語もない動詞を読点で並べる文を指摘する | - |
| [`sentence.inflection.i`](#inflection-i) | 「処理してます」などのい抜き言葉を指摘する | - |
| `sentence.inflection.ra` | `見れる` などのら抜き言葉を指摘する | `technical` |
| `sentence.inflection.sa` | `辛さそう` のようなさ入れと、`良そう` のようなさ抜きを指摘する | - |
| `sentence.repetition.conjunctions` | 同じ段落で、接続詞を含む文の最初の接続詞が繰り返されると指摘する | `technical` |
| `sentence.repetition.endings` | 同じ段落で同じ文末(「です」「ます」「だ」など)が3文以上続くと指摘する | - |
| `sentence.repetition.ga` | 1文の中で逆接の接続助詞「が」が2回以上現れると指摘する | `technical` |
| [`sentence.repetition.particles`](#ja-repetition-particles) | 1文の中で近接して繰り返す助詞を指摘する | `technical` |
| `sentence.style.caption` | 画像の代替テキストで敬体と常体の混在を指摘する | - |
| [`sentence.style.consistency`](#ja-style-consistency) | 見出し、本文、箇条書きのそれぞれで敬体と常体の混在を指摘する | `standard`, `technical` |
| `sentence.style.list` | リスト項目間で、末尾の句点の有無や文体がそろっていない箇所を指摘する | - |
| [`sentence.length`](#sentence-length) | 上限より長い文を指摘する | `standard`, `technical` |
| [`sentence.kanji-run`](#max-kanji-continuous-len) | 上限を超えて連続する漢字を指摘する | `technical` |
| [`sentence.successive-word`](#ja-no-successive-word) | 同じ語や、括弧など一部の記号の繰り返しを指摘する | `technical` |
| `sentence.double-negative` | `ないこともない` などの二重否定を指摘する | `technical` |
| [`sentence.particles.sequence`](#particles) | 「をに」のように、異なる格助詞が直に続く箇所を指摘する | - |
| [`sentence.particles.case`](#particles) | 「依存する」の直前の「を」に「に」を候補として出す | - |
| [`sentence.negative-agreement`](#negative-agreement) | 「しか」「決して」「めったに」に呼応する否定が抜けた箇所を指摘する | - |
| [`sentence.parallelism.forms`](#parallelism) | 「取得と保存すること」のような名詞と動詞の並列を指摘する | - |
| [`sentence.parallelism.tari`](#parallelism) | 「開いたり、編集します」のように、後半で「たり」が抜けた箇所を指摘する | - |
| [`sentence.subject-predicate`](#subject-predicate) | 「目的は」と文末の述語のつながりが崩れた箇所を指摘する | - |

### `sentence.particles` {#particles}

`sequence` は「をに」「にを」のように、異なる格助詞「が」「を」「に」「へ」「で」が直に続く箇所を指摘します。「には」「からの」「としては」はそのまま使えます。

`case` は「この機能を依存しています」のように、「依存する」のすぐ前に格助詞「を」がある箇所で「に」を候補に出します。読点を挟む形も調べます。「依存させる」のような使役形や、後ろの名詞を修飾する形は判定の対象外です。

### `sentence.negative-agreement` {#negative-agreement}

「しか」「決して」「めったに」に続く節で、否定の抜けを調べます。「管理者しか実行できます」には「管理者しか実行できません」か「管理者だけが実行できます」の形を候補に出します。「管理者しか、この画面では削除できません」や「めったに発生しない問題を調べます」のように、述語より前の読点をまたぐ呼応や文の途中で成立する呼応も見ます。否定を補うかどうかは、文の意味に合わせて判断してください。

否定された説明に含まれる理由や条件にも、否定が及ぶとみなします。「決して安いから選んだわけではありません」や「決して安ければよいというわけではありません」のように、「から」「ので」や仮定形に続く「ば」と、「わけではない」「のではない」などの間に節の区切りがない場合です。

### `sentence.parallelism` {#parallelism}

`forms` は「データの取得と保存すること」のように、「の」に続く動作の名詞と、名詞を「する」で動詞にした形が並ぶ箇所を調べます。対象は、後半が「保存」「編集」などの操作を表す語に限ります。「取得と保存をする」のように形をそろえる候補を出します。

並列の後半から「たり」や「だり」が抜けると、`tari`が指摘します。対象は「ファイルを開いたり、編集します」や「ファイルを開いたり、内容を確認します」のように、後半が述語だけで終わる文や「を」を伴う名詞句を含む文です。文全体をかぎ括弧で囲んだ場合も調べます。「確認したりします」のように後半の形をそろえる候補を出します。「間違えたりしない」のように、例を1つ挙げる文にも「たり」を使えます。

### `sentence.subject-predicate` {#subject-predicate}

「目的は」に続き、「処理時間を短縮します」のように目的語と一部の動作を表す述語で文が終わる場合に、主題と述語のつながりを確認するよう促します。「短縮しました」のように丁寧体の過去形で終わる文や、文全体をかぎ括弧で囲んだ文も調べます。形態素の並びから判定するため、「目的は後ほど説明します」のような述語や、独立した節を含む文は判定の対象外です。指摘には「目的は」「短縮します」の両方を示し、「目的は〜することです」のような書き換えを提案します。

### `sentence.inflection.i` {#inflection-i}

`[rules]`に`sentence.inflection.i = true`と書くと、動詞の後の接続助詞「て」「で」に「ます」「ました」が直接続く箇所を指摘します。「処理してます」には「処理しています」、「読んでました」には「読んでいました」を候補に出します。

語句の一部を太字や強調にした場合も指摘します。たとえば、`読んで**ます**`には「読んでいます」を候補に出します。

Markdownの引用ブロックは対象から外れます。かぎ括弧で囲んだ会話文は本文として調べるため、口語を残す箇所には[`comments` filter](../guides/filters.md#filters)を使えます。

### `sentence.length` {#sentence-length}

```toml
[rules.sentence.length]
max = 100
skipPatterns = []
skipUrlStringLink = true
countBy = "codeunits"
checkRhythm = false
```

`countBy`に`"codepoints"`を指定すると、UTF-16のコードユニットの代わりに文字数で数えます。`skipPatterns`は数えたくない文字列の[パターン記法](./config.md#patterns)です。`checkRhythm`を`true`にすると、本文の段落に10文以上あり、文長のばらつきが極端に小さい文書を指摘します。 [設定例](../guides/configuration.md#rules)

### `sentence.kanji-run` {#max-kanji-continuous-len}

```toml
[rules.sentence.kanji-run]
max = 6
allow = []
```

`allow`には漢字の連続全体と一致する文字列を書きます。 [設定例](../guides/configuration.md#rules)

### `sentence.style.consistency` {#ja-style-consistency}

```toml
[rules.sentence.style.consistency]
preferInHeader = ""
preferInBody = "ですます"
preferInList = "である"
strict = false
```

`sentence.style.consistency`の`preferInHeader`・`preferInBody`・`preferInList`は、`""`(多いほうに合わせる)・`"ですます"`・`"である"`のどれかです。

### `sentence.repetition.particles` {#ja-repetition-particles}

```toml
[rules.sentence.repetition.particles]
min_interval = 1
strict = false
allow = []
separatorCharacters = [".", "．", "。", "?", "!", "？", "！"]
commaCharacters = ["、", "，"]
# maxNoChain = 3
```

`sentence.repetition.particles`の`min_interval`は1以上の整数です。`allow`の要素は指摘しない助詞の文字列です。`separatorCharacters`は数えるトークンを選ぶときだけ使い、文の区切り方は変えません。`maxNoChain`に2以上の整数を指定すると、連体化の助詞「の」がその回数以上連続する箇所を指摘します。`sentence.genitive-chain`の指摘が連鎖全体を含み、出力に残る場合は、`maxNoChain`の指摘を省きます。

### `sentence.successive-word` {#ja-no-successive-word}

```toml
[rules.sentence.successive-word]
allowOnomatopee = true
allow = []
```

`sentence.successive-word`の`allow`の要素は[パターン記法](./config.md#patterns)の書き方で書き、2つ目の語に当たれば指摘しません。

## 語句と表現 {#japanese-wording}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| `wording.hedging.ending` | 文末の「と言えるでしょう」を指摘する | - |
| `wording.hedging.weak` | `かも` や `思う` など、言い切りを弱める表現を指摘する | `technical` |
| [`wording.synonyms`](#ja-synonyms) | 「サーバ」と「サーバー」のような同義語の表記が文書内で混在すると指摘する | - |
| `wording.verbal-noun` | 「結果の確かめ」のように、動詞の連用形を名詞にした語を「の」で受ける形を指摘する | - |
| [`wording.technical-style`](#technical-style) | 冗長な表現、受け身、具体性を欠く語、表記の揺れなどを指摘する | - |
| [`wording.misuse`](#wording-misuse) | 辞書に登録した誤用や同音語の変換ミスを指摘する | `standard`, `technical` |
| [`wording.double-honorific`](#double-honorific) | 「ご覧になられる」などの二重敬語を指摘する | - |
| [`wording.okurigana`](#okurigana) | 登録した用例で送り仮名の重複や脱落を指摘する | - |
| [`wording.redundancy`](#ja-no-redundant-expression) | 「することができる」などの冗長な表現を指摘する | `technical` |

### `wording.misuse` {#wording-misuse}

前後の語から、同じ読みの語を取り違えた箇所を指摘します。「接続を確率する」では「確立」、「障害の発生確立」では「確率」を候補に出します。

慣用句の表記も調べます。「歯に絹を着せず」では「歯に衣を着せず」を候補に出します。

### `wording.double-honorific` {#double-honorific}

`[rules]`に`wording.double-honorific = true`と書いて有効にします。「ご覧になる」と「お読みになる」に尊敬の「れる」を重ねた形を指摘し、「ご覧になられました」には「ご覧になりました」のように時制と丁寧さを保った候補を出します。

語句の一部を太字や強調にした場合も指摘します。たとえば、`ご覧に**なられました**`には「ご覧になりました」を候補に出します。

対象の語尾は「られる」「られた」「られます」「られました」です。「お読みになっていらっしゃる」のような敬語連結や、「お召し上がりになる」のように定着した形は指摘しません。

### `wording.okurigana` {#okurigana}

`wording.okurigana = true`で有効にします。既定値は`false`です。

「行ななう」のように仮名を重ねた形と、「受け取た」のように動詞の活用に必要な「っ」が抜けた形を指摘します。「受け取たいずれか」でも「受け取った」を候補に出します。「受け取たかった」のように活用の異なる形は「っ」の脱落の対象外です。「行う」と「行なう」はどちらも使えます。

### `wording.redundancy` {#ja-no-redundant-expression}

```toml
[rules.wording.redundancy]
allowNodeTypes = ["BlockQuote", "Link", "ReferenceDef", "Code"]
dictOptions = {}
```

`wording.redundancy`の`allowNodeTypes`の要素は`BlockQuote`・`ListItem`・`Link`・`LinkReference`・`Image`・`Emphasis`・`Strong`・`Delete`・`Code`・`ReferenceDef`のどれかです。`BlockQuote`と`ListItem`は引用とリスト項目の中の段落を対象から外します。`Link`から`Delete`までは一致の先頭がその要素の中にあれば指摘しません。`Code`と`ReferenceDef`は書けますが何も変えません。

`wording.redundancy`の`dictOptions`は`dict1`から`dict7`をキーにする表です。各キーの値は`disabled`(真偽値)と`allows`(パターンの配列)を指定できる表です。`allows`を指定した項目では既定の`allows`を上書きします。 [設定例](../guides/configuration.md#rules)

`dict7`は「あらかじめ事前に」や「予め事前に」を指摘し、どちらか一方を省くよう提案します。

### `wording.synonyms` {#ja-synonyms}

同義語辞書には、SudachiDictから選んだ普通名詞と動詞の表記も含みます。たとえば、同じ文書に「見積り」と「見積もり」があると両方を指摘します。「時計を見る」と「映画を観る」のように、動詞の漢字が違う組は追加していません。

`allows`と`preferWords`は辞書の見出しと比べる文字列の配列です。既定値はどちらも空です。

- `allows`に書いた表記は指摘から外します。その表記を含む集まりには`preferWords`の指定も適用しません。
- `preferWords`に書いた表記と同じ集まりでは、ほかの表記を指摘します。同じ集まりに複数書いた場合は、配列で先にある表記を優先します。
- `allowAlphabet`と`allowNumber`は、`true`なら英字の表記と数字を含む表記や漢数字1字の表記をそれぞれ対象から外します。
- `allowLexeme`は、`true`なら同義語を語彙番号ごとの集まりに分けます。

3つの`allow…`の既定値はすべて`true`です。

```toml
[rules]
wording.synonyms = { preferWords = ["サーバー"] }
```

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

## 読みやすさ {#readability}

`presets = ["readability"]`は次の7ルールを既定の基準で有効にします。個別に使う場合は`[rules]`でルールIDに`true`か設定の表を指定します。プリセットで有効にしたルールは、個別の設定で基準を変えたり、`false`で無効にしたりできます。この7ルールは指摘だけを出します。

```toml
presets = ["readability"]

[rules]
sentence.relative-clause = { max = 35 }
characters.script-ratio = false
```

各オプションは1以上の整数です。`max`と同じ値は指摘せず、上限を超えると指摘します。文と段落は本文の区切りを使い、引用ブロック、見出し、表のセルは対象外です。画像のaltは数え、インラインコードの中身は数えません。連体修飾節と主語・述語間の長さは、空白を除いたUnicodeコードポイントの数です。

| ルールID | オプションと既定値 | 判定単位と基準 |
| --- | --- | --- |
| `sentence.genitive-chain` | `max = 2` | 1文の中で、名詞をつなぐ連体化の「の」の連鎖ごとに回数を数えます。「私の本の表紙」では2回です。途中に空白やソフト改行があっても数えます。`sentence.repetition.particles`を厳格に設定した場合は、連鎖の指摘を出力するときだけ、連鎖内の助詞の重複を省きます。 |
| `sentence.relative-clause` | `max = 30` | 動詞、形容詞、助動詞の連体修飾に使える形が名詞の直前にあるとき、その節の長さを測ります。直前の記号、係助詞の「は」、接続助詞、または文頭から、名詞の手前までを数えます。補助動詞につながる「て」「で」は、直後に空白やソフト改行があっても節に含めます。修飾先がインラインコードの場合は指摘しません。 |
| `sentence.subject-distance` | `max = 40` | 名詞句と格助詞「が」で始まり、文末の述語を1つに絞れる文で、「が」の直後から述語の直前までを数えます。「確認する」などのサ変動詞は名詞から始まる述語として扱い、「昨日」など名詞述語の前にある副詞的な語は距離に含めます。途中に別の「が」「は」や接続助詞がある文、主語を省いた文、係助詞「は」だけで主題を示した文は対象外です。 |
| `sentence.predicate-count` | `max = 3` | 1文中の自立動詞と述語として使う自立形容詞、名詞に付く「だ」「です」の活用形を数えます。名詞や動詞を修飾するだけの形容詞は数えません。「読んでいます」は補助動詞や助動詞を含めて1つとします。 |
| `characters.script-ratio` | `minCharacters = 30` | 段落内で漢字・ひらがな・カタカナを数え、その合計が設定値以上なら3種類の比率を表示します。分母は3種類の合計です。半角カナと長音記号「ー」「ｰ」はカタカナに含めます。比率は小数第1位まで表示し、良し悪しは判定しません。 |
| `wording.demonstratives` | `max = 2` | 段落内の「これ」「それ」「あれ」「ここ」「そこ」「あそこ」「こちら」「そちら」「あちら」「この」「その」「あの」「当該」を合計し、上限を超えたら最後の指示語を示します。「そこで」など、接続詞として解析した語は数えません。 |
| `paragraph.repeated-opening` | `prefixLength = 8` | 文書の直下で連続する2段落を比べます。段落の先頭から指定文字数分を取り、その中に読点やカンマがあればその手前までを使います。先頭の空白を除き、途中の空白は文字数と比較に含めます。書き出しが一致した後ろの段落を指摘します。 |

修飾節、主語、述語、指示語には形態素解析を使います。修飾節と主語の範囲は、品詞と語の並びから判断できる範囲に限ります。文字種の比率と書き出しの比較は、文字参照を解決した本文と画像のaltを使います。書き出しの比較範囲には日本語の文字が必要です。範囲内に文末記号、本文中の改行、`<br>`、インラインコードがある場合は比べません。リンクの宛先やタイトルに含まれる改行は比較に影響しません。指定文字数より短い段落では、読点かカンマがあるときだけ比べます。見出しやリストなどが間にあると、段落の連続は途切れます。

## AI語・定型句・下書き {#ai-writing}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| `expression.ai-vocabulary.attribution` | 「専門家は〜と指摘しています」「調査によると」など、出典をぼかした権威付けを指摘する。同じ段落で、その文か前後1文にリンクや脚注への参照があれば指摘しない | - |
| `expression.ai-vocabulary.calques` | 「ローカルの枝」「背景実行」など、英語の直訳表現を指摘する | - |
| `expression.ai-vocabulary.contrast` | 「AではなくB」「AでもBでもない。Cだ。」のような否定対比構文を指摘する | - |
| `expression.ai-vocabulary.evaluation` | 「座り心地が快適です」「操作性が高い」のような中身の薄い評価文を指摘する | - |
| [`expression.ai-vocabulary.hype`](#ai-vocabulary-hype) | `革命的な` など、一覧にある誇張表現を指摘する | `anti-ai-slop` |
| `expression.ai-vocabulary.loanwords` | 「シナジー」「ロードマップ」など、意味の薄くなりやすいカタカナ語を指摘する | - |
| `expression.ai-vocabulary.metaphorLabels` | 本文に出ない短い見出しや冒頭の比喩ラベルを指摘する | - |
| `expression.ai-vocabulary.metaphorVerbs` | `静かに壊れる`・`時間を溶かす`・`地味に効く`などの比喩動詞を指摘する | - |
| `expression.ai-vocabulary.metaphors` | 「解像度」「手触り」「羅針盤」など、AIが多用する比喩的な語を指摘する | `anti-ai-slop` |
| `expression.ai-vocabulary.phrases` | 「多岐にわたる」「が求められている」など、AIの文章によく出る言い回しを指摘する | `anti-ai-slop` |
| `expression.ai-vocabulary.translations` | 「この版」「版を上げる」「回帰が発生」など、英語の直訳語を指摘する | - |
| [`expression.ai-vocabulary.words`](#ai-vocabulary-words) | AIが多用する語を、品詞と原形に基づいて指摘する | - |
| `expression.draft-residue.chat` | 「ご質問ありがとうございます」など、本文に残ったチャット応答の定型句を指摘する | `anti-ai-slop` |
| `expression.draft-residue.instruction` | 本文に残った執筆時の指示や、参照先のない範囲の除外を指摘する | `anti-ai-slop` |
| `expression.draft-residue.placeholder` | `〇〇`・`XXX`・`[ここに〜]`・`【要確認】`や`[cite: 12]`・`【1†source】`など、本文に残った仮置きや引用マーカーの残骸を指摘する | `anti-ai-slop` |
| `expression.draft-residue.todo` | `TODO:` や未完了のタスク項目を指摘する | - |
| `expression.draft-residue.wrapped` | 文書全体が` ```markdown `などのコードフェンスで包まれている状態を指摘する。YAML(`---`)とTOML(`+++`)のfront matterは判定から外す | - |
| `expression.boilerplate.count` | 「ポイントは3つです」のような数の宣言を指摘する | `anti-ai-slop` |
| `expression.boilerplate.filler` | 「重要なのは」「いかがでしたでしょうか」など、本文に残った定型の前置きと結びを指摘する | `anti-ai-slop` |
| `expression.boilerplate.intro` | 「本記事では」で始まる予告を指摘する | - |
| `expression.boilerplate.ofCourse` | 文頭の「もちろん、」の後に数語だけが続く短い文を指摘する | - |
| `expression.boilerplate.summary` | 文頭の「まとめると、」「総じて、」による言い直しを指摘する | `anti-ai-slop` |

`allows`の[パターン記法](./config.md#patterns)がルールの判定単位に当たると、その単位の指摘を外します。`disable…`を`true`にすると、対応する型の指摘を止めます。

### `expression.ai-vocabulary.hype` {#ai-vocabulary-hype}

```toml
[rules.expression.ai-vocabulary.hype]
allows = []
disableAbsolutenessPatterns = false
disableAbstractPatterns = false
disabledPredictivePatterns = false
```

`allows`は本文の範囲ごとに適用します。`disabledPredictivePatterns`は元のtextlintルールと同じオプション名です。

### `expression.ai-vocabulary.words` {#ai-vocabulary-words}

```toml
[rules.expression.ai-vocabulary.words]
allows = []
dictionaryMode = "append"
```

`allows`は辞書に一致した箇所を除外する[パターン記法](./config.md#patterns)です。`dictionaryPath`にはJSONファイルのパスを書きます。相対パスは設定ファイルのあるディレクトリを基準にし、`~/`はホームディレクトリに展開します。`dictionaryMode`は組み込みの辞書に足す`"append"`か、利用者の辞書だけを使う`"override"`です。

#### 辞書の書き方 {#ai-word-dictionary}

利用者の辞書はtextlintの`textlint-rule-preset-ai-words-ja`と同じ形のJSONです。

```json
{
  "entries": [
    { "message": "「再考」は言い換える", "tokens": [{ "pos": "名詞", "basic_form": "再考" }] }
  ]
}
```

`entries`の各項目は指摘の文面の`message`(空でない文字列)と、期待するトークンの並びの`tokens`(空でない配列)を持ちます。項目のほかのキーは読みません。

`tokens`の要素はトークンの項目の名前をキーにした表で、値は文字列か文字列の配列(どれかに一致)です。キーには`surface_form`・`pos`・`pos_detail_1`・`pos_detail_2`・`pos_detail_3`・`conjugated_type`・`conjugated_form`・`basic_form`・`reading`・`pronunciation`を書けます。`_`で始まるキーは一致を調べるときに使わず、`_skippable`(真偽値)が`true`のトークンは一致しなければ飛ばして次のトークンを当てます。

## Markdown・日付・リンク {#general}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| [`markdown.colon`](#markdown-colon) | 述語とコロンで終わる段落に、コードブロックやリストなどを続ける書き方を指摘する | - |
| [`markdown.date-consistency`](#date-consistency) | 存在しない日付と和暦・西暦の食い違いを指摘する | - |
| [`markdown.list-count-mismatch`](#list-count-mismatch) | 予告した数と直後のリストの件数を比べる | - |
| `markdown.emphasis.bold` | 太字にならず、本文に表示される `**` の組を直し、直せない組を指摘する | - |
| `markdown.emphasis.emoji` | 本文の絵文字を指摘する | - |
| [`markdown.emphasis.emphasis`](#markdown-emphasis-emphasis) | 絵文字と太字の組み合わせや、見出し内の太字などを指摘する | - |
| [`markdown.emphasis.list`](#markdown-emphasis-list) | リスト項目の先頭にある太字とコロンなどの組み合わせや、項目内の絵文字を指摘する | `anti-ai-slop` |

### `markdown.emphasis.list` {#markdown-emphasis-list}

```toml
[rules.markdown.emphasis.list]
allows = []
disableBoldListItems = false
disableEmojiListItems = false
```

`allows`はリスト項目ごとに適用します。

### `markdown.emphasis.emphasis` {#markdown-emphasis-emphasis}

```toml
[rules.markdown.emphasis.emphasis]
allows = []
disableEmojiEmphasisPatterns = false
disableInfoPatterns = false
disableHeadingEmphasisPatterns = false
```

`allows`は段落、見出し、または段落を含む最も内側のリスト項目ごとに適用します。

### `markdown.colon` {#markdown-colon}

```toml
[rules.markdown.colon]
allows = []
disableCodeBlock = false
disableList = false
disableQuote = false
disableTable = false
```

`allows`は段落ごとに適用します。

### `markdown.date-weekday-mismatch` {#date-weekday-mismatch}

- `lang` は `"ja"` か `"en"` で、書くとその言語の曜日だけを確かめます。書かなければ両方を確かめます
- `useCurrentYearIfMissing` を `true` にすると、年の無い日付(`4月23日`・`4/23`・`April 23`)を `currentYear` の年として確かめます。既定値は `false` です
- `currentYear`は1以上の整数で、`今年`・`本年`の日付と年を補う日付に使う年です。書かなければ実行した時点のシステムの年(UTC)です

### `markdown.date-consistency` {#date-consistency}

`[rules]`に`markdown.date-consistency = true`と書くと有効になります。`2026年2月29日`や`2026-02-29`のように存在しない日付と、`2026年(令和7年)`のように括弧で併記した和暦と西暦の食い違いを指摘します。ISO形式の西暦も和暦と併記できます。同じ本文の範囲では、年・月・日の間にソフト改行があっても日付として読みます。年が分からない`2月29日`は成立しうるので指摘しません。

和暦は昭和・平成・令和を確認します。改元年の表記に月日がなければ、その年に使われた元号を認めます。月日があれば改元日で区別します。日付が成立しないときは、その理由を示します。日付の指摘が対象行に出る場合は、その日付に対する`markdown.date-weekday-mismatch`の指摘を省きます。

### `markdown.list-count-mismatch` {#list-count-mismatch}

`[rules]`に`markdown.list-count-mismatch = true`と書くと有効になります。文書直下の段落末で「次の3つです」「以下の二点を確認します」のように予告した数と、直後のMarkdownリストの項目数を比べます。段落に複数の予告候補があれば、段落末に最も近い候補を使います。件数や述語に太字や強調を使った予告も読みます。番号付きリストと箇条書きのどちらも、同じ階層の項目を数えます。

見出しや別のブロックを挟んだリストは対象から外します。通常は予告の数を指摘します。差分でリスト項目の先頭だけが対象行にあるときは、対象行にあり、filterで除かれない最初のリスト記号を指摘します。

### `markdown.links` {#no-dead-link}

外部URLへの接続は `jafix check` で行います。`jafix fix` とhookではローカルのファイルだけを確認します。

- `checkRelative`の既定値は`true`です。`false`にすると相対のリンクを確かめません。`/`で始まる絶対パスは確かめます
- `baseURI`は相対のリンクを解決する基準で、空でない文字列です。`http://`・`https://`・`file://`で始まればURL、それ以外はパスです。パスは設定ファイルのあるディレクトリから解決し、`~/`で始まればホームディレクトリに展開します。末尾の`/`の有無によらずディレクトリとして扱います
- `ignore`は確かめない宛先のglobの配列です。既定値は空の配列です。解決する前の宛先の文字列に当てます。`exclude`と同じく`*`と`?`は`/`をまたがず、`**`はまたぎます
- `ignoreRedirects`を`true`にするとリダイレクトする宛先を指摘しません
- `preferGET`は最初から`GET`で要求するoriginのURLの配列です(`["https://example.com"]`)。既定値は空の配列です
- `retry` は再試行の上限(0以上の整数、既定値は3)です。`concurrency` は同時に確かめる数(1以上の整数、既定値は8)です
- `userAgent` は要求の `User-Agent` で、空でない文字列です。書かなければ `jafix-no-dead-link/<jafixのversion>` です
- `maxRetryTime`と`maxRetryAfterTime`は再試行の前に待つ時間の上限です。秒数を0以上の整数で指定します。既定値はどちらも10秒です。応答に`Retry-After`があればその秒数を`maxRetryAfterTime`まで待ちます。無ければ`回数 ** 2 * 100`ミリ秒を`maxRetryTime`まで待ちます。上限を超えれば待たずに再試行します
- `httpOnly`を`true`にするとすべての宛先を`baseURI`を基準にURLとして解決します。`baseURI`が無ければ相対のリンクと`/`で始まる絶対パスを確かめません

## 英語の綴りと表現 {#english}

| 設定キー | 判定内容 | 有効にするpreset |
| --- | --- | --- |
| [`english.spelling.common`](#spelling-common) | 一覧にある誤綴りと正しい表記を示す | - |
| [`english.spelling.dictionary`](#spelling) | 米国英語のHunspell辞書にない語を指摘する。設定に従って修正候補を出す | - |

### `english.terminology` {#terminology}

`terms` に英語の用語と置き換え先を指定すると、`jafix fix` とhookで該当箇所を直せます。組み込みの辞書に当たった箇所は指摘になります。

- `terms`は項目の配列か、項目の配列を書いたファイルのパスです。既定値は空の配列です。ファイルはJSONか、`//`と`/* */`のコメントを持つJSONで、末尾のカンマは書けません。相対パスは設定ファイルのあるディレクトリから解決し、`~/`で始まればホームディレクトリに展開します。項目の正規表現は`i`・`m`・`u`を付けたJavaScriptの正規表現として読みます
- `skip`は対象から外す型の名前の配列です。型の名前は`custom.pattern`の`allowNodeTypes`と同じで、書くと既定の`["BlockQuote"]`を置き換えます
- `defaultTerms`の既定値は`true`です。`false`にすると組み込みの辞書を使いません
- `exclude`は使わない項目を書いた文字列の配列です。既定値は空の配列です。文字列の項目は項目の全体と、配列の項目は1つ目の要素と比べます

`terms`のファイルは次のように書きます。

```json
[
  // 文字列の項目は、正しい表記を書く
  "jafix",
  // 配列の項目は、正規表現と置き換え後の文字列を書く
  ["front[- ]end(\\w*)", "frontend$1"]
]
```

[設定例](../rules/examples.mdx#english.terminology) · [置き換えの適用順](../concepts/behavior.md#application)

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
- `skipPatterns`の既定値は空の配列です。要素は[パターン記法](./config.md#patterns)の書き方で書きます。本文の範囲かaltに当てた一致と重なる語は、端が接するだけでも指摘しません
- `wordDefinitionRegexp`は`/source/flags`の形の文字列です。既定値は`/\b[\w']+\b/g`です。書いたフラグ(`i`・`m`・`s`)のまま当て、`g`の有無は結果を変えません。空の一致は語にしません
- `suggestCorrections`の既定値は`true`です。`false`にすると候補を文面に入れません

### `english.spelling.common` {#spelling-common}

`ignore` に書いた語は大文字と小文字を区別せずに対象から外します。既定値は空の配列です。

### `english.write-good` {#write-good}

`english.write-good`は段落の直下にあり引用の中でない本文の範囲に、次の9つの判定を当てます。リスト項目の中の段落も見て、見出し・表のセル・リンクの文字列・強調・太字の中は見ません。`eprime`以外の8つは設定に書かなくても当てます。判定の名前のキーを`false`にするとその判定を止めます。

- `weasel`: 曖昧な語(`very`・`clearly` など)
- `illusion`: 直前の語の繰り返し(`the the`)
- `so`: 文頭の `so`
- `thereIs`: 文頭の `there is`・`there are`
- `passive`: 受動態の形の句(`was done`)
- `adverb`: 意味を弱める語(`really`・`just` など)
- `tooWordy`: 冗長か不要な句
- `cliches`: 決まり文句
- `eprime`: be動詞の形

`whitelist`は指摘から外す文字列の配列です。出現と重なる指摘を除き、大文字と小文字は区別します。既定値は空の配列です。

## 辞書とパターン {#custom-rules}

`custom.prh`と`custom.pattern`のオプションと辞書の書き方は[独自ルールを作る](../guides/custom-rules.md)を参照してください。正規表現フラグの仕様は[設定仕様とエラー条件](./config.md#regex)にあります。
