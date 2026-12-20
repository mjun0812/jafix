# ルールの判定とtextlintとの違い

## 修正ルール {#fixes}

修正ルールはMarkdownの本文に当てます。`jafix fix` とhookは箇所を書き換え、`jafix check` は位置を表示します。

### 修正の対象になる本文 {#fix-prose}

本文には、段落、リスト、見出し、表のセル、強調、取り消し線、リンクの文字列、引用、脚注の本文と、インラインHTMLタグに挟まれた文字列を含めます。コードブロック、インラインコード、画像、URL、front matter、HTMLのタグとHTMLブロックは修正の対象外です。

### 文字と空白の修正 {#fix-characters-spacing}

日本語と英数字や括弧の間の空白を削除する`typography.spacing.outer`と`typography.brackets.outer`は、漢字、ひらがな、カタカナ、長音符`ー`を日本語の文字として扱います。句読点はこの範囲に入らないため、`です。 Rust`の空白は残ります。空白は半角と全角の両方が対象で、連続して並んでいればまとめて削除します。textlintから移したルールは、元のルールと同じ範囲の文字を日本語として扱います。 [空白と字種の設定](./rule-options.md#spacing) · [JTFスタイルガイドのルール一覧](./rules.md#jtf-style)

文字を修正する主なルールと修正内容を次の表に示します。

| ルール | 修正する内容 |
| --- | --- |
| `characters.normalization` | 結合文字の濁点・半濁点や単独の `゛` `゜` を前の文字と合成します。 |
| `characters.invisible.control` | タブ・改行・復帰を除く制御文字と、U+202AからU+202Eの方向制御文字を削除します。 |
| `typography.katakana.width` | 段落の直下にある半角カナを全角にします。 |

`characters.normalization`は、`あ`と濁点のように1文字に合成できない組み合わせを指摘します。引用・強調・リンクの中の文字列は対象外です。`typography.katakana.width`は表のセル・強調・太字・リンク・引用・見出しの中の半角カナを対象から外します。

日本語と英数字や括弧の間の空白を削除する2ルールは、インラインコード・強調・リンク・HTMLタグとの境目の空白(`` `code` の ``や`**強調** の`)を残します。空白と字種のルールのうち、本文の範囲ごとに当てる修正ルールも同じです。

インラインコード・リンク・太字・強調との境目の空白を削除する場合は、対応する`typography.inline-spacing.code`、`typography.inline-spacing.link`、`typography.inline-spacing.strong`、`typography.inline-spacing.emphasis`を有効にします。HTMLタグとの境目の空白はいずれのルールでも残ります。

### 参照リンクと見出しの扱い {#fix-links-headings}

参照リンクは、形式によって修正の対象が変わります。

| 形式 | 例 | リンクの文字列の扱い |
| --- | --- | --- |
| 省略形 | `[設定 API]` | 対応する定義がある場合は修正と指摘の対象外 |
| collapsed形 | `[設定 API][]` | 対応する定義がある場合は修正と指摘の対象外 |
| full形 | `[設定 API][api]` | 本文と同じく修正の対象 |

省略形とcollapsed形では、表示する文字列が定義のラベルを兼ねます。jafixは定義との対応を保つために、その文字列を残します。

見出しの本文でアンカーを変える修正は、指摘として出します。対象は、日本語と英数字や括弧の間の空白を削除する2ルール、`characters.normalization`、`characters.invisible.zeroWidth`、`characters.invisible.control`、空白と字種のルールの修正、`markdown.emphasis.bold`です。

たとえば `## API の設計` はアンカーが `api-の設計` です。空白を消すと `apiの設計` に変わり、元の見出しへのリンクが切れます。`typography.brackets.prefer` が全角括弧を半角にしてもアンカーは変わらないので、見出しでも修正します。JTFスタイルガイドの修正ルールは段落の直下に当てるため、見出しは対象外です。

### 修正が重なった場合の優先順位 {#fix-overlaps}

組み込みの修正ルールの箇所が重なったら、次の順で1件を選びます。`jafix check` も選んだ1件だけを出します。

1. 先に始まる箇所を選びます。
2. 始まりが同じなら、長い箇所を選びます。
3. 範囲も同じなら、`jafix rules` の一覧で前にあるルールを選びます。

たとえば`typography.spacing = true`と`typography.brackets = true`を指定して`日本語 Rust と語 （補足） です`を確認すると、`Rust`の前後は`typography.spacing.outer`、括弧の外側は`typography.brackets.outer`の箇所になります。同じ範囲に当たる`typography.spacing.boundary`と`typography.brackets.spacing`の箇所はここで除きます。jafix独自のルールが当たらない`です。 Rust`の空白には、`space = ["punctuation"]`を指定した`typography.spacing.boundary`が当たります。

見出し内の指摘にも同じ優先順位を使います。

### 1回の実行で修正を繰り返す範囲 {#fix-repeat}

`jafix fix` とhookは、対象行の内容が変わらなくなるまで組み込みの修正ルールを繰り返し当てます。あるルールが直した結果に別のルールが当たっても、1回の実行で両方の修正が入ります。

| 入力 | 先に当たる修正 | 同じ実行で得られる結果 |
| --- | --- | --- |
| `日本語 Ｒｕｓｔ` | `typography.alphabet-width.preferWidth` が英字を半角にする | `日本語Rust` |
| `日本語 Rust` の空白の直後にゼロ幅スペースがある | 既定の `characters.invisible.zeroWidth` がゼロ幅スペースを削除する | `日本語Rust` |
| `か` と結合文字の濁点の後に空白と英字が続く | 既定の `characters.normalization` が濁点を合成する | 濁点を合成した後、空白も削除する |
| `日本語 ＡＢＣ です` | 有効にした `typography.alphabet-width.half` が英字を半角にする | `日本語ABCです` |

`jafix check` は元の内容に当たる箇所を出します。修正の結果を再解析して初めて見つかる箇所は、`jafix fix` やhookの繰り返しで扱います。

## 利用者の置き換えの適用順と競合 {#application}

利用者の置き換えは `custom.prh` の辞書、`custom.pattern` の `replace`、`english.terminology` の `terms` で指定します。 [辞書とパターンの設定](./rule-options.md#custom-rules) · [terminologyの設定](./rule-options.md#terminology)

### 修正の順序と重なる箇所の選び方 {#replacement-order}

`jafix fix` とhookは、置き換えで生じた全角括弧や空白も同じ実行で直します。

```text
利用者の置き換えを1回適用
  ↓
文書を解析し直す
  ↓
組み込みの修正ルールを適用
  │
  ├─ 変更あり → 解析に戻る
  └─ 変更なし → 修正を終える
```

組み込みのルールどうしが重なる場合は、[組み込みの修正の優先順位](#fix-overlaps)を参照してください。

複数の置き換えが重なった場合は、次の順で選びます。

1. 先に始まる箇所を選びます。
2. 始まりが同じなら、長い箇所を選びます。
3. 範囲も同じなら、`custom.prh`、`custom.pattern`、`english.terminology` の順で優先します。

同じルールの中では `patterns` の前にある要素を優先します。`english.terminology` は文字列の項目を優先し、配列の項目どうしでは `terms` の前にある項目を選びます。
選んだ箇所と重なる置き換えは対象から外し、`jafix check` にも選んだ箇所だけを出します。

### 置き換え済みの文字列 {#already-replaced}

一致の周りがすでに置き換え後の文字列なら、修正と指摘の対象から外します。たとえば `サーバ` を `サーバー` にする辞書は、`サーバを` を `サーバーを` に直し、書いてある `サーバー` は残します。

### 見出しと改行を含む箇所 {#headings-newlines}

見出しと改行を含む箇所は、自動で書き換えずにそのルールのIDで指摘します。

| 箇所 | 理由 | 文面に添える補足 |
| --- | --- | --- |
| 見出しの中 | 見出しのアンカーが変わるとリンクが切れるため。アンカーが変わらない置き換えも指摘します。 | 見出しのアンカーが変わるので、見出しへのリンクも直す |
| 一致した文字列か置き換え後の文字列に改行がある | hookが修正前後で行番号が変わらないことを前提にしているため。 | 改行を含むので直さない |

### 組み込みの修正ルールとの競合 {#conflicting-fixes}

有効な組み込みの修正ルールが置き換え結果の固定部分を書き換える場合、その設定は読み込めません。固定部分は `expected` や `replace` で `$1` などの捕捉参照を除いた箇所です。

たとえば `typography.brackets.prefer = "半角"`を指定すると、置き換え後の全角括弧を半角に戻すため `expected: （$1）` を使えません。エラーに表示されたルールを無効にするか、置き換えを変更してください。 [不正な設定](./configuration.md#errors)

### 太字を含む置き換え {#bold-replacements}

`markdown.emphasis.bold` が有効な場合、日本語の文に挟まれても太字として表示される形を使います。たとえば `注意` の置き換え先には `**「注意」**` を指定できません。`「**注意**」` のように、太字の記号をかぎ括弧の内側に置きます。

| 判定 | `/(注意)/` の置き換え先 |
| --- | --- |
| 設定が不正 | `**「$1」**`、`**$1。**`、`** $1**` |
| 読み込める | `**$1**`、`「**$1**」` |

捕捉参照の内容によって太字になる組は読み込めます。実際の参照の内容で太字にならず、修正のたびに記号が増える場合は、太字が成立する形に変更してください。

### インライン要素の前後の空白 {#inline-spacing}

`typography.inline-spacing`の4項目 は、設定の判定では対象外です。固定部分を本文の文字列として読んでおり、インラインコード、リンク、太字、強調は解析しないためです。たとえば`typography.inline-spacing.strong`を有効にして`zz`を`日本語 **b** 日本語`にする辞書は読み込めます。実行時は置き換えた後に太字の前後の空白を削除し、結果は`日本語**b**日本語`になります。

### 組み込みの辞書との競合 {#conflicting-dictionary-rules}

有効な組み込みの指摘ルールが辞書を使って別の表記を求める場合も、設定は読み込めません。たとえば `typography.katakana.longVowel` を有効にすると、`サーバー` を `サーバ` にする辞書は使えません。 [判定に使うルールと捕捉参照の扱い](./configuration.md#errors)

## 指摘ルール {#findings}

jafixは組み込みの指摘ルールに当たる箇所と、修正ルールのうち自動で直せない箇所を指摘します。`replace` のない `custom.pattern` の要素も指摘の対象です。

自動で直せないのは、見出しの中の修正ルールの箇所と、見出しの中や改行を含む利用者の置き換えです。見出しの指摘は元の修正ルールのIDで出し、見出しへのリンクも直すよう文面で伝えます。 [利用者の置き換え](#application)

### 本文の範囲ごとの判定 {#report-prose-range}

語や記号を見るルールは、Markdownの要素で区切られた本文の範囲ごとに判定します。たとえば `照**合**` を `照合` とは扱いません。インラインコード・強調・リンク・HTMLタグが境目になります。形態素解析を使うルールも、各範囲を個別にトークンに分けます。

引用やリンクの中まで見るかはルールによって異なります。`custom.pattern` は、`allowNodeTypes` で指定した型を除く本文に当たります。 [パターンの設定](./rule-options.md#textlint-rule-pattern)

前後の空白を見る`typography.inline-spacing`で`before`または`after`を`true`にすると、インラインコードや太字などと、日本語の文字が接する箇所を指摘します。 [空白の設定](./rule-options.md#spacing)

### 段落と文の区切り {#report-paragraphs-sentences}

段落と文の単位で判定するのは、`sentence.length`、`punctuation.comma-count.ascii`、`punctuation.period.paragraph`、`typography.brackets.sentence`、`punctuation.comma-count.japanese`、`sentence.repetition.particles`、`sentence.repetition.ga`、`sentence.repetition.conjunctions`、`wording.redundancy`です。

Markdownを解析して得た段落には、リスト項目・引用・脚注の定義の中の段落も入ります。`punctuation.period.paragraph` はこの3つの中の段落を対象から外します。`sentence.length` は引用の中の段落と、子がリンク1つだけの段落を対象から外します。

段落の文字列には、本文に加えてインラインコードの中身と画像のaltを入れます。形態素解析を使うルールでは、インラインコードの中身を同じ文字数の `ー` に置き換えてからトークンに分けます。引用の中の段落も対象から外します。`wording.redundancy` が引用を含めるかは `allowNodeTypes` で決まります。

文は `。` `.` `?` `!` などで区切ります。括弧や引用符が開いている間と、`Mr.` のような略語の `.` は区切りにしません。ハード改行(行末の2つの空白または `\`)では、次の行が列挙の記号から始まる場合に、括弧が開いていても文を区切ります。

| 文を区切る箇所 | 条件 |
| --- | --- |
| ハード改行の次の行 | `– `、`— `、`• `、`・`、Markdownの箇条書き記号、`.`・`．`・`)`・`、` を伴う番号、括弧で囲んだ数字か英字が行頭にある場合 |
| 対応表の行 | `api -> micro` のように、英数字の名前と空白を挟んだ矢印(`->`・`=>`・`→`)、空白のない値だけで構成する場合 |
| ラベル行の末尾 | `**項目名**:` にインラインコードの値だけが続く場合 |
| 紹介文の末尾 | コロンで終わる紹介文の次がURLだけの行の場合 |

小数点に数字が続く番号は列挙の記号として扱いません。記号やラベルがない行は文の続きとして扱います。独立した項目にも読める場合にこの扱いを選ぶのは、長い文を見逃さないためです。

`typography.brackets.sentence`はハード改行を文の区切りにしません。括弧や引用符は行をまたいで閉じられます。`sentence.length`は、継続行の行頭の空白とタブを文の長さから外します。

### 見出し・リスト・文書全体の判定 {#report-other-scopes}

| 判定の単位 | ルールと対象 |
| --- | --- |
| リスト項目の元の文字列 | `markdown.emphasis.list` は、項目の先頭の太字の型と、入れ子を含む項目内の段落の最初の絵文字を見ます。 |
| 段落と見出しの元の文字列 | `markdown.emphasis.emphasis` が見ます。 |
| リスト項目の直下 | `expression.draft-residue.todo` は、項目の先頭のタスク記号と直下の段落を見ます。 |
| リンクの宛先 | `markdown.links` は、インラインのリンク、自動リンク、裸のURL、参照リンクの定義を見ます。 |
| 段落全体の文字列 | `wording.technical-style` が見ます。 |
| 文書の直下の段落と次のブロック | `markdown.colon` と、`wording.technical-style` の構造化の一部が見ます。 |
| 見出し | `punctuation.period.heading` は引用の外の見出しの末尾を見ます。 |
| リスト | `sentence.style.list` は直下の項目を数えます。 |
| 段落ごとの記号 | `typography.brackets`の段落単位の判定 は記号の対を数えます。 |
| 文書全体 | `sentence.style.consistency`、`wording.technical-style` の件数の要約、`sentence.style.body`、`sentence.style.caption`、`wording.synonyms` が見ます。 |

`markdown.emphasis.list` と `markdown.emphasis.emphasis` は、インラインコードやHTMLのタグの中で始まるか終わる一致を捨てます。リスト項目のコードブロックも対象外です。`expression.draft-residue.todo` のタスクの判定では、インラインコード・リンク・強調の中と、入れ子の項目を外します。

`markdown.links` は見出し・表のセル・リスト項目・脚注の中の宛先も確認します。段落全体を見る `wording.technical-style` は、リスト項目・引用・脚注の定義の中の段落も対象にします。インラインコードは同じ文字数の半角空白に置き換えるため、その前後の語はつながりません。

文書の直下を見る2ルールは、リスト項目・引用・脚注の定義の中の段落を対象から外します。`markdown.colon` は、次がコードブロック・リスト・引用・表の段落を見ます。`wording.technical-style` の構造化は、次がリストの段落を見ます。

JTFスタイルガイドの指摘ルールは、段落の直下の文字列、見出し、リスト、段落、文書全体のいずれかを見ます。辞書の4項目は、`custom.prh` と同じく対象行と重なる本文の範囲だけを見ます。`typography.brackets`の段落単位の判定は、段落のうち本文の記号を数え、インラインコードの中身と画像のaltを外します。 [JTFスタイルガイドのルール一覧](./rules.md#jtf-style)

`wording.synonyms`は文書全体で同義語の見出しを数えてから、指摘する箇所を決めます。`sentence.style.consistency`は、引用の外にある見出し、箇条書きの段落、それ以外の段落のそれぞれで「である」と「ですます」を文書全体で数えます。hookは、リストや文書を数えるルールでも全体を調べてから、対象行にある指摘だけを返します。

### 範囲が同じ指摘のまとめ方 {#report-merge}

範囲の始まりと終わりが両方とも同じ指摘ルールの指摘は、1件にまとめて出します。ルールの違う指摘が重なると、同じ問題を別々の指摘として読ませてしまうためです。textlintは同じ箇所の指摘もルールごとに出すので、この点が違います。

まとめた指摘のルールIDは、`jafix rules` の出力と同じ順に並べて `, ` でつなぎます。文面もルールIDと同じ順に ` / ` でつなぎ、同じ文面は1回だけ入れます。位置は範囲の始まりで、出力の並びは位置の順のままです。JSONでは、`rule_ids` に同じ順のルールIDが入ります。 [JSON出力](./cli.md#json)

まとめるのは、filterで外した後に残った指摘です。一方のルールだけを外した範囲には、残ったルールの指摘だけが出ます。始まりだけが同じ指摘や、一部だけ重なる指摘は、直し方が違うのでまとめません。修正ルールに当たる箇所も、指摘ルールの指摘とはまとめません。

画像のaltの中への指摘のうち、位置が画像の先頭になるものは、まとめません。文や段落の単位で当てるルールでは、altの中の位置がすべて画像の先頭になり、altの中の別々の箇所への指摘が同じ範囲になるためです。`english.spelling.dictionary` のように、altの中の語の位置をそのまま出す指摘は、範囲が同じならまとめます。同じルールの別の判定項目が同じ範囲に当たれば、ルールIDを1回だけ表示します。個別の判定項目を持たないルールは、同じ範囲への指摘を1件ずつ出します。`custom.pattern` の複数の要素が同じ範囲に当たる場合が、これに当たります。

`wording.redundancy` と `wording.technical-style` の指摘の範囲は、一致した表現の最初の文字から最後の文字までです。直後に強調やコメントの記号があっても、範囲には入りません。ただし、文字参照やエスケープを含む強調やリンクの中では、その文字列の終わりを範囲の終わりにします。形態素解析を使うほかのルールの多くは、最初のトークンだけを範囲にします。そのため、同じ表現に当たっても、範囲が違えばまとまりません。この2つのルールの指摘を [`comments` filter](./configuration.md#filters) などで外すには、表現の全体が外す範囲に入っている必要があります。

## yomiyasuとの違い {#yomiyasu}

jafixは、文書の種類にかかわらず、yomiyasuで文書の種類を指定しない場合の条件を使います。`.yomiyasu-words/` に相当する例外は [`allowlist` filter](./configuration.md#filters) で指定します。

yomiyasuは該当する行に1件ずつ指摘を出します。jafixは、ルールに応じて文ごと、または語や記号ごとに指摘します。ダッシュの指摘も該当する箇所をすべて出します。 [ルール一覧と例文](./rules.md#ai-writing)

### 太字にならない記号の修正

`markdown.emphasis.bold` は、たとえば `**「重要」**` を `「**重要**」` に直します。太字だけが増え、既存の強調やリンクなどが保たれる場合に修正します。見出しや改行を含む組、解析結果が変わって修正の安全性を確認できない組は指摘します。

## textlintとの違い {#textlint}

移行時は、自動で直る箇所、判定の範囲、オプションの違いを確認してください。指摘の列はjafixでは文字単位、textlintではUTF-16のコードユニット単位です。jafixは元のMarkdown上の位置に指摘を出します。 [設定のパターン](./configuration.md#patterns)

### 形態素解析を使わない技術文書向けルール {#textlint-technical-non-morph}

- `punctuation.period.paragraph` と `characters.number.notation` は指摘だけを出します。見出し内でアンカーが変わる修正も指摘になります。 [参照リンクと見出しの扱い](#fix-links-headings)
- textlintはハード改行で文を区切りません。jafixは箇条書きのように並んだ行を条件に応じて別の文に分け、継続行の字下げを `sentence.length` の文字数から外します。 [段落と文の区切り](#report-paragraphs-sentences)
- `punctuation.comma-count.ascii`と`sentence.kanji-run`の`max`には正の整数を指定します。`exclusionPatterns`、`forceAppendPeriod`、`checkFootnote`、`checkCode`、`checkImage`は使えません。

### 形態素解析を使う技術文書向けルール {#textlint-technical-morph}

jafixはlinderaとIPADIC、textlintはkuromojiで語を分けます。語の区切りや品詞が変わると、助詞の重複や語の並びの指摘が変わります。

- `punctuation.comma-count.japanese`の`kuten`と`sentence.repetition.particles`の`separatorCharacters`を指定しても、文の区切りは変わりません。`sentence.repetition.ga`の`separatorChars`は使えません。
- `sentence.style.consistency`は引用を外し、入れ子のリスト項目を1回ずつ数えます。`．`で終わる文も数えます。
- `wording.misuse` と `wording.redundancy` は指摘だけを出します。`wording.misuse` で範囲を外すには `prh:disable` に代えて [`comments` filter](./configuration.md#filters) を使います。

### AIが多用する書き方 {#textlint-ai-writing}

- `markdown.emphasis.list` と `markdown.emphasis.emphasis` は、リスト項目の中でもコードブロックやHTMLブロックを対象から外します。見出しの太字は指摘だけを出します。
- `markdown.colon` はコロンの直前の空白を除いて判定します。`punctuation.short-topic-comma` は、文頭から読点の手前までを文字単位で数えます。
- `expression.ai-vocabulary.words` は本文の範囲をまたぐ語の並びを対象から外します。利用者の辞書では `word_id`、`word_type`、`word_position` は使えません。 [辞書の書き方](./rule-options.md#ai-word-dictionary)
- `wording.technical-style` の件数の要約は、`enableDocumentAnalysis` を `true` にすると出ます。`severity` は使えません。

### prhとパターンによる置き換え {#textlint-replacements}

- jafixは元の文書上で重なる置き換えを1回だけ選びます。見出しや改行を含む箇所は指摘にし、すでに置き換え後の表記になっている箇所は対象から外します。 [修正の順と直さない箇所](#application)
- `custom.prh` の `expected` だけの指定では、`C++` のような記号を含む語も使えます。`prh:disable`、`checkCodeComment`、`debug` は使えません。
- `custom.pattern` で `replace = ""` を指定すると、一致箇所を削除します。`patterns` が空、または正規表現に `y` フラグがある場合は設定が不正になります。`forceCode` は使えません。
- `allowNodeTypes` は、その設定を書いたパターンの対象だけを変えます。後続のパターンや同じ型の外にある本文は引き続き判定します。

### 空白と字種 {#textlint-spacing}

- 括弧と `/` の周りに連続する空白は、行頭の字下げを残してまとめて削除します。`𠮷 A` のように漢字の後ろに空白があっても、漢字を保ちます。
- `typography.inline-spacing.link`では、裸のURLの前後の空白を外さないため、URLの範囲が変わりません。太字と強調の周りも、空白がないとMarkdownの表示が変わる箇所は残します。
- `typography.spacing.boundary`では、`allows`に一致した文字列の直後まで除外範囲を広げません。`exceptPunctuation`は使えません。
- `typography.alphabet-width.preferWidth`の`prefer`は`"全角"`か`"半角"`を指定します。 [空白と字種の設定](./rule-options.md#spacing)

### JTFスタイルガイド {#textlint-jtf-style}

- 語の表記を辞書でそろえるルールは指摘だけを出します。空白の削除や全角英数字の半角化など、自動で直せる範囲はルールによって異なります。 [JTFスタイルガイドのルール一覧](./rules.md#jtf-style)
- 文体は1行に複数の文があっても数えます。リストでは直下の項目だけを数え、入れ子の項目を親のリストで数え直しません。
- `typography.katakana.spelling`と`characters.hiragana.dictionary` の辞書は、カタカナや漢字が前後に続く一致を外します。`アンティーク` の `アンティ` や `何時間` の `何時` は指摘しません。
- `typography.brackets.angles` は矢印や比較記号の `<` と `>` を山かっこに数えません。

### ひらがな・さ入れ・同義語 {#textlint-japanese-wording}

- ひらがなとさ入れのルールは本文の範囲ごとに判定します。複数の範囲にまたがる語の並びは対象外です。
- `characters.hiragana.noun`では`detection_hou_kata`と`detection_ue`を個別に設定できます。片方を省いても、そちらの判定は有効です。空の`rulePath`や辞書の未知の項目名は設定の不正になります。
- `wording.synonyms` は、表記の揺れを見つけると、使われた表記それぞれの最後の出現位置を指摘します。`preferWords` で指定した表記への変更も指摘にとどめます。 [同義語の設定](./rule-options.md#ja-synonyms)

### TODO・日付・リンク {#textlint-general}

#### TODOと未完了タスク {#textlint-todo}

`expression.draft-residue.todo` は、本文の同じ範囲に複数ある `TODO:` もすべて指摘します。未完了のリスト項目は、本文がなくても指摘します。

#### 日付と曜日 {#textlint-date-weekday}

`markdown.date-weekday-mismatch` が確認する言語は日本語と英語です。`2024-04-23(月)` のように、日付と曜日で言語が異なる書き方も確認します。`今年` と `本年` は `currentYear` で指定した年を基準にします。曜日の訂正は指摘だけを出します。

#### リンク先の確認 {#textlint-dead-links}

`markdown.links` は `baseURI` に指定したパスを、末尾の `/` の有無によらずディレクトリとして扱います。`baseURI` がなく `httpOnly` が `true` なら、相対パスと `/` から始まる絶対パスを調べません。外部URLのリダイレクト先は指摘の文面で示します。`dotInIgnore`、`interval`、`intervalCap`、`linkMaxAge` は使えません。 [リンクの設定](./rule-options.md#no-dead-link)

### 英語の文章 {#textlint-english}

#### 英語の用語の表記 {#textlint-terminology}

`english.terminology` は `javascriptを使う` のように、日本語の文字に接する用語も指摘します。設定ファイルと同じディレクトリを基準に `terms` のパスを解決します。npmパッケージの名前は指定できません。組み込みの辞書に当たった箇所は指摘になります。

#### 英単語の綴り {#textlint-spelling}

`english.spelling.dictionary` は識別子、ファイルパス、略語などを対象から外します。候補の並びや数は、辞書を引くライブラリの違いによって変わります。`wordDefinitionRegexp` は `/source/flags` の形式で書き、空の一致は対象外です。

#### よくある誤綴り {#textlint-misspellings}

`english.spelling.common` はWikipediaの誤綴り一覧から作った辞書を使うため、textlintとは一部の項目が異なります。修正候補が複数ある語では、すべての候補を指摘の文面に入れます。

#### 英語の文体 {#textlint-write-good}

`english.write-good` の `whitelist` は、本文の範囲の先頭を含むすべての出現に当たります。`so` と `thereIs` は、終わりの記号がない最後の文にも当たります。`checks` は使えません。 [write-goodの設定](./rule-options.md#write-good)

### コメントと許可パターンのfilter {#textlint-filters}

`comments` には、presetに含まれるルールでも `sentence.length` のようにルールIDだけを書きます。`allowlist` のパターンはJavaScriptの正規表現として読み、`u` フラグを付けます。指摘や修正の範囲全体が外す範囲に収まるときだけ除きます。 [filterの設定](./configuration.md#filters)
