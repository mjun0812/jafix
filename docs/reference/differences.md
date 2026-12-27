# textlint・yomiyasuとの違い

jafixはtextlintやyomiyasuのルールをRustで再実装しています。移植元のルールと挙動が異なる点をまとめます。jafix自体の基本的な動作モデルは[判定と修正の仕組み](../concepts/behavior.md)を参照してください。

## yomiyasuとの違い {#yomiyasu}

jafixは文書の種類にかかわらず、yomiyasuで文書の種類を指定しない場合の条件を使います。`.yomiyasu-words/`に相当する例外は[`allowlist` filter](../guides/filters.md#filters)で指定します。

yomiyasuは該当する行に1件ずつ指摘を出します。jafixはルールに応じて文ごと、または語や記号ごとに指摘します。ダッシュの指摘も該当する箇所をすべて出します。 [ルール一覧](../rules/index.md#ai-writing)

### 太字にならない記号の修正

`markdown.emphasis.bold`はたとえば`**「重要」**`を`「**重要**」`に直します。太字だけが増え、既存の強調やリンクなどが保たれる場合に修正します。見出しや改行を含む組、解析結果が変わって修正の安全性を確認できない組は指摘します。

## textlintとの違い {#textlint}

指摘の列はjafixでは文字単位、textlintではUTF-16のコードユニット単位です。jafixは元のMarkdown上の位置に指摘を出します。 [パターン記法](./config.md#patterns)

### 形態素解析を使わない技術文書向けルール {#textlint-technical-non-morph}

- `punctuation.period.paragraph`と`characters.number.notation`は指摘だけを出します。見出し内でアンカーが変わる修正も指摘になります。 [参照リンクと見出しの扱い](../concepts/behavior.md#fix-links-headings)
- textlintはハード改行で文を区切りません。jafixは箇条書きのように並んだ行を条件に応じて別の文に分け、継続行の字下げを`sentence.length`の文字数から外します。
- `punctuation.comma-count.ascii`と`sentence.kanji-run`の`max`には正の整数を指定します。`exclusionPatterns`、`forceAppendPeriod`、`checkFootnote`、`checkCode`、`checkImage`は使えません。

### 形態素解析を使う技術文書向けルール {#textlint-technical-morph}

jafixはlinderaとIPADIC、textlintはkuromojiで語を分けます。語の区切りや品詞が変わると、助詞の重複や語の並びの指摘が変わります。

- `punctuation.comma-count.japanese`の`kuten`と`sentence.repetition.particles`の`separatorCharacters`を指定しても文の区切りは変わりません。`sentence.repetition.ga`の`separatorChars`は使えません。
- `sentence.style.consistency`は引用を外し、入れ子のリスト項目を1回ずつ数えます。`．`で終わる文も数えます。
- `wording.misuse`と`wording.redundancy`は指摘だけを出します。`wording.misuse`で範囲を外すには`prh:disable`に代えて[`comments` filter](../guides/filters.md#filters)を使います。
- `wording.misuse`は「接続を確率する」や「発生確立」の同音語の取り違えも指摘します。

### AIが多用する書き方 {#textlint-ai-writing}

- `markdown.emphasis.list`と`markdown.emphasis.emphasis`はリスト項目の中でもコードブロックやHTMLブロックを対象から外します。見出しの太字は指摘だけを出します。
- `markdown.colon`はコロンの直前の空白を除いて判定します。`punctuation.short-topic-comma`は文頭から読点の手前までを文字単位で数えます。
- `expression.ai-vocabulary.words`は本文の範囲をまたぐ語の並びを対象から外します。利用者の辞書では`word_id`、`word_type`、`word_position`は使えません。 [辞書の書き方](./rule-options.md#ai-word-dictionary)
- `wording.technical-style`の件数の要約は`enableDocumentAnalysis`を`true`にすると出ます。`severity`は使えません。

### prhとパターンによる置き換え {#textlint-replacements}

- jafixは元の文書上で重なる置き換えを1回だけ選びます。見出しや改行を含む箇所は指摘にし、すでに置き換え後の表記になっている箇所は対象から外します。 [修正の適用順と優先順位](../concepts/behavior.md#application)
- `custom.prh`の`expected`だけの指定では`C++`のような記号を含む語も使えます。`prh:disable`、`checkCodeComment`、`debug`は使えません。
- `custom.pattern`で`replace = ""`を指定すると一致箇所を削除します。`patterns`が空、または正規表現に`y`フラグがある場合は設定が不正になります。`forceCode`は使えません。
- `allowNodeTypes`はその設定を書いたパターンの対象だけを変えます。後続のパターンや同じ型の外にある本文は引き続き判定します。

### 空白と字種 {#textlint-spacing}

- 括弧と`/`の周りに連続する空白は、行頭の字下げを残してまとめて削除します。`𠮷 A`のように漢字の後ろに空白があっても漢字を保ちます。
- `typography.inline-spacing.link`では裸のURLの前後の空白を外さないためURLの範囲が変わりません。太字と強調の周りも、空白がないとMarkdownの表示が変わる箇所は残します。
- `typography.spacing.boundary`では`allows`に一致した文字列の直後まで除外範囲を広げません。`exceptPunctuation`は使えません。
- `typography.alphabet-width.preferWidth`の`prefer`は`"全角"`か`"半角"`を指定します。 [空白と字種の設定](./rule-options.md#spacing)

### JTFスタイルガイド {#textlint-jtf-style}

- 語の表記を辞書でそろえるルールは指摘だけを出します。空白の削除や全角英数字の半角化など、自動で直せる範囲はルールによって異なります。 [JTFスタイルガイドのルール一覧](../rules/index.md#jtf-style)
- 文体は1行に複数の文があっても数えます。リストでは直下の項目だけを数え、入れ子の項目を親のリストで数え直しません。
- `typography.katakana.spelling`と`characters.hiragana.dictionary`の辞書ではカタカナや漢字が前後に続く一致を外します。`アンティーク`の`アンティ`や`何時間`の`何時`は指摘しません。
- `typography.brackets.angles`は矢印や比較記号の`<`と`>`を山かっこに数えません。

### ひらがな・さ入れ・同義語 {#textlint-japanese-wording}

- ひらがなとさ入れのルールは本文の範囲ごとに判定します。複数の範囲にまたがる語の並びは対象外です。
- `characters.hiragana.noun`では`detection_hou_kata`と`detection_ue`を個別に設定できます。片方を省いてもそちらの判定は有効です。空の`rulePath`や辞書の未知の項目名は設定の不正になります。
- `wording.synonyms`は移植元の同義語辞書にSudachiDictの普通名詞と動詞の表記を加えています。表記の揺れを見つけると、使われた表記それぞれの最後の出現位置を指摘します。`preferWords`で指定した表記への変更も指摘にとどめます。 [同義語の設定](./rule-options.md#ja-synonyms)

### TODO・日付・リンク {#textlint-general}

- **`expression.draft-residue.todo`**: 本文の同じ範囲に複数ある`TODO:`もすべて指摘します。未完了のリスト項目は本文がなくても指摘します。
- **`markdown.date-weekday-mismatch`**: 日本語と英語を確認し、`2024-04-23(月)`のように日付と曜日で言語が異なる書き方も確認します。`今年`と`本年`は`currentYear`を基準にします。曜日の訂正は指摘だけです。
- **`markdown.links`**: `baseURI`のパスは末尾`/`の有無によらずディレクトリとして扱います。`baseURI`がなく`httpOnly`を`true`にした場合は相対パスと`/`始まりの絶対パスを調べません。外部URLのリダイレクト先は指摘文面で示します。`dotInIgnore`、`interval`、`intervalCap`、`linkMaxAge`は使えません。 [リンクの設定](./rule-options.md#no-dead-link)

### 英語の文章 {#textlint-english}

- **`english.terminology`**: `javascriptを使う`のように日本語の文字に接する用語も指摘します。`terms`のパスは設定ファイルと同じディレクトリ基準で解決します。npmパッケージ名は指定できません。組み込み辞書に当たった箇所は指摘になります。
- **`english.spelling.dictionary`**: 識別子・ファイルパス・略語などを対象から外します。候補の並びや数は辞書ライブラリの違いで変わります。`wordDefinitionRegexp`は`/source/flags`形式で書き、空の一致は対象外です。
- **`english.spelling.common`**: Wikipediaの誤綴り一覧から作った辞書を使うためtextlintとは一部異なります。修正候補が複数ある語はすべての候補を文面に入れます。
- **`english.write-good`**: `whitelist`は本文の範囲の先頭を含むすべての出現に当たります。`so`と`thereIs`は終端記号がない最後の文にも当たります。`checks`は使えません。 [write-goodの設定](./rule-options.md#write-good)

### コメントと許可パターンのfilter {#textlint-filters}

`comments`にはpresetに含まれるルールでも`sentence.length`のようにルールIDだけを書きます。`allowlist`のパターンはJavaScriptの正規表現として読み`u`フラグを付けます。指摘や修正の範囲全体が外す範囲に収まるときだけ除きます。 [filterの設定](../guides/filters.md#filters)
