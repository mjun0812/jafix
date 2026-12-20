# 除外とフィルター



ファイルの除外(`exclude`・`report-exclude`)、パターンの書き方、文書内の範囲を除外するfilter(`[filters]`)を説明します。基本の設定やルールの選び方は[設定の基本](./configuration.md)を参照してください。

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

`sentence.length`の`skipPatterns`、`punctuation.sentence-marks.prohibit`・`characters.unnatural-alphabet`・`sentence.successive-word`の`allow`、`wording.redundancy`の`dictOptions`の`allows`、AIらしい書き方を指摘する6ルール(`punctuation.short-topic-comma`以外)と`typography.spacing.boundary`の`allows`は、パターンの配列です。各要素は、`/source/flags`の形なら正規表現、それ以外は書いた文字列そのものに当たります。正規表現は、`custom.pattern`と同じくJavaScriptの正規表現(`u`フラグ付き)で読みます。`/source/flags`とみなすのは、`^/(.+)/([guimysd]*)$`に当たるときだけで、`/usr/bin`は文字列そのものです。`//`は、すべてに当たる空の正規表現ではなく、文字列そのものの`//`です。フラグは`i`・`m`・`s`を使えます。`g`・`u`・`d`は書いてよく、無視します。`y`は不正です。

JavaScriptの正規表現なので、後読み・先読み・後方参照を使え、`\p{sc=Han}` や `\p{Script=Han}` のようにscriptの名前を `sc=` か `Script=` 付きで書けます。`\d`・`\w`・`\b` はASCIIで判定するので、`/\d!/` は `1!` に当たり、`１!` に当たりません。行の区切りと空白の扱いもJavaScriptのとおりで、`.` は `\r`・U+2028・U+2029に当たらず、`m` 付きの `^`・`$` はこの3つも行の区切りとし、`\s` はU+FEFFを含みます。Rustの `regex` だけが読む書き方(`\p{Han}`・`(?i)`・`[[:alpha:]]`・`\z`)と、`u` 付きのJavaScriptが断る書き方(`\-` のような意味の無い退避、閉じていない `{`)は、設定の不正です。空の文字列も不正です。

## 文書内の範囲を除外する {#filters}

`[filters]` では、文書内の範囲を修正と指摘の対象から外すfilterを設定します。
`comments` と `allowlist` は、それぞれtextlintの `textlint-filter-rule-comments` 1.3.0と `textlint-filter-rule-allowlist` 4.0.0から移したものです。

値は `false`(無効)、`true`(既定のオプションで有効)、またはオプションの表です。
指定を省くと、どちらも無効です。

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: 公開前に消す/"], allowlistConfigPaths = ["allow.yml"] }
```

filterは、指定した範囲に収まる指摘と修正を除きます。修正には、組み込みの修正ルールと利用者の置き換えが含まれます。指摘は報告する範囲、修正は置き換える範囲で判定します。始点と終点がどちらも指定範囲の内側か境界にあれば除外します。

除外は、重なり合う修正箇所の優先順位を決める前に行います。そのため、修正箇所がfilterで除外されても、重なる別の候補は残ります。

`jafix fix` とhookは、利用者の置き換えの前と、組み込みの修正ルールを適用するたびに、ファイルのその時点の内容から除外範囲を求め直します。判定には文書全体を使います。hookの対象行の外にあるコメントやパターンの一致によって、対象行の指摘を除くこともできます。

`comments` は、HTMLコメントで囲んだ範囲を校正の対象から外します。開始位置は無効化コメントの `<!--`、終了位置は対応する有効化コメントの `<!--` です。有効化コメントを省くと、文書の末尾まで除外します。

コメントに `enablingComment` の値があれば有効化します。既定値は `textlint-enable` です。これに該当せず、`disablingComment` の値があれば無効化します。既定値は `textlint-disable` です。どちらも空でない文字列で、大文字と小文字を区別します。

引用、リスト項目、表のセル、見出しの中にあるコメントも読みます。コードブロックとインラインコードの中は対象外です。

```markdown
<!-- textlint-disable expression.draft-residue, sentence.length -- 公開前に消す -->

TODO: この段落の指摘は出ません

<!-- textlint-enable -->
```

コメントの中身から指示の文字列を除き、`--` から後ろを捨てた残りを、カンマで区切ったものがルールのIDの一覧です。一覧が空なら、すべてのルールを外します。IDを書いた有効化は、そのIDの開いている無効化のうち最後のものを閉じ、IDの無い有効化は、開いている無効化をすべて閉じます。IDを書いた有効化は、IDを書かない無効化を閉じません。`textlint-disable-next-line` は、textlintと同じく、存在しないID `-next-line` の無効化になり、何も外しません。

コメントには`expression.draft-residue`のように「分野.ルール」のIDを書きます。`.todo`まで書くと、どのルールにも当たりません。

プリセット名を付けると、そのプリセットにルールの判定が1つでも含まれる場合に、ルール全体を無効にします。次の例ではチャットの応答に加えて、個別に有効にしたTODOの指摘も消えます。`anti-ai-slop`にTODOの判定は含まれません。

```markdown
<!-- textlint-disable anti-ai-slop/expression.draft-residue -->

TODO: 直す

ご質問ありがとうございます。

<!-- textlint-enable anti-ai-slop/expression.draft-residue -->
```

`allowlist` は、許可したパターンに一致した範囲を、すべてのルールについて外します。パターンは、`allow`(パターンの配列)と、`allowlistConfigPaths` のファイルの要素を、この順に合わせたものです。各要素は「[パターン](#patterns)」と同じく読み、空の文字列は不正です。パターンは、コード・URL・HTML・front matterを含む文書の元のソースの全体に当て、長さ0を含むすべての一致の範囲を外します。`^` は、`m` を付けなければ文書の先頭だけに当たります。`allowlistConfigPaths` は、文字列の配列を書いたJSONかYAMLのファイルのパスの配列で、空でない文字列です。拡張子は `.json`・`.yml`・`.yaml` のどれかです。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。
