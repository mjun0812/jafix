# 設定

設定ファイルがなくても、[初期設定の7ルール](#defaults)が有効です。
使うルールやオプションを変えるときは、TOML形式の設定ファイルを作ります。
[設定ファイルを作るページ](./config-builder.mdx)でプリセットやルールを選び、TOMLをコピーまたはダウンロードできます。プリセットを切り替えても、個別の指定やオプションは残ります。

## 設定ファイルの場所 {#files}

| 種類             | パス                          | 使いどころ                         |
| ---------------- | ----------------------------- | ---------------------------------- |
| 共通設定         | `~/.config/jafix/config.toml` | 複数のプロジェクトで設定を共用する |
| プロジェクト設定 | `.jafix.toml`                 | プロジェクト固有のルールを指定する |

環境変数`XDG_CONFIG_HOME`に空でない値を設定している場合は、`$XDG_CONFIG_HOME/jafix/config.toml`を使います。

ファイルを渡した`jafix check`と`jafix fix`、hookは、対象ファイルの実体があるディレクトリから親へたどり、最初に見つかった`.jafix.toml`をプロジェクト設定として読みます。
[標準入力](./diff-and-stdin.md#stdin)を校正するときは、カレントディレクトリから同じように探します。
途中に`.git`があれば、そのディレクトリまで探します。
一度の実行で複数のプロジェクトを扱う場合も、各ファイルに対応する設定を使います。

## 優先順位 {#precedence}

設定は既定値、共通設定、プロジェクト設定の順に適用します。
同じ項目を複数の設定で指定した場合は、あとから適用する値が優先されます。
各ファイルでは`presets`を左から順に適用し、最後に`[rules]`の分野または個別ルールを適用します。プロジェクト設定のプリセットは、共通設定の個別指定も上書きします。

| 項目                          | 上書きの単位                                                 |
| ----------------------------- | ------------------------------------------------------------ |
| `presets` | 指定したプリセットが扱う判定項目ごと |
| `[rules]`と`[filters]`    | ルールまたはfilterごと。指定がなければ前の設定を引き継ぐ     |
| ルールとfilterのオプション    | 表全体。あとから適用する表で省略したオプションは既定値を使う |
| `exclude`と`report-exclude` | 一覧ごと                                                     |

辞書ファイルなどの相対パスは、その指定を書いた設定ファイルのディレクトリを基準に解決します。

`exclude`と`report-exclude`は、プロジェクト設定で指定した項目だけを一覧ごと置き換えます。
共通設定の一覧を空にするには`[]`を指定します。
設定ファイルがどちらも無ければ、ファイルの除外は行わず、2つのfilterも無効です。

この例ではプロジェクト設定で`max`を省略しているため、`sentence.length`の上限は既定値の100です。
`typography.brackets`はプロジェクト設定に指定がないため、共通設定を引き継いで無効になります。

```toml filename="~/.config/jafix/config.toml"
# ~/.config/jafix/config.toml
[rules]
sentence.length = { max = 120 }
typography.brackets = false
```

```toml filename=".jafix.toml"
# .jafix.toml
[rules]
sentence.length = { countBy = "codepoints" }
```

## 既定の7ルール {#defaults}

| ルールID                       | 種類       | 内容                                                             |
| ------------------------------ | ---------- | ---------------------------------------------------------------- |
| `typography.brackets` | 修正と指摘 | 丸括弧を半角に直し、日本語と括弧の間の空白を削除し、閉じ忘れを指摘する |
| `typography.spacing`   | 修正       | 日本語と半角英数字の間の空白を削除する                           |
| `characters.kangxi-radicals`           | 修正       | 康熙部首を対応する漢字にする                                     |
| `characters.normalization`                       | 修正と指摘 | 分離した濁点と半濁点を合成する。合成できない組み合わせは指摘する |
| `characters.invisible` | 修正 | 制御文字とゼロ幅スペースを削除する |
| `sentence.successive-word`        | 指摘       | 同じ語の連続                                                     |
| `markdown.date-weekday-mismatch`        | 指摘       | 日付と曜日の食い違い                                             |

「修正」は`jafix fix`とhookが書き換えるルール、「指摘」は報告だけをするルールです。

## プリセット {#presets}

トップレベルの`presets`に用途別のプリセットを配列で指定します。各プリセットは対象の判定を既定のオプションで有効にします。同じ判定を複数のプリセットで選んでも、実行は1回です。`presets`を省略するか`[]`を指定すると、既定値や共通設定を引き継ぎます。

| プリセット | 用途と判定内容 | 既定を含む有効ルール数 |
| --- | --- | ---: |
| 指定なし | 既定の校正 | 7 |
| `standard` | 一般文向け。文の長さ、文体の混在、読点の数、語句の誤用を確認 | 11 |
| `technical` | 技術文書向け。一般文の判定に加えて数字の表記、句点、助詞の重複、冗長な表現などを確認 | 22 |
| `anti-ai-slop` | [下書きの残り、定型句、AI語、箇条書きの装飾](../rules/index.md#anti-ai-slop)を確認 | 11 |

次の例では技術文書の校正とAI表現のチェックを組み合わせ、文の長さの上限を120文字に変更します。ほかに設定がなければ、26ルールが有効になります。

```toml filename=".jafix.toml"
presets = ["technical", "anti-ai-slop"]

[rules]
sentence.length = { max = 120 }
```

`technical`は19ルールの23項目を有効にします。うち4ルールは既定の7ルールと重なるため、合計は22ルールです。ルール内のどの項目を選ぶかは[判定ごとの設定キー](../rules/options.md#groups)で確認できます。英語のように1分野をまとめて有効にするには`[rules]`に`english = true`と書きます。

## 分野ごと、ルールごとに設定する {#rules}

[ルール一覧](../rules/index.md)、指摘、無効化コメントでは「分野.ルール」の形で同じIDを使います。`[rules]`に`typography.brackets`と書くか、次のように分野を見出しにしてルール名を書きます。複数の判定をまとめたルールに表を指定すると、[表に書いた項目](../rules/options.md#groups)だけが有効になります。

`typography.brackets.prefer`のようにドットで区切って書いても表になります。省いた判定は、既定やプリセットで有効でも無効になります。次の例では括弧の外側の空白と閉じ忘れも調べるために`outer`と`sentence`を指定します。

```toml
[rules.typography]
brackets = { prefer = "全角", outer = true, sentence = true }
spacing = true

[rules.expression]
ai-vocabulary = true
boilerplate = true
```

分野全体を有効にするには`[rules]`に`typography = true`、無効にするには`typography = false`と書きます。同じファイルで1つの分野に真偽値と表を両方指定できません。`custom.prh`と`custom.pattern`を有効にするときは、辞書やパターンを個別に指定します。

| 値              | 意味                           |
| --------------- | ------------------------------ |
| `true`          | 既定のオプションで有効にする   |
| `false`         | 無効にする                     |
| `{ max = 120 }` | オプションを指定して有効にする |

```toml
[rules]
typography.brackets = false # 既定のルールを無効にする
english.spelling.common = true # ルールを追加する
sentence.length = { max = 120 } # オプションを変えて追加する
```

```toml
[rules]
typography.brackets = false
sentence.length = { max = 120, countBy = "codepoints" }
sentence.kanji-run = { allow = ["情報処理推進機構"] }
wording.redundancy = { dictOptions = { dict5 = { disabled = true } } }
```

無効にした修正ルールは、`jafix fix`とhookが適用せず、`jafix check`では出しません。無効にした指摘ルールは、`jafix check`でもhookでも出しません。`typography.spacing.outer`と`typography.brackets.outer`を無効にすると、見出しの中の空白の指摘は出ません。

## 設定が不正なとき {#errors}

jafixは設定に誤りがあると、理由を表示して終了コード2を返します。
未定義のキーや、同じ箇所に空白の追加と削除を求める設定はエラーになります。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

`presets`にはプリセット名の配列を指定します。未知の名前や文字列以外の要素を指定すると、設定ファイルのパスと理由を返します。

次のときは、設定ファイルが不正です。理由を標準エラーに書いて終え、終了コードは`jafix check`・`jafix fix`・`jafix rules`が2、hookが1です。`[rules]`が不正なときは、理由に分野名かルールIDを含め、オプションの誤りでは、オプションの名前も含めます。

- TOMLとして読めないか、`presets`・`exclude`・`report-exclude`・`rules`・`filters`以外のキーがある。利用者のパターンは`[rules]`の`custom.pattern`に書きます
- `exclude`か`report-exclude`の値をglobとして読めない。または共通設定の値が絶対パスにも`~/`・`**/`から始まるパターンにも当たらない
- `[rules]`に未知の分野やルールがある
- `[rules]`のルールのIDの値が、`true`・`false`・表のどれでもない
- `[rules]`のルールの表に、そのルールの持たないオプションがある(オプションを持たないルールでは、どのキーも当たります)。textlintのオプションのうち`exclusionPatterns`・`forceAppendPeriod`・`checkFootnote`・`checkCode`・`checkImage`・`separatorChars`は、jafixが対応しないので、これに当たります
- オプションの値の型か値が誤っている。`sentence.length`と`punctuation.comma-count.japanese`の`max`は0以上の整数、`punctuation.comma-count.ascii`と`sentence.kanji-run`の`max`と`sentence.repetition.particles`の`min_interval`は1以上の整数、`countBy`は`"codeunits"`か`"codepoints"`、`characters.invisible.control`の`allow`の要素は1文字の文字列、パターンは「[パターン](./filters.md#patterns)」のとおりに読めるもの
- 形態素解析を使うルールのオプションの値が誤っている。`punctuation.comma-count.japanese`の`touten`と`kuten`は空でない文字列、`sentence.repetition.particles`の`allow`・`separatorCharacters`・`commaCharacters`の要素は空でない文字列、`sentence.style.consistency`の`prefer`で始まる3つは`""`・`"ですます"`・`"である"`のどれか、`allowNodeTypes`の要素は[ja-no-redundant-expression](../rules/options.md#ja-no-redundant-expression)に挙げた10の型のどれか、`dictOptions`のキーは`dict1`から`dict6`のどれかで、値は`disabled`と`allows`だけを持つ表
- AIらしい書き方を指摘するルールのオプションの値が誤っている。`disable`で始まるオプションと`enableDocumentAnalysis`は真偽値、`allows`はパターンの配列、`expression.ai-vocabulary.words`の`dictionaryPath`は空でない文字列で`dictionaryMode`は`"append"`か`"override"`、`punctuation.short-topic-comma`の`maxLength`は1以上の整数。textlintの`severity`は、jafixが対応しないので、知らないオプションに当たります
- `typography.brackets.adjacent`のオプションの値が誤っている。`allowOutsideHalfParentheses`と`requireOutsideHalfParentheses`は真偽値です。`allowOutsideHalfParentheses = false`と`requireOutsideHalfParentheses = true`の組も不正で、理由に2つのオプションの名前を含めます。前者が削除する半角の丸括弧の外側の空白を、後者が求めるためです。JTFスタイルガイドのほかの36ルールはオプションを持たないので、表にキーがあれば知らないオプションです
- 空白と字種のルールのオプションの値が誤っている。`typography.spacing.boundary`の`space`は`"never"`・`"always"`か、`"alphabets"`・`"numbers"`・`"punctuation"`からなる配列、`lintStyledNode`と`typography.inline-spacing`の4項目の`before`・`after`は真偽値、`allows`はパターンの配列、`typography.alphabet-width.preferWidth`の`prefer`は`"全角"`か`"半角"`。`exceptPunctuation`は、知らないオプションに当たります
- `expression.ai-vocabulary.words`の`dictionaryPath`のファイルが読めないか、JSONとして読めないか、利用者の辞書の形でない。`tokens`の要素に、上に挙げたトークンの項目の名前でも`_`で始まる名前でもないキー(kuromojiの`word_id`・`word_type`・`word_position`を含む)があるときも、これに当たります。理由には`dictionaryPath`とファイルのパスを含めます
- `expression.ai-vocabulary.words`の`dictionaryMode`が`"override"`なのに、`dictionaryPath`が無い
- `characters.hiragana`・`sentence.inflection.sa`・`wording.synonyms`のオプションの値が誤っている。`characters.hiragana.auxiliary`と`characters.hiragana.adverb`の`rulePath`は空でない文字列、`characters.hiragana.noun`の`detection_hou_kata`・`detection_ue`と、`wording.synonyms`の`allowAlphabet`・`allowNumber`・`allowLexeme`は真偽値、`allows`・`preferWords`は文字列の配列です。`characters.hiragana.pronoun`・`sentence.inflection.sa`はオプションを持たないので、表にキーがあれば知らないオプションです
- `characters.hiragana.auxiliary`か`characters.hiragana.adverb`の`rulePath`のファイルが読めないか、YAMLとして読めないか、辞書の形でない。辞書は、空でない文字列の`message`と空でない配列の`dict`を持つ表で、`dict`の各項目は文字列の`expected`と空でない配列の`tokens`を持ちます。`tokens`の要素は`expression.ai-vocabulary.words`の利用者の辞書と同じく読むので、トークンの項目の名前でも`_`で始まる名前でもないキー(`word_id`・`word_type`・`word_position`を含む)があれば、これに当たります。理由には`rulePath`とファイルのパスを含めます
- 言語によらない3ルールのオプションの値が誤っている。`markdown.date-weekday-mismatch`の`lang`は`"ja"`か`"en"`、`useCurrentYearIfMissing`は真偽値、`currentYear`は1以上の整数です。`markdown.links`の`checkRelative`・`ignoreRedirects`・`httpOnly`は真偽値、`baseURI`と`userAgent`は空でない文字列、`ignore`はglobとして読める文字列の配列、`preferGET`はoriginを持つURLの配列です。`retry`・`maxRetryTime`・`maxRetryAfterTime`は0以上の整数、`concurrency`は1以上の整数です。textlintの`dotInIgnore`・`interval`・`intervalCap`・`linkMaxAge`は、jafixが対応しないので、知らないオプションに当たります。`expression.draft-residue.todo`はオプションを持たないので、表にキーがあれば知らないオプションです
- 英語の3ルールのオプションの値が誤っている。`english.terminology`の`defaultTerms`、`english.spelling.dictionary`の`suggestCorrections`、`english.write-good`の9つの判定の名前のキーは真偽値です。`english.terminology`の`exclude`と`english.spelling.common`の`ignore`は文字列の配列、`english.write-good`の`whitelist`は空でない文字列の配列、`english.spelling.dictionary`の`skipPatterns`はパターンの配列です。textlintの`english.write-good`の`checks`は、jafixが対応しないので、知らないオプションに当たります
- `english.terminology`の`terms`が、項目の配列か空でない文字列でない。項目が、空でない文字列か2つの文字列の配列でないか、`i`・`m`・`u`を付けたJavaScriptの正規表現として読めない。理由には`terms`と何番目の要素かを含めます。`skip`の要素が、`custom.pattern`の`allowNodeTypes`と同じ13の型の名前のどれでもないときも不正です
- `english.terminology`の`terms`のファイルが読めないか、JSONかコメント付きのJSONとして読めないか、項目の配列でない。理由には`terms`とファイルのパスを含めます
- `english.spelling.dictionary`の`language`が`"en"`でない。`wordDefinitionRegexp`が`/source/flags`の形でないか、正規表現として読めないか、`y`フラグを持つときも不正です
- `custom.prh`のオプションが誤っている。`rulePaths`と`ruleContents`に辞書が1つも無い(`custom.prh = true`を含む)、`check`で始まるオプションが真偽値でない、`checkCodeComment`・`debug`・知らないオプションがある。理由には`custom.prh`とオプションの名前を含めます
- `custom.prh`の`rulePaths`か`ruleContents`の辞書が誤っている。理由には`custom.prh`、`rulePaths`か`ruleContents`、辞書のファイルのパス(`ruleContents`では何番目の要素か)を含めます。次のどれかに当たります
  - 辞書のファイルが読めないか、YAMLとして読めない。辞書の値の型が誤っている(`expected`が文字列でない、`rules`が配列でないなど)
  - ルールに`expected`が無いか、`pattern`・`patterns`の値か要素が空の文字列
  - `pattern`・`patterns`が正規表現として読めないか、配列の要素の`i`と`s`のフラグが食い違う。`regexpMustEmpty`が`$1`の形でない
  - `specs`の要素の`from`と`to`のどちらかが空、またはルールを`from`に当てた結果が`to`と違う。理由には、そのルールの`expected`、`from`、`to`、当てた結果を含めます
  - `imports`が循環する
- `custom.pattern`のオプションが誤っている。`patterns`が無いか空(`custom.pattern = true`を含む)、要素に`message`か`pattern`が無い、要素の知らないキー(`forceCode`を含む)がある、`allowNodeTypes`の型の名前が上に挙げたもの以外、`pattern`と`allows`が正規表現として読めない、`y`フラグがある。理由にはルールのID、オプションの名前、何番目の要素かを含めます
- 逆の書き方の設定。組み込みの修正ルールが直した書き方を、別のルールが元に戻すよう求める組を、両方とも有効にした場合です。hookが直した箇所への指摘が出続け、修正ルールどうしの組では修正の繰り返しが止まらないためです。理由には、2つのルールのIDと、逆の書き方を求める側の設定を含めます。`typography.inline-spacing`の4項目の`true`の側は、どの修正ルールともnodeとの境目の空白を取り合わないので、組み合わせを問わず読み込めます。組は次のとおりです
  - 空白を求める設定(`space`が`"always"`か、`"alphabets"`か`"numbers"`を含む配列)の`typography.spacing.boundary`と、`typography.spacing.outer`
  - 空白を求める設定の`typography.spacing.boundary`と、`typography.spacing.ascii`
  - `requireOutsideHalfParentheses = true`の`typography.brackets.adjacent`と、`typography.brackets.outer`
  - `prefer = "全角"`の`typography.alphabet-width.preferWidth`と、`typography.alphabet-width.half`。どちらも修正ルールなので、修正を繰り返すたびに英字が全角と半角を行き来します
- 逆の置き換え。利用者の置き換えの固定の部分を、有効な組み込みの修正ルールが直す場合です。理由にはルールのID、その置き換え(`expected`・`replace`・`terms`の項目)、組み込みの修正ルールのIDを含めます。同じ箇所に当たる組み込みの修正ルールが2つ以上あれば、重なりを解く前のものをすべて挙げます
- 辞書の指摘ルールと逆の置き換え。利用者の置き換えの固定の部分を、捕捉参照に接する端を除いて、段落の直下にある本文の範囲1つだけの文書とみなし、辞書で語を別の書き方にするよう求める有効な組み込みの指摘ルールが指摘する場合です。ルールは辞書の4項目(`typography.katakana.spelling`の辞書の部分・`typography.katakana.longVowel`・`characters.hiragana.dictionary`・`characters.number.counter`)、`characters.hiragana`、`wording.misuse`、`preferWords`を書いた`wording.synonyms`、`english.terminology`の組み込みの辞書、`english.spelling.common`です。理由にはルールのIDとその置き換え、指摘ルールのID、無効にする書き方を含めます。`english.terminology`の組み込みの辞書は、`defaultTerms = false`で無効にする書き方を示します。品詞や前後の語で決まる指摘は、固定の部分だけでは出ないことがあり、そのときは不正にしません。ほかの指摘ルール(`4.2.7`などの記号のルール、`english.spelling.dictionary`、`preferWords`を書かない`wording.synonyms`など)は別の書き方で両方を満たせるので、判定に入りません
- `[filters]`のキーが、`comments`・`allowlist`のどちらでもない。値が`true`・`false`・表のどれでもない。`comments`に知らないオプションがあるか、`disablingComment`・`enablingComment`が空でない文字列でない。`allowlist`に知らないオプションがあるか、`allow`の要素が「[パターン](./filters.md#patterns)」のとおりに読めない(空の文字列を含む)。理由には`filters`、filterのID、オプションの名前を含めます
- `allowlistConfigPaths`が、空でない文字列の配列でない。またはそのファイルが、読めない・拡張子が`.json`・`.yml`・`.yaml`のどれでもない・中身が文字列の配列でない・要素がパターンとして読めない(空の文字列を含む)のどれかに当たる。ファイルの誤りでは、理由にファイルのパスを含めます

## 設定例 {#example}

```toml filename=".jafix.toml"
exclude = ["~/.dotfiles/docs/bad-examples.md", "**/drafts/**"]
report-exclude = ["**/notes/**"]

[rules]
typography.brackets = false
sentence.length = { max = 120, countBy = "codepoints" }

[[rules.custom.pattern.patterns]]
message = "AIが多用する語"
pattern = "/照合|正本/"

[[rules.custom.pattern.patterns]]
message = "感嘆符を使わない"
pattern = "/[!！]/"
```

## さらに詳しく {#more}

- [ルールIDと内容を調べる](../rules/index.md)
- [ルールのオプションと既定値を調べる](../rules/options.md)
- [置き換えの適用順と競合を確認する](../rules/behavior.md#application)
