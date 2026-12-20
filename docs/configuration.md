# 設定

設定ファイルがなくても、[初期設定の10ルール](#defaults)が有効です。
使うルールやオプションを変えるときは、TOML形式の設定ファイルを作ります。
[設定ファイルを作るページ](./config-builder.md)で校正のレベル、AI slop対策、個別のルールを選び、TOMLをコピーまたはダウンロードできます。
「ルールの表示」で、既定値、校正のレベル、preset、個別指定を適用した後の有効・無効で絞り込めます。
初期表示では校正のレベルとAI slop対策は指定されていません。
レベルを切り替えたり「指定しない」に戻したりしても、個別指定とオプションは残ります。

## 設定ファイルの場所 {#files}

| 種類             | パス                          | 使いどころ                         |
| ---------------- | ----------------------------- | ---------------------------------- |
| 共通設定         | `~/.config/jafix/config.toml` | 複数のプロジェクトで設定を共用する |
| プロジェクト設定 | `.jafix.toml`                 | プロジェクト固有のルールを指定する |

環境変数 `XDG_CONFIG_HOME` に空でない値を設定している場合は、`$XDG_CONFIG_HOME/jafix/config.toml` を使います。

ファイルを渡した `jafix check` と `jafix fix`、hookは、対象ファイルの実体があるディレクトリから親へたどり、最初に見つかった `.jafix.toml` をプロジェクト設定として読みます。
[標準入力](./cli.md#stdin)を校正するときは、カレントディレクトリから同じように探します。
途中に `.git` があれば、そのディレクトリまで探します。
一度の実行で複数のプロジェクトを扱う場合も、各ファイルに対応する設定を使います。

## 優先順位 {#precedence}

設定は既定値、共通設定、プロジェクト設定の順に適用します。
同じ項目を複数の設定で指定した場合は、あとから適用する値が優先されます。
各設定ファイルでは `level`、`[builtin]` のpreset、`[builtin]` のルールIDの順に適用します。
プロジェクト設定のレベルやpresetは、共通設定の個別指定も上書きします。

| 項目                          | 上書きの単位                                                 |
| ----------------------------- | ------------------------------------------------------------ |
| `level` | 校正のレベルが扱う5ルール。指定がなければ前の設定を引き継ぐ |
| `[builtin]` と `[filters]`    | ルールまたはfilterごと。指定がなければ前の設定を引き継ぐ     |
| ルールとfilterのオプション    | 表全体。あとから適用する表で省略したオプションは既定値を使う |
| `exclude` と `report-exclude` | 一覧ごと                                                     |

辞書ファイルなどの相対パスは、その指定を書いた設定ファイルのディレクトリを基準に解決します。

`exclude` と `report-exclude` は、プロジェクト設定で指定した項目だけを一覧ごと置き換えます。
共通設定の一覧を空にするには `[]` を指定します。
設定ファイルがどちらも無ければ、ファイルの除外は行わず、2つのfilterも無効です。

この例ではプロジェクト設定で `max` を省略しているため、`sentence-length` の上限は既定値の100です。
`no-unmatched-pair` はプロジェクト設定に指定がないため、共通設定を引き継いで無効になります。

```toml
# ~/.config/jafix/config.toml
[builtin]
sentence-length = { max = 120 }
no-unmatched-pair = false
```

```toml
# .jafix.toml
[builtin]
sentence-length = { countBy = "codepoints" }
```

## 既定の10ルール {#defaults}

| ルールID                       | 種類       | 内容                                                             |
| ------------------------------ | ---------- | ---------------------------------------------------------------- |
| `fullwidth-paren`              | 修正       | 全角括弧を半角にする                                             |
| `space-between-ja-and-alnum`   | 修正       | 日本語と半角英数字の間の空白を削除する                           |
| `space-between-ja-and-paren`   | 修正       | 日本語と括弧の間の空白を削除する                                 |
| `no-kangxi-radicals`           | 修正       | 康熙部首を対応する漢字にする                                     |
| `no-nfd`                       | 修正と指摘 | 分離した濁点と半濁点を合成する。合成できない組み合わせは指摘する |
| `no-invalid-control-character` | 修正       | 制御文字を削除する                                               |
| `no-zero-width-spaces`         | 修正       | ゼロ幅スペースを削除する                                         |
| `no-unmatched-pair`            | 指摘       | 括弧や引用符の閉じ忘れ                                           |
| `ja-no-successive-word`        | 指摘       | 同じ語の連続                                                     |
| `date-weekday-mismatch`        | 指摘       | 日付と曜日の食い違い                                             |

「修正」は `jafix fix` とhookが書き換えるルール、「指摘」は報告だけをするルールです。

## 校正のレベル {#levels}

文の長さと文体も確認する `standard` がおすすめです。
`level` は共通設定とプロジェクト設定のトップレベルに書きます。
表記と書き間違いを中心に見るときは `light`、助詞の重複と冗長な表現も確認するときは `strict` を選びます。

```toml
level = "standard"

[builtin]
preset-anti-ai-slop = true
sentence-length = { max = 120 }
```

レベルが切り替えるのは次の5ルールです。
有効にするときは、ルールの既定のオプションを使います。

| ルールID | light | standard | strict |
| --- | --- | --- | --- |
| `sentence-length` | 無効 | 有効 | 有効 |
| `no-mix-dearu-desumasu` | 無効 | 有効 | 有効 |
| `no-doubled-joshi` | 無効 | 無効 | 有効 |
| `no-doubled-conjunctive-particle-ga` | 無効 | 無効 | 有効 |
| `ja-no-redundant-expression` | 無効 | 無効 | 有効 |

ほかの指定がなければ、有効なルールは `light` で10個、`standard` で12個、`strict` で15個です。
5ルール以外は既定値や共通設定を引き継ぐため、共通設定で無効にした `fullwidth-paren` はレベルを変えても無効のままです。
共通設定の `strict` をプロジェクト設定の `light` で上書きすると、5ルールはすべて無効になります。
`level` を省略した設定ファイルでは校正のレベルによる設定を上書きしません。

AI slop対策の `preset-anti-ai-slop` はどのレベルにも追加できます。
[下書きの残り、定型句、誇張表現、箇条書きの装飾などを指摘する10ルール](./rules.md#anti-ai-slop)をまとめて有効にできます。
文脈に合う語句への指摘を外すには、同じ `[builtin]` でルールを個別に無効にするか、[filter](#filters)を使います。

## ルールを個別にオン・オフする {#rules}

`[builtin]` に[ルールID](./rules.md)をキーとして書きます。

| 値              | 意味                           |
| --------------- | ------------------------------ |
| `true`          | 既定のオプションで有効にする   |
| `false`         | 無効にする                     |
| `{ max = 120 }` | オプションを指定して有効にする |

```toml
[builtin]
no-unmatched-pair = false # 既定のルールを無効にする
common-misspellings = true # ルールを追加する
sentence-length = { max = 120 } # オプションを変えて追加する
```

`@`、`/`、`.` を含むIDは引用符で囲みます。

```toml
[builtin]
"@textlint-ja/no-synonyms" = true
"1.1.2.見出し" = true
```

```toml
[builtin]
no-unmatched-pair = false
sentence-length = { max = 120, countBy = "codepoints" }
max-kanji-continuous-len = { allow = ["情報処理推進機構"] }
ja-no-redundant-expression = { dictOptions = { dict5 = { disabled = true } } }
```

無効にした修正ルールは、`jafix fix` とhookが適用せず、`jafix check` では出しません。無効にした指摘ルールは、`jafix check` でもhookでも出しません。`space-between-ja-and-alnum` と `space-between-ja-and-paren` を無効にすると、見出しの中の空白の指摘は出ません。

## presetでまとめて有効にする {#presets}

`[builtin]` のキーには、ルールのIDのほかに、textlint由来のpresetと、jafix独自の `preset-anti-ai-slop` の名前を書けます。値は `true` か `false` です。`@` と `/` を含む名前は、TOMLのキーとして引用符で囲みます。

同じ設定ファイルでは、`false` のpreset、`true` のpreset、ルールIDの順に適用します。たとえば `preset-anti-ai-slop = false` と `"@textlint-ja/preset-ai-writing" = true` を併用すると、両方に属する `no-ai-hype-expressions` と `no-ai-list-formatting` は有効です。

| presetの名前                     | 束ねるルール                                                                                                                                                                                 |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `preset-anti-ai-slop` | [下書きの残り、定型句、誇張表現、箇条書きの装飾などを指摘する10ルール](./rules.md#anti-ai-slop) |
| `preset-ja-technical-writing`    | `sentence-length` から `ja-no-redundant-expression` までの23ルール(jafix独自の3つは含まない)                                                                                                 |
| `@textlint-ja/preset-ai-writing` | `no-ai-list-formatting` から `ai-tech-writing-guideline` までの5ルール                                                                                                                       |
| `preset-ai-words-ja`             | `no-ai-words` と `no-short-topic-comma`                                                                                                                                                      |
| `preset-ja-spacing`              | `ja-nakaguro-or-halfwidth-space-between-katakana` から `ja-space-around-strong` までの11ルール。presetが有効にするのは、`ja-space-around-emphasis` と `ja-space-around-strong` を除く9ルール |
| `preset-jtf-style`               | [JTFスタイルガイド](./rules.md#jtf-style)に基づく35ルール。presetが有効にするのは、`2.1.2.漢字`・`2.1.5.カタカナ`・`2.1.6.カタカナの長音`・`2.2.1.ひらがなと漢字の使い分け`を除く31ルール         |

`true` は、presetのルールを、presetの既定の有効・無効とオプションで有効にします。`preset-ai-words-ja` の既定の設定は `no-short-topic-comma` を無効にするので、`preset-ai-words-ja = true` で有効になるのは `no-ai-words` だけです。`preset-ja-spacing = true` は、`ja-space-around-emphasis` と `ja-space-around-strong` を除く9ルールを、ルールの既定のオプションで有効にします(`ja-space-between-half-and-full-width` は `space = "never"`)。2つは、`ja-space-around-strong = true` のようにルールのIDのキーを書くと有効になります。`preset-ja-spacing` は、`no-mixed-zenkaku-and-hankaku-alphabet` と `no-kangxi-radicals` を含みません。`false` は、presetのルールをすべて無効にします。

```toml
[builtin]
"@textlint-ja/preset-ai-writing" = true
preset-ai-words-ja = true
no-ai-hype-expressions = false
no-short-topic-comma = { maxLength = 3 }
```

presetの名前のキーと、そのpresetのルールのIDのキーを同じ表に両方書いたときは、書いた順によらずルールのIDのキーがpresetの名前のキーより優先します。上の例では、`no-ai-hype-expressions` を除く4つと `no-ai-words` が既定のオプションで、`no-short-topic-comma` が `maxLength = 3` で有効になります。presetの名前の値にオプションの表は書けません。オプションは、ルールのIDのキーで書きます。

`preset-jtf-style = true`は35ルールのうち`2.1.2.漢字`・`2.1.5.カタカナ`・`2.1.6.カタカナの長音`・`2.2.1.ひらがなと漢字の使い分け`の4ルールを除く31ルールを、ルールの既定のオプションで有効にします。textlintのpresetも、この4ルールを有効にしません。4ルールは`"2.1.2.漢字" = true`のようにルールのIDのキーを書くと有効になります。textlintではpresetの設定の中で4ルールに`true`を書いても有効にならず、オプションの表を渡す必要がありますが、jafixでは`true`で有効になります。

`preset-jtf-style = true` だけの設定は不正です。presetが有効にする `4.3.1.丸かっこ（）` は和文の丸括弧を全角にすることを求め、設定を書かなくても有効な `fullwidth-paren` は全角の丸括弧を半角にするためです(「[不正な設定](#errors)」)。全角の丸括弧を使うなら `fullwidth-paren = false` を、半角の丸括弧を使うなら `"4.3.1.丸かっこ（）" = false` を、同じ表に書きます。

```toml
[builtin]
preset-jtf-style = true
fullwidth-paren = false
"2.1.6.カタカナの長音" = true
```

## ファイルを除外する {#exclude}

| キー             | 修正   | 指摘     |
| ---------------- | ------ | -------- |
| `exclude`        | しない | 出さない |
| `report-exclude` | する   | 出さない |

```toml
# .jafix.toml
exclude = ["generated/**"]
report-exclude = ["docs/bad-examples.md"]
```

見出しの中にある、指摘に回す修正箇所も `report-exclude` の対象です。
その箇所は直さず、指摘も出しません。

`exclude` と `report-exclude` の値はglobで、symlinkを解決した対象ファイルの実体の絶対パスと比べます。`*` と `?` は `/` をまたがず、`**` は0個以上のディレクトリに当たります。そのため `**/drafts/*.md` は `drafts/a.md` に当たり、`drafts/sub/a.md` には当たりません。

値のうち、globの特殊文字(`*`、`?`、`[`、`{`)を含む最初のパスの要素より前の部分は、`~/` で始まればホームディレクトリに展開し、そのパスが存在すればsymlinkを解決した実体のパスに置き換えます。特殊文字が無ければ値の全体が対象です。この部分に含まれる特殊文字は、文字そのものとして扱います。そのため、symlinkのパスを書いた値もその実体に当たり、意図して規則に反する例を含むファイルを、symlink経由で渡されても外せます。

共通設定で指定するglobは絶対パスで書くか、`~/` または `**/` で始めます。
Windowsの絶対パスは `C:/work/docs/**` のように書けます。
プロジェクト設定では `generated/**` のような相対パターンも使えます。
相対パターンは `.jafix.toml` のあるディレクトリを基準にします。

## パターン {#patterns}

`sentence-length` の `skipPatterns`、`no-exclamation-question-mark`・`ja-unnatural-alphabet`・`ja-no-successive-word` の `allow`、`ja-no-redundant-expression` の `dictOptions` の `allows`、AIらしい書き方を指摘する6ルール(`no-short-topic-comma` 以外)と `ja-space-between-half-and-full-width` の `allows` は、パターンの配列です。各要素は、`/source/flags` の形なら正規表現、それ以外は書いた文字列そのものに当たります。正規表現は、`@textlint-rule/pattern` と同じくJavaScriptの正規表現(`u` フラグ付き)で読みます。`/source/flags` とみなすのは、`^/(.+)/([guimysd]*)$` に当たるときだけで、`/usr/bin` は文字列そのものです。`//` は、すべてに当たる空の正規表現ではなく、文字列そのものの `//` です。フラグは `i`・`m`・`s` を使えます。`g`・`u`・`d` は書いてよく、無視します。`y` は不正です。

JavaScriptの正規表現なので、後読み・先読み・後方参照を使え、`\p{sc=Han}` や `\p{Script=Han}` のようにscriptの名前を `sc=` か `Script=` 付きで書けます。`\d`・`\w`・`\b` はASCIIで判定するので、`/\d!/` は `1!` に当たり、`１!` に当たりません。行の区切りと空白の扱いもJavaScriptのとおりで、`.` は `\r`・U+2028・U+2029に当たらず、`m` 付きの `^`・`$` はこの3つも行の区切りとし、`\s` はU+FEFFを含みます。Rustの `regex` だけが読む書き方(`\p{Han}`・`(?i)`・`[[:alpha:]]`・`\z`)と、`u` 付きのJavaScriptが断る書き方(`\-` のような意味の無い退避、閉じていない `{`)は、設定の不正です。空の文字列も不正です。

## 文書内の範囲を除外する {#filters}

`[filters]` では、文書内の範囲を修正と指摘の対象から外すfilterを設定します。
`comments` と `allowlist` は、それぞれtextlintの `textlint-filter-rule-comments` 1.3.0と `textlint-filter-rule-allowlist` 4.0.0から移したものです。

値は `false`(無効)、`true`(既定のオプションで有効)、またはオプションの表です。
指定を省くと、どちらも無効です。

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: 移行の後に消す/"], allowlistConfigPaths = ["allow.yml"] }
```

filterは、指定した範囲に収まる指摘と修正を除きます。修正には、組み込みの修正ルールと利用者の置き換えが含まれます。指摘は報告する範囲、修正は置き換える範囲で判定します。始点と終点がどちらも指定範囲の内側か境界にあれば除外します。

除外は、重なり合う修正箇所の優先順位を決める前に行います。そのため、修正箇所がfilterで除外されても、重なる別の候補は残ります。

`jafix fix` とhookは、利用者の置き換えの前と、組み込みの修正ルールを適用するたびに、ファイルのその時点の内容から除外範囲を求め直します。判定には文書全体を使います。hookの対象行の外にあるコメントやパターンの一致によって、対象行の指摘を除くこともできます。

`comments` は、HTMLコメントで囲んだ範囲を校正の対象から外します。開始位置は無効化コメントの `<!--`、終了位置は対応する有効化コメントの `<!--` です。有効化コメントを省くと、文書の末尾まで除外します。

コメントに `enablingComment` の値があれば有効化します。既定値は `textlint-enable` です。これに該当せず、`disablingComment` の値があれば無効化します。既定値は `textlint-disable` です。どちらも空でない文字列で、大文字と小文字を区別します。

引用、リスト項目、表のセル、見出しの中にあるコメントも読みます。コードブロックとインラインコードの中は対象外です。

```markdown
<!-- textlint-disable no-todo, sentence-length -- 移行の後に消す -->

TODO: この段落の指摘は出ません

<!-- textlint-enable -->
```

コメントの中身から指示の文字列を除き、`--` から後ろを捨てた残りを、カンマで区切ったものがルールのIDの一覧です。一覧が空なら、すべてのルールを外します。IDを書いた有効化は、そのIDの開いている無効化のうち最後のものを閉じ、IDの無い有効化は、開いている無効化をすべて閉じます。IDを書いた有効化は、IDを書かない無効化を閉じません。`textlint-disable-next-line` は、textlintと同じく、存在しないID `-next-line` の無効化になり、何も外しません。

`anti-ai-slop/yomiyasu-chat-response` のように、jafix独自のpreset名を付けたIDも使えます。
このIDは `yomiyasu-chat-response` を個別に有効にした場合にも当たります。

```markdown
<!-- textlint-disable anti-ai-slop/yomiyasu-chat-response -->
ご質問ありがとうございます。
<!-- textlint-enable anti-ai-slop/yomiyasu-chat-response -->
```

IDはjafixのルールのID(`sentence-length`)でも、textlintがpresetの下のルールに付けるID(`ja-technical-writing/sentence-length`)でも書けます。textlintと同じく、presetの部分からは前置きの`preset-`・`textlint-rule-preset-`を、ルールの部分からは`textlint-rule-`を除いて比べます。そのため、`preset-ja-technical-writing/sentence-length`・`textlint-rule-no-todo`・`@textlint-rule/textlint-rule-pattern`も当たります。presetの部分は、`ja-technical-writing`・`@textlint-ja/ai-writing`・`ai-words-ja`・`ja-spacing`・`jtf-style`・`anti-ai-slop`のどれかで、そのpresetの束ねるルールに当たります。presetの名前で有効にしたかは問いません。どのルールにも当たらないIDは、何も外しません。半角のカンマを含む`1.2.2.ピリオド(.)とカンマ(,)`は一覧の区切りと衝突するので、どちらの書き方でも書けません。このルールはIDを書かない無効化でだけ止まります。

`allowlist` は、許可したパターンに一致した範囲を、すべてのルールについて外します。パターンは、`allow`(パターンの配列)と、`allowlistConfigPaths` のファイルの要素を、この順に合わせたものです。各要素は「[パターン](#patterns)」と同じく読み、空の文字列は不正です。パターンは、コード・URL・HTML・front matterを含む文書の元のソースの全体に当て、長さ0を含むすべての一致の範囲を外します。`^` は、`m` を付けなければ文書の先頭だけに当たります。`allowlistConfigPaths` は、文字列の配列を書いたJSONかYAMLのファイルのパスの配列で、空でない文字列です。拡張子は `.json`・`.yml`・`.yaml` のどれかです。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。

## 設定が不正なとき {#errors}

jafixは設定に誤りがあると、理由を表示して終了コード2を返します。
たとえば、定義されていないキーを書いたり、`fullwidth-paren` と `4.3.1.丸かっこ（）` のように異なる表記を求めるルールを両方有効にしたりすると、設定エラーになります。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [builtin]: `foo` は組み込みのルールのIDでもpresetの名前でもない
```

`level` に `light`、`standard`、`strict` 以外の文字列や、文字列以外の値を書くと、設定ファイルのパスと理由を返します。

次のときは、設定ファイルが不正です。理由を標準エラーに書いて終え、終了コードは `jafix check`・`jafix fix`・`jafix rules` が2、hookが1です。`[builtin]` が不正なときは、理由にルールのIDかpresetの名前を含め、オプションの誤りでは、オプションの名前も含めます。

- TOMLとして読めないか、`level`・`exclude`・`report-exclude`・`builtin`・`filters` 以外のキーがある。`rules` の表は、知らないキーなので不正です。利用者のパターンは `[builtin]` の `@textlint-rule/pattern` に書きます
- `exclude` か `report-exclude` の値をglobとして読めない。または共通設定の値が絶対パスにも `~/`・`**/` から始まるパターンにも当たらない
- `[builtin]` のキーが組み込みのルールのIDでもpresetの名前でもない
- `[builtin]` のpresetの名前の値が、`true` か `false` でない
- `[builtin]` のルールのIDの値が、`true`・`false`・表のどれでもない
- `[builtin]` のルールの表に、そのルールの持たないオプションがある(オプションを持たないルールでは、どのキーも当たります)。textlintのオプションのうち `exclusionPatterns`・`forceAppendPeriod`・`checkFootnote`・`checkCode`・`checkImage`・`separatorChars` は、jafixが対応しないので、これに当たります
- オプションの値の型か値が誤っている。`sentence-length` と `max-ten` の `max` は0以上の整数、`max-comma` と `max-kanji-continuous-len` の `max` と `no-doubled-joshi` の `min_interval` は1以上の整数、`countBy` は `"codeunits"` か `"codepoints"`、`no-invalid-control-character` の `allow` の要素は1文字の文字列、パターンは「[パターン](#patterns)」のとおりに読めるもの
- 形態素解析を使うルールのオプションの値が誤っている。`max-ten` の `touten` と `kuten` は空でない文字列、`no-doubled-joshi` の `allow`・`separatorCharacters`・`commaCharacters` の要素は空でない文字列、`no-mix-dearu-desumasu` の `prefer` で始まる3つは `""`・`"ですます"`・`"である"` のどれか、`allowNodeTypes` の要素は[ja-no-redundant-expression](./rule-options.md#ja-no-redundant-expression)に挙げた10の型のどれか、`dictOptions` のキーは `dict1` から `dict6` のどれかで、値は `disabled` と `allows` だけを持つ表
- AIらしい書き方を指摘する7ルールのオプションの値が誤っている。`disable` で始まるオプションと `enableDocumentAnalysis` は真偽値、`allows` はパターンの配列、`no-ai-words` の `dictionaryPath` は空でない文字列で `dictionaryMode` は `"append"` か `"override"`、`no-short-topic-comma` の `maxLength` は1以上の整数。textlintの `severity` は、jafixが対応しないので、知らないオプションに当たります
- `3.3.かっこ類と隣接する文字の間のスペースの有無` のオプションの値が誤っている。`allowOutsideHalfParentheses` と `requireOutsideHalfParentheses` は真偽値です。`allowOutsideHalfParentheses = false` と `requireOutsideHalfParentheses = true` の組も不正で、理由に2つのオプションの名前を含めます。前者が削除する半角の丸括弧の外側の空白を、後者が求めるためです。JTFスタイルガイドのほかの36ルールはオプションを持たないので、表にキーがあれば知らないオプションです
- 空白と字種の13ルールのオプションの値が誤っている。`ja-space-between-half-and-full-width` の `space` は `"never"`・`"always"` か、`"alphabets"`・`"numbers"`・`"punctuation"` からなる配列、`lintStyledNode` と4つの `ja-space-around-*` の `before`・`after` は真偽値、`allows` はパターンの配列、`no-mixed-zenkaku-and-hankaku-alphabet` の `prefer` は `"全角"` か `"半角"`。`exceptPunctuation` は、知らないオプションに当たります
- `no-ai-words` の `dictionaryPath` のファイルが読めないか、JSONとして読めないか、利用者の辞書の形でない。`tokens` の要素に、上に挙げたトークンの項目の名前でも `_` で始まる名前でもないキー(kuromojiの `word_id`・`word_type`・`word_position` を含む)があるときも、これに当たります。理由には `dictionaryPath` とファイルのパスを含めます
- `no-ai-words` の `dictionaryMode` が `"override"` なのに、`dictionaryPath` が無い
- ひらがな系の4ルール・`@textlint-ja/no-insert-dropping-sa`・`@textlint-ja/no-synonyms`のオプションの値が誤っている。`ja-hiragana-hojodoushi`と`ja-hiragana-fukushi`の`rulePath`は空でない文字列、`ja-keishikimeishi`の`detection_hou_kata`・`detection_ue`と、`@textlint-ja/no-synonyms`の`allowAlphabet`・`allowNumber`・`allowLexeme`は真偽値、`allows`・`preferWords`は文字列の配列です。`ja-hiragana-daimeishi`・`@textlint-ja/no-insert-dropping-sa`はオプションを持たないので、表にキーがあれば知らないオプションです
- `ja-hiragana-hojodoushi` か `ja-hiragana-fukushi` の `rulePath` のファイルが読めないか、YAMLとして読めないか、辞書の形でない。辞書は、空でない文字列の `message` と空でない配列の `dict` を持つ表で、`dict` の各項目は文字列の `expected` と空でない配列の `tokens` を持ちます。`tokens` の要素は `no-ai-words` の利用者の辞書と同じく読むので、トークンの項目の名前でも `_` で始まる名前でもないキー(`word_id`・`word_type`・`word_position` を含む)があれば、これに当たります。理由には `rulePath` とファイルのパスを含めます
- 言語によらない3ルールのオプションの値が誤っている。`date-weekday-mismatch` の `lang` は `"ja"` か `"en"`、`useCurrentYearIfMissing` は真偽値、`currentYear` は1以上の整数です。`no-dead-link` の `checkRelative`・`ignoreRedirects`・`httpOnly` は真偽値、`baseURI` と `userAgent` は空でない文字列、`ignore` はglobとして読める文字列の配列、`preferGET` はoriginを持つURLの配列です。`retry`・`maxRetryTime`・`maxRetryAfterTime` は0以上の整数、`concurrency` は1以上の整数です。textlintの `dotInIgnore`・`interval`・`intervalCap`・`linkMaxAge` は、jafixが対応しないので、知らないオプションに当たります。`no-todo` はオプションを持たないので、表にキーがあれば知らないオプションです
- 英語の4ルールのオプションの値が誤っている。`terminology` の `defaultTerms`、`spelling` の `suggestCorrections`、`write-good` の9つの判定の名前のキーは真偽値です。`terminology` の `exclude` と `common-misspellings` の `ignore` は文字列の配列、`write-good` の `whitelist` は空でない文字列の配列、`spelling` の `skipPatterns` はパターンの配列です。textlintの `write-good` の `checks` は、jafixが対応しないので、知らないオプションに当たります
- `terminology` の `terms` が、項目の配列か空でない文字列でない。項目が、空でない文字列か2つの文字列の配列でないか、`i`・`m`・`u` を付けたJavaScriptの正規表現として読めない。理由には `terms` と何番目の要素かを含めます。`skip` の要素が、`@textlint-rule/pattern` の `allowNodeTypes` と同じ13の型の名前のどれでもないときも不正です
- `terminology` の `terms` のファイルが読めないか、JSONかコメント付きのJSONとして読めないか、項目の配列でない。理由には `terms` とファイルのパスを含めます
- `spelling` の `language` が `"en"` でない。`wordDefinitionRegexp` が `/source/flags` の形でないか、正規表現として読めないか、`y` フラグを持つときも不正です
- `prh` のオプションが誤っている。`rulePaths` と `ruleContents` に辞書が1つも無い(`prh = true` を含む)、`check` で始まるオプションが真偽値でない、`checkCodeComment`・`debug`・知らないオプションがある。理由には `prh` とオプションの名前を含めます
- `prh` の `rulePaths` か `ruleContents` の辞書が誤っている。理由には `prh`、`rulePaths` か `ruleContents`、辞書のファイルのパス(`ruleContents` では何番目の要素か)を含めます。次のどれかに当たります
  - 辞書のファイルが読めないか、YAMLとして読めない。辞書の値の型が誤っている(`expected` が文字列でない、`rules` が配列でないなど)
  - ルールに `expected` が無いか、`pattern`・`patterns` の値か要素が空の文字列
  - `pattern`・`patterns` が正規表現として読めないか、配列の要素の `i` と `s` のフラグが食い違う。`regexpMustEmpty` が `$1` の形でない
  - `specs` の要素の `from` と `to` のどちらかが空、またはルールを `from` に当てた結果が `to` と違う。理由には、そのルールの `expected`、`from`、`to`、当てた結果を含めます
  - `imports` が循環する
- `@textlint-rule/pattern` のオプションが誤っている。`patterns` が無いか空(`"@textlint-rule/pattern" = true` を含む)、要素に `message` か `pattern` が無い、要素の知らないキー(`forceCode` を含む)がある、`allowNodeTypes` の型の名前が上に挙げたもの以外、`pattern` と `allows` が正規表現として読めない、`y` フラグがある。理由にはルールのID、オプションの名前、何番目の要素かを含めます
- 逆の書き方の設定。組み込みの修正ルールが直した書き方を、別のルールが元に戻すよう求める組を、両方とも有効にした場合です。hookが直した箇所への指摘が出続け、修正ルールどうしの組では修正の繰り返しが止まらないためです。理由には、2つのルールのIDと、逆の書き方を求める側の設定を含めます。理由の最後には、無効にする書き方を、設定にそのまま書けるキーと値で示します(`` `fullwidth-paren = false` か `"4.3.1.丸かっこ（）" = false` にする ``)。4つの `ja-space-around-*` の `true` の側は、どの修正ルールともnodeとの境目の空白を取り合わないので、組み合わせを問わず読み込めます。組は次のとおりです
  - 空白を求める設定(`space` が `"always"` か、`"alphabets"` か `"numbers"` を含む配列)の `ja-space-between-half-and-full-width` と、`space-between-ja-and-alnum`
  - 空白を求める設定の `ja-space-between-half-and-full-width` と、`3.1.1.全角文字と半角文字の間`
  - `4.3.1.丸かっこ（）` と `fullwidth-paren`。`fullwidth-paren` は設定を書かなくても有効なので、`preset-jtf-style = true` だけの設定はこの組に当たります
  - `requireOutsideHalfParentheses = true` の `3.3.かっこ類と隣接する文字の間のスペースの有無` と、`space-between-ja-and-paren`
  - `prefer = "全角"` の `no-mixed-zenkaku-and-hankaku-alphabet` と、`2.1.9.アルファベット`。どちらも修正ルールなので、修正を繰り返すたびに英字が全角と半角を行き来します
- 逆の置き換え。利用者の置き換えの固定の部分を、有効な組み込みの修正ルールが直す場合です。理由にはルールのID、その置き換え(`expected`・`replace`・`terms` の項目)、組み込みの修正ルールのIDを含めます。同じ箇所に当たる組み込みの修正ルールが2つ以上あれば、重なりを解く前のものをすべて挙げます
- 辞書の指摘ルールと逆の置き換え。利用者の置き換えの固定の部分を、捕捉参照に接する端を除いて、段落の直下にある本文の範囲1つだけの文書とみなし、辞書で語を別の書き方にするよう求める有効な組み込みの指摘ルールが指摘する場合です。ルールは辞書の4ルール(`2.1.5`の辞書の部分・`2.1.6`・`2.2.1`・`2.2.3`)、ひらがな系の4ルール、`ja-no-abusage`、`preferWords`を書いた`@textlint-ja/no-synonyms`、`terminology`の組み込みの辞書、`common-misspellings`です。理由にはルールのIDとその置き換え、指摘ルールのID、無効にする書き方を含めます。`terminology`の組み込みの辞書は、`defaultTerms = false`で無効にする書き方を示します。品詞や前後の語で決まる指摘は、固定の部分だけでは出ないことがあり、そのときは不正にしません。ほかの指摘ルール(`4.2.7`などの記号のルール、`spelling`、`preferWords`を書かない`@textlint-ja/no-synonyms`など)は別の書き方で両方を満たせるので、判定に入りません
- `[filters]` のキーが、`comments`・`allowlist` のどちらでもない。値が `true`・`false`・表のどれでもない。`comments` に知らないオプションがあるか、`disablingComment`・`enablingComment` が空でない文字列でない。`allowlist` に知らないオプションがあるか、`allow` の要素が「[パターン](#patterns)」のとおりに読めない(空の文字列を含む)。理由には `filters`、filterのID、オプションの名前を含めます
- `allowlistConfigPaths` が、空でない文字列の配列でない。またはそのファイルが、読めない・拡張子が `.json`・`.yml`・`.yaml` のどれでもない・中身が文字列の配列でない・要素がパターンとして読めない(空の文字列を含む)のどれかに当たる。ファイルの誤りでは、理由にファイルのパスを含めます

## 設定例 {#example}

```toml
exclude = ["~/.dotfiles/docs/bad-examples.md", "**/drafts/**"]
report-exclude = ["**/notes/**"]

[builtin]
no-unmatched-pair = false
sentence-length = { max = 120, countBy = "codepoints" }

[[builtin."@textlint-rule/pattern".patterns]]
message = "AIが多用する語"
pattern = "/照合|正本/"

[[builtin."@textlint-rule/pattern".patterns]]
message = "感嘆符を使わない"
pattern = "/[!！]/"
```

## さらに詳しく {#more}

- [ルールIDと内容を調べる](./rules.md)
- [ルールのオプションと既定値を調べる](./rule-options.md)
- [置き換えの適用順と競合を確認する](./rule-behavior.md#application)

## 統合したルールID {#consolidated-rules}

`[builtin]`や指摘を無効にするコメントで旧IDを使っている場合は、下表に従って変更してください。旧IDと現在のIDを両方指定していた場合は、現在のIDに設定をまとめます。presetだけを指定している場合は変更不要です。複数のpresetで同じルールを有効にしても、判定は1回です。

| 旧ID | 現在のID |
| --- | --- |
| `ja-hiragana-keishikimeishi` | `ja-keishikimeishi` |
| `2.2.2.算用数字と漢数字の使い分け` | `arabic-kanji-numbers` |
| `3.1.2.全角文字どうし` | `ja-no-space-between-full-width` |
| `3.2.カタカナ語間のスペースの有無` | `ja-nakaguro-or-halfwidth-space-between-katakana` |
| `4.1.3.ピリオド(.)、カンマ(,)` | `1.2.1.句点(。)と読点(、)` |
| `4.3.8.一重引用符` | 設定を削除 |

`arabic-kanji-numbers`は例外と重ならない箇所をすべて指摘します。`一つ返事で三つ`では`三つ`だけを指摘します。`1.2.1`は日本語の文字に隣接する半角ピリオドと半角カンマを調べます。
