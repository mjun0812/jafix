# ルールのオプション

[ルール一覧](./rules.md)で、対応するルールの種類と初期状態を確認できます。

- [空白・字種とJTFスタイルガイド](./rule-options-style.md)
- [用語・リンク・英語のルール](./rule-options-language.md)
- [利用者の置き換え](./replacements.md)

組み込みのルールは121個です。
`fullwidth-paren`、`space-between-ja-and-alnum`、`space-between-ja-and-paren` の3つはjafix独自の修正ルールです。
`prh` と `@textlint-rule/pattern` は、利用者が書いた辞書やパターンに従って置き換えや指摘をします。
yomiyasu由来の22のルールは、[ルール一覧](./rules.md#yomiyasu)にあります。`yomiyasu-bold-not-rendered` は修正ルールで、ほかの21は指摘ルールです。

textlintから移した94ルールの内訳は次のとおりです。

- `textlint-rule-preset-ja-technical-writing` の23ルール
- `@textlint-ja/textlint-rule-preset-ai-writing` の5ルール(`no-ai-list-formatting` から `ai-tech-writing-guideline` まで)
- `textlint-rule-preset-ai-words-ja` の2ルール(`no-ai-words` と `no-short-topic-comma`)
- `textlint-rule-preset-ja-spacing` の11ルール(`ja-nakaguro-or-halfwidth-space-between-katakana` から `ja-space-around-strong` まで)
- 日本翻訳連盟(Japan Translation Federation、JTF)のスタイルガイドに基づく37ルール(`textlint-rule-preset-jtf-style` の `1.1.1.本文` から `4.3.8.一重引用符` まで)
- `textlint-rule-no-mixed-zenkaku-and-hankaku-alphabet` と `textlint-rule-no-kangxi-radicals`
- ひらがなで書く語、さ入れ言葉、同義語を見る7ルール(`ja-hiragana-hojodoushi` から `@textlint-ja/no-synonyms` まで)
- 言語によらない3ルール(`no-todo`、`date-weekday-mismatch`、`no-dead-link`)
- 英語の文章を見る4ルール(`terminology`、`spelling`、`common-misspellings`、`write-good`)

textlint由来のルールでは、ルールIDとオプションの名前を揃えています。
設定ファイルの [`[builtin]`](./configuration.md#rules) で、有効にするルールとオプションを選べます。

## yomiyasu由来のルール {#yomiyasu}

yomiyasu由来のルールは、次のように1つずつ有効にします。値は `true` か `false` で、オプションはありません。

```toml
[builtin]
yomiyasu-bold-not-rendered = true
yomiyasu-instruction-residue = true
yomiyasu-chat-response = true
yomiyasu-meta-filler = true
yomiyasu-summary-restatement = true
yomiyasu-meta-intro = true
yomiyasu-count-declaration = true
yomiyasu-ai-phrase = true
yomiyasu-placeholder-residue = true
yomiyasu-short-mochiron = true
yomiyasu-say-hedge = true
yomiyasu-fragment-run = true
yomiyasu-cleft-list-ending = true
yomiyasu-copy-comma-noun = true
yomiyasu-bare-verb-chain = true
yomiyasu-dash-decoration = true
yomiyasu-dash-insertion = true
yomiyasu-dash-list-ending = true
yomiyasu-emoji-prohibited = true
yomiyasu-renyo-noun = true
yomiyasu-slop-vocabulary = true
yomiyasu-katakana-term = true
```

`yomiyasu-placeholder-residue` 以外は、判定の条件を、yomiyasu 3.4.1のlintのうち同じ名前の規則から写しています。yomiyasuの `meta_filler` の15の型のうち、チャット応答の2つの型は `yomiyasu-chat-response` が、残りの13の型は `yomiyasu-meta-filler` が見ます。yomiyasuと変えるのは次の点です。

- 文書の種類による出し分けをしません。文書の種類を指定しないyomiyasuと同じ判定を、すべての文書に当てます
- 利用者の語の一覧(`.yomiyasu-words/`)を読みません。指摘を外すには、[`[filters]`](./configuration.md#filters)の `allowlist` を使います
- yomiyasuは指摘を行ごとに1件出します。jafixは、文の単位のルールでは文ごとに文の先頭へ、語や記号を見るルールでは当たった語や記号ごとにその先頭へ、1件を出します
- yomiyasuは、ダッシュの指摘を1文書に3件までにします。jafixは件数の上限を持ちません
- `yomiyasu-emoji-prohibited` は、yomiyasuの絵文字の範囲表を写さず、Unicodeの文字の性質で判定します。絵文字の性質(Emoji)を持つ字から、数字・`#`・`*`・地域指示記号を除いた字を絵文字とみます。ただし、`©` `®` `™` `▶` など、文字として表示するのが標準の36字は、異体字セレクタU+FE0Fが続くときだけ絵文字とみます。U+FE0Eが続く字は、絵文字とみません。キーキャップ(`1️⃣`)と、地域指示記号2つの組(旗)も絵文字とみます。このため、yomiyasuとは2つの点で結果が変わります。Unicode 17.0以降に足された絵文字は、jafixが使うUnicodeのデータの版が上がるまで当たりません。地域指示記号の組は、yomiyasuが持つ地域コードの一覧に無い組にも当たります
- 本文の範囲と文の区切り方は、jafixの仕組みを使います。句点の代わりに置いた絵文字では、文を区切りません
- 本文には見出しの記号(`##`)を含めません。yomiyasuは見出しの記号も行の文字として読むので、見出しの最初の文が名詞の並びをダッシュで終えるとき(`## 速さ、軽さ、静けさ──。`)、`dash_decoration` にします。jafixは `yomiyasu-dash-list-ending` で指摘します
- 脚注の定義(`[^1]: 〜`)の本文にも当てます。yomiyasuは脚注の定義の行を見ません
- 文頭の語を見る型(`重要なのは、` `まとめると、` `本記事では、` など)は、リンクの文字列の先頭にあっても当てます。yomiyasuは行頭の `[` などの記号も行の文字として読むので、リンクの文字列の先頭にある型には当てません
- `yomiyasu-bold-not-rendered` は、見出しの中の組と、改行を含む組を直さずに指摘します。yomiyasuは、この組にも直し方の案を出します

定型の前置きと結びを見る4つのルール(`yomiyasu-meta-filler`・`yomiyasu-summary-restatement`・`yomiyasu-meta-intro`・`yomiyasu-count-declaration`)は、段落とリスト項目の文に当て、見出し・表のセル・引用は見ません。文は、jafixの文をさらに `。` `！` `？` `!` `?` の直後で区切ったものです。かぎ括弧の中も見るので、`「見落とされがち」という語。` は `yomiyasu-meta-filler` に当たります。「〜と言っても過言ではありません」の型だけは、かぎ括弧と角括弧の中を見ません。「いかがでしたでしょうか」のように文末に固定した型は、文末の後ろの空白・絵文字・矢印・波線と、対の開きが文頭か、句点(`。` `．` など)か述語の直後にある閉じかっこを除いた文にも当てます。

`yomiyasu-ai-phrase` は、「見立てです」「潜む」「が招く」「欠かせない存在」「という挙動を排除」「なんよ」「て形の体言止め」「多岐にわたる」「が求められている」の9つの言い回しを見ます。段落・リスト項目・見出しの文と表のセルに当て、引用は見ません。ただし「なんよ」は段落とリスト項目だけに、「て形の体言止め」「多岐にわたる」「が求められている」はリスト項目の外の段落だけに当てます。かぎ括弧・角括弧・引用符の中、リンクの文字列、英数字の識別子(`snake_case`・`camelCase`・`.` や `/` を含む語)は見ません。

`yomiyasu-placeholder-residue` は、yomiyasuのlintには無い、jafix独自の判定です。yomiyasu 3.4.1の `references/slop-catalog.md` が「仮置きの残り」に挙げる次の4つの形を、見出し・段落・リスト項目・表のセルの本文で指摘します。会話や引用の中の伏せ字は残すので、かぎ括弧(`「」` `『』`)の中と引用は見ません。

- `〇〇` `○○` のように、`〇` か `○` が2つ以上続く並び
- `XXX` のように、大文字の `X` が3つ以上続く並び。前後が英数字の並び(`XXXL`・`MAXXX`)は除きます
- `[ここに概要を入れる]` のように、角括弧の中が「ここに」で始まる並び
- `【要確認】`

文の形を見る6つのルールは、次の文に当てます。表のセルと引用は、どのルールも見ません。

- `yomiyasu-short-mochiron` は、文頭の「もちろん、」の後に10字以内の語だけが続く文(`もちろん、失敗もする。`)を指摘します。問いや依頼への答えの定型(`もちろん、大丈夫です。`)と、はい・いいえで答える問いの直後の文は除きます
- `yomiyasu-cleft-list-ending` は、「〜のは、」の後に名詞を並べ、述語を書かずに終える文(`今回の改修で増えたのは、画面、帳票、通知。`)を指摘します。直前の文が問いのときと、「のは」の前の動詞の語幹の漢字を直前の文が含むときは、前提を書いてあるとみて除きます。頭が `yomiyasu-meta-filler` の型の文(`重要なのは、`)も除きます。かぎ括弧と角括弧の中は見ません
- `yomiyasu-fragment-run` は、1〜4字の短い文を3つ以上続けた並び(`効く。重い。安い。`)を、並びの最初の文の先頭に1件指摘します
- `yomiyasu-say-hedge` は、文末の「と言えるでしょう」を指摘します。体言の後(`契約と言えるでしょう。`)と「〜に当たると言えるでしょう」は、区分に当たるかの判断なので除きます。ただし、`有効` や `重要` のような形容動詞の語幹の後は当てます
- `yomiyasu-copy-comma-noun` は、修飾語と短い名詞の間に読点を打って名詞で終える20字以下の文(`軽い、美しい仕様。`)を指摘します
- `yomiyasu-bare-verb-chain` は、主語と目的語の無い動詞を読点で3つ以上並べる30字以下の文(`走る、跳ぶ、投げる。`)を指摘します

`yomiyasu-short-mochiron`・`yomiyasu-cleft-list-ending`・`yomiyasu-fragment-run` は、段落とリスト項目の文に当て、見出しは見ません。`yomiyasu-say-hedge`・`yomiyasu-copy-comma-noun`・`yomiyasu-bare-verb-chain` は、見出しの文も見て、かぎ括弧・角括弧・引用符の中とリンクの文字列を見ません。直前の文は、同じ段落の前の文です。段落の最初の文では、直前の段落かリスト項目の最後の文、それも無ければ直前の見出しです。間に表・コードブロック・HTML・引用を挟むときは、直前の文が無いものとして扱います。区切り線を挟むときの扱いはルールで違います。`yomiyasu-short-mochiron` は直前の文が無いものとして扱い、`yomiyasu-cleft-list-ending` は区切り線を越えて前の段落か見出しの最後の文を見ます。

ダッシュを見る3つのルールは、ダッシュの記号(`—` `―` `─` `━`)を見ます。en dash(`–`)、長音(`ー`)、波ダッシュ(`〜`)は見ません。ダッシュのある行を、yomiyasuと同じく次の順に調べて1つのルールに振り分け、そのルールで当たった箇所ごとに指摘します。同じ行に、ほかの2つのルールの指摘は出しません。見出し・段落・リスト項目に当て、表のセルと引用は見ません。

- 文頭から短い語を読点で3つ以上並べ、ダッシュで閉じて文を終える形(`速さ、軽さ、静けさ──。`)が行にあれば、`yomiyasu-dash-list-ending` が、その閉じのダッシュごとに指摘します
- そうでなく、補足や言い換えをダッシュで挟む形(`今日——正確には昨日——連絡しました。`)が行にあれば、`yomiyasu-dash-insertion` が、挟んだ句ごとに最初のダッシュの位置へ指摘します
- どちらも無い行(`これが答えだ——それだけだ。`)では、`yomiyasu-dash-decoration` が、連続するダッシュごとに指摘します

次のダッシュは指摘しません。出典や著者を示す行頭のダッシュ(`— 出典: 山田太郎`)、リンクの後ろで著者を添えるダッシュ、区間や路線を表すダッシュ(`東京―大阪間`)、かぎ括弧・角括弧の中とリンクの文字列のダッシュです。罫線を含む行と、ダッシュのほかに記号と空白しかない行(`――◆――`)も見ません。

`yomiyasu-emoji-prohibited` は、見出し・段落・リスト項目・表のセル・引用の絵文字を指摘します。間に何も挟まずに続く絵文字は、ZWJでつないだものを含めて1件にまとめます。インラインコードと画像のaltの中は見ません。

`yomiyasu-slop-vocabulary` は、AIが多用する比喩的な語を指摘します。`手触り`・`解像度`・`土台`・`羅針盤` など30語は、語の一部にあっても当てます(`体温計` の `体温`)。`ゲート`・`閉包`・`台帳`・`〜のOS`・`本質を突く`・`真理`・`装置` の7つは、別の語を巻き込まないよう形で確かめます(`ナビゲート`・`推移閉包`・`資産台帳`・`真理値`・`安全装置` は除きます)。重なる語は、長いほうだけを指摘します。かぎ括弧の中も見ます。見出し・段落・リスト項目に当て、表のセルと引用は見ません。`no-ai-words` と同じ語(`正本`・`土台`・`ゲート`)に当たるときは、両方のルールが指摘します。

`yomiyasu-katakana-term` は、`マイルストーン`・`シナジー`・`ロードマップ` など、意味の薄くなりやすいカタカナ語30語を指摘します。長い語の一部にあっても当て(`ライティングソリューション`)、直後に数字か英字が続く語(`マイルストーン1`)は除きます。`yomiyasu-renyo-noun` は、他動詞の連用形を1語だけ名詞にした語を「の」で受ける形(`結果の確かめ`・`案の比べ`)を、「の」の位置に指摘します。語の一覧はyomiyasuの48語です。名詞とくっつけた複合語(`資金集め`)と複合動詞から来た語(`見直し`)には当たりません。2つのルールは、見出し・段落・リスト項目・表のセルに当て、引用は見ません。かぎ括弧・角括弧・引用符の中、リンクの文字列、英数字の識別子も見ません。

`yomiyasu-bold-not-rendered` は、太字として表示されず `**` が文字のまま残る組を見つけ、直し方を確かめられた組を直す修正ルールです。見出し・段落・リスト項目・表のセル・引用の本文に残った `**` の組のうち、内側が記号で外側が文字の `**` のように、太字の始まりか終わりとして読まれないものを見ます。インラインコードの中とエスケープした `\*` は見ません。直し方は、次の順に試します。

- 内側がかっこで始まり、対のかっこで終わるときは、かっこの内側だけを太字にします(`**「重要」**` → `「**重要**」`)。かっこは `「」` `『』` `（）` `()` `【】` `〔〕` `［］` `[]` `〈〉` `《》` `“”` `‘’` `＜＞` です
- 内側が句読点(`。` `、` `．` `，` `！` `？` `!` `?`)で終わるときは、句読点を太字の外に出します(`**重要。**次` → `**重要**。次`)
- 内側の端の空白を削除し、それでも太字にならない側には、外側に半角空白を1つ入れます(`** 重要**` → `**重要**`、`**注意：**ここ` → `**注意：** ここ`)

直すのは、直した後の2つの `**` が太字の始まりと終わりになると確かめられた組だけです。太字の始まりと終わりの判定は、GFMの規則(ASCIIの記号とUnicodeのP)とCommonMarkの規則(UnicodeのPとS)の両方で行います。さらに、組のあるブロックをMarkdownとして解析し直し、その組だけが太字に増えて、ほかの強調・太字・リンク・インラインコード・画像が変わらないことを確かめます。どの直し方も確かめられない組は、直さずに `太字の記号がそのまま表示される。記号と括弧や空白の位置を確認する` と指摘します。次の組も、直さずに指摘します。どの記号を組にするつもりかが決まらないか、直すと困ることがあるためです。

- 見出しの中の組。直すと見出しのアンカーが変わるので、直し方の文面に「見出しのアンカーが変わるので、見出しへのリンクも直す」を続けます
- 開きの `**` から閉じの `**` までに改行を含む組。hookは組の始まりの行で対象行かを決めるので、直すと対象行でない行まで書き換わります
- 内側に `*` を含む組と、`*` が3つ以上続く記号の組
- `*` の並びが3つ以上あるブロックで、内側の端の空白だけが原因の組(`**a**と** b**です`)

1つの組は、開きの `**` から閉じの `**` までの1つの修正の箇所で、外側に入れる空白も含めて書き換えます。直す組は1行に収まるので、hookは対象行にある組だけを直します。組の内側にほかの修正ルールの箇所があると、重なりの規則で1回目は太字だけを直し、繰り返しの2回目に内側を直します。たとえば既定の設定では、`これは**（重要）**です。` が `これは(**重要**)です。` になります。直した組は太字になるので、このルールがもう一度当たることはありません。

太字の前後の空白を削除する `ja-space-around-strong` と同時に有効にできます。`ja-space-around-strong` は、消すと太字でなくなる空白を消さないので、外側に入れた空白は残り、修正は往復しません。`**注意：**ここです。` は `**注意：** ここです。` になり、もう一度 `jafix fix` にかけても変わりません。

## 技術文書向けとAI表現のルール {#technical-writing}

ほかのルールは、使うルールのIDか[presetの名前](./configuration.md#presets)を `[builtin]` に書いて有効にします。
`preset-ja-technical-writing = true` を指定すると、文の長さや文体を見るルールを含む23ルールが有効になります。
`prh` と `@textlint-rule/pattern` を使うには、[利用者の置き換え](./replacements.md)のオプションに辞書かパターンを書きます。

`textlint-rule-preset-ja-technical-writing` のうち、`max-ten` から `ja-no-redundant-expression` までの11ルールは、形態素解析で文を語(トークン)に分けて判定します。
`no-ai-colon-continuation`、`no-ai-words`、`no-short-topic-comma` と、ひらがな、さ入れ、同義語の7ルールも形態素解析を使います。
形態素解析には [lindera](https://github.com/lindera/lindera) と、バイナリに埋め込んだIPADICの辞書を使います。

| ルールのID                                        | 種類                   | 内容                                                                                                                 | オプション(既定値)                                                                                                                                                                                    |
| ------------------------------------------------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fullwidth-paren`                                 | 修正                   | 全角括弧を半角の `(` と `)` に置き換える                                                                             | なし                                                                                                                                                                                                  |
| `space-between-ja-and-alnum`                      | 修正                   | 日本語の文字と半角英数字の間の空白を削除する                                                                         | なし                                                                                                                                                                                                  |
| `space-between-ja-and-paren`                      | 修正                   | 日本語の文字と開き括弧の間、閉じ括弧と日本語の文字の間の空白を削除する                                               | なし                                                                                                                                                                                                  |
| `sentence-length`                                 | 指摘                   | 1文の長さが `max` を超える                                                                                           | `max`(100)、`skipPatterns`([])、`skipUrlStringLink`(true)、`countBy`("codeunits")                                                                                                                     |
| `max-comma`                                       | 指摘                   | 1文の `,` の数が `max` を超える                                                                                      | `max`(3)                                                                                                                                                                                              |
| `max-kanji-continuous-len`                        | 指摘                   | 漢字が `max` 文字を超えて続く                                                                                        | `max`(6)、`allow`([])                                                                                                                                                                                 |
| `arabic-kanji-numbers`                            | 指摘                   | 算用数字と漢数字を使い分ける(JTFスタイルガイドの2.2.2)                                                               | なし                                                                                                                                                                                                  |
| `ja-no-mixed-period`                              | 指摘                   | 段落の末尾が句点で終わらない                                                                                         | `periodMark`("。")、`allowPeriodMarks`([])、`allowEmojiAtEnd`(false)                                                                                                                                  |
| `no-nfd`                                          | 修正と指摘             | 濁点・半濁点を前の文字と合成する。合成できない組み合わせは指摘する                                                   | なし                                                                                                                                                                                                  |
| `no-invalid-control-character`                    | 修正                   | 制御文字を削除する                                                                                                   | `allow`([])                                                                                                                                                                                           |
| `no-zero-width-spaces`                            | 修正                   | ゼロ幅スペース(U+200B)を削除する                                                                                     | なし                                                                                                                                                                                                  |
| `no-exclamation-question-mark`                    | 指摘                   | `!` `?` `！` `？` を使わない                                                                                         | `allow`([])、`allowHalfWidthExclamation`・`allowFullWidthExclamation`・`allowHalfWidthQuestion`・`allowFullWidthQuestion`(いずれもfalse)                                                              |
| `no-hankaku-kana`                                 | 修正                   | 半角カナを全角にする                                                                                                 | なし                                                                                                                                                                                                  |
| `ja-unnatural-alphabet`                           | 指摘                   | 日本語に挟まれた1文字のアルファベットを使わない                                                                      | `allow`(["a", "i", "u", "e", "o", "n", "/[A-Z]/"])、`allowCommonCase`(true)                                                                                                                           |
| `no-unmatched-pair`                               | 指摘                   | 対になる括弧や引用符が閉じていない                                                                                   | なし                                                                                                                                                                                                  |
| `max-ten`                                         | 指摘                   | 1文の読点の数が `max` を超える                                                                                       | `max`(3)、`strict`(false)、`touten`("、")、`kuten`("。")                                                                                                                                              |
| `no-doubled-joshi`                                | 指摘                   | 1文の中で、同じ助詞が近くに続く                                                                                      | `min_interval`(1)、`strict`(false)、`allow`([])、`separatorCharacters` (`[".", "．", "。", "?", "!", "？", "！"]`)、`commaCharacters`(["、", "，"])                                                      |
| `no-doubled-conjunctive-particle-ga`              | 指摘                   | 1文に逆接の接続助詞「が」が2回以上ある                                                                               | なし                                                                                                                                                                                                  |
| `no-doubled-conjunction`                          | 指摘                   | 段落の中で、文の最初の接続詞が、それより前で接続詞を持つ最後の文と同じ                                               | なし                                                                                                                                                                                                  |
| `no-mix-dearu-desumasu`                           | 指摘                   | 見出し・本文・箇条書きのそれぞれで、「である」調と「ですます」調を併用する                                           | `preferInHeader`("")、`preferInBody`("ですます")、`preferInList`("である")、`strict`(false)                                                                                                           |
| `no-double-negative-ja`                           | 指摘                   | `ないこともない` などの二重否定を使う                                                                               | なし                                                                                                                                                                                                  |
| `no-dropping-the-ra`                              | 指摘                   | ら抜き言葉を使う                                                                                                     | なし                                                                                                                                                                                                  |
| `ja-no-weak-phrase`                               | 指摘                   | `かも` や `思う` などの弱い表現を使う                                                                                 | なし                                                                                                                                                                                                  |
| `ja-no-successive-word`                           | 指摘                   | 同じ語が2回続く                                                                                                      | `allowOnomatopee`(true)、`allow`([])                                                                                                                                                                  |
| `ja-no-abusage`                                   | 指摘                   | `値を返却する` などの誤用を使う                                                                                     | なし                                                                                                                                                                                                  |
| `ja-no-redundant-expression`                      | 指摘                   | 「することができる」などの冗長な表現を使う                                                                           | `allowNodeTypes`(["BlockQuote", "Link", "ReferenceDef", "Code"])、`dictOptions`({})                                                                                                                   |
| `no-ai-list-formatting`                           | 指摘(初期状態は無効)       | リスト項目の先頭で太字とコロン・ハイフン・ダッシュを組み合わせるか、リスト項目で絵文字を使う                         | `allows`([])、`disableBoldListItems`・`disableEmojiListItems`(いずれもfalse)                                                                                                                          |
| `no-ai-hype-expressions`                          | 指摘(初期状態は無効)       | 誇張した表現(25語)を使う                                                                                             | `allows`([])、`disableAbsolutenessPatterns`・`disableAbstractPatterns`・`disabledPredictivePatterns`(いずれもfalse)                                                                                   |
| `no-ai-emphasis-patterns`                         | 指摘(初期状態は無効)       | 絵文字と太字を組み合わせるか、太字の情報プレフィックスか、見出しの中で太字を使う                                     | `allows`([])、`disableEmojiEmphasisPatterns`・`disableInfoPatterns`・`disableHeadingEmphasisPatterns`(いずれもfalse)                                                                                  |
| `no-ai-colon-continuation`                        | 指摘(初期状態は無効)       | 述語とコロンで終わる段落の後に、コードブロック・リスト・引用・表を続ける                                             | `allows`([])、`disableCodeBlock`・`disableList`・`disableQuote`・`disableTable`(いずれもfalse)                                                                                                        |
| `ai-tech-writing-guideline`                       | 指摘(初期状態は無効)       | 冗長な表現・受け身・具体性の無い語・表記の揺れ・箇条書きにできる列挙を使う                                           | `allows`([])、`disableRedundancyGuidance`・`disableVoiceGuidance`・`disableClarityGuidance`・`disableConsistencyGuidance`・`disableStructureGuidance`(いずれもfalse)、`enableDocumentAnalysis`(false) |
| `no-ai-words`                                     | 指摘(初期状態は無効)       | AIが多用する語を使う。語は品詞と原形で見分ける                                                                       | `allows`([])、`dictionaryPath`(なし)、`dictionaryMode`("append")                                                                                                                                      |
| `no-short-topic-comma`                            | 指摘(初期状態は無効)       | 短い主題を示す「は」の直後に読点を打つ                                                                               | `maxLength`(5)                                                                                                                                                                                        |
| `prh`                                             | 修正と指摘(初期状態は無効) | 利用者のprhの辞書に書いた置き換えで本文を直す                                                                        | `rulePaths`・`ruleContents`(いずれもなし。合わせて1つ以上)、`checkLink`・`checkBlockQuote`・`checkEmphasis`(いずれもfalse)、`checkHeader`・`checkParagraph`(いずれもtrue)                             |
| `@textlint-rule/pattern`                          | 修正と指摘(初期状態は無効) | 利用者のパターンの一致を、`replace` があれば直し、無ければ指摘する                                                   | `patterns`(なし。要素は `message`・`pattern`・`replace`・`allows`・`allowNodeTypes`)                                                                                                                  |
| `ja-nakaguro-or-halfwidth-space-between-katakana` | 指摘(初期状態は無効)       | カタカナ語の間を全角空白で区切る                                                                                     | なし                                                                                                                                                                                                  |
| `ja-no-space-around-parentheses`                  | 修正(初期状態は無効)       | 括弧(`[` `]` `（` `）` `［` `］` `「` `」` `『` `』`)の外側と内側の空白を削除する                                    | なし                                                                                                                                                                                                  |
| `ja-no-space-around-slash`                        | 修正(初期状態は無効)       | `/` の前後の空白を削除する                                                                                           | なし                                                                                                                                                                                                  |
| `ja-no-space-between-full-width`                  | 修正(初期状態は無効)       | 全角文字どうしの間の半角空白を削除する                                                                               | なし                                                                                                                                                                                                  |
| `ja-space-between-half-and-full-width`            | 修正と指摘(初期状態は無効) | 全角文字と半角英数字の間の空白を、`space` に合わせて削除するか、空白が無い箇所を指摘する                             | `space`("never")、`lintStyledNode`(false)、`allows`([])                                                                                                                                               |
| `ja-space-after-exclamation`                      | 指摘(初期状態は無効)       | 文末の `！` の後に別の文が続くのに、直後が半角空白である                                                             | なし                                                                                                                                                                                                  |
| `ja-space-after-question`                         | 指摘(初期状態は無効)       | 文末の `？` の後に別の文が続くのに、直後が半角空白である                                                             | なし                                                                                                                                                                                                  |
| `ja-space-around-code`                            | 修正と指摘(初期状態は無効) | インラインコードと日本語の文字の間の空白を、`before`・`after` に合わせて削除するか、空白が無い箇所を指摘する         | `before`・`after`(いずれもfalse)                                                                                                                                                                      |
| `ja-space-around-emphasis`                        | 修正と指摘(初期状態は無効) | 強調(`*x*`)と日本語の文字の間の空白を、`ja-space-around-code` と同じく削除するか指摘する                             | `before`・`after`(いずれもfalse)                                                                                                                                                                      |
| `ja-space-around-link`                            | 修正と指摘(初期状態は無効) | リンクと日本語の文字の間の空白を、`ja-space-around-code` と同じく削除するか指摘する                                  | `before`・`after`(いずれもfalse)                                                                                                                                                                      |
| `ja-space-around-strong`                          | 修正と指摘(初期状態は無効) | 太字(`**x**`)と日本語の文字の間の空白を、`ja-space-around-code` と同じく削除するか指摘する                           | `before`・`after`(いずれもfalse)                                                                                                                                                                      |
| `no-mixed-zenkaku-and-hankaku-alphabet`           | 修正(初期状態は無効)       | アルファベットを、`prefer` に合わせて半角か全角に揃える                                                              | `prefer`("半角")                                                                                                                                                                                      |
| `no-kangxi-radicals`                              | 修正              | 康熙部首(U+2F00からU+2FD5)を、同じ形の漢字にする                                                                     | なし                                                                                                                                                                                                  |
| `1.1.1.本文`                                      | 指摘(初期状態は無効)       | 本文で敬体と常体を併用する。文書の全体で数え、少ないほうを指摘する                                                   | なし                                                                                                                                                                                                  |
| `1.1.2.見出し`                                    | 指摘(初期状態は無効)       | 見出しの末尾に `。` を付ける                                                                                         | なし                                                                                                                                                                                                  |
| `1.1.3.箇条書き`                                  | 指摘(初期状態は無効)       | リストの項目で、末尾の `。` の有無か、敬体と常体が揃っていない                                                       | なし                                                                                                                                                                                                  |
| `1.1.5.図表のキャプション`                        | 指摘(初期状態は無効)       | 画像のaltで敬体と常体を併用する                                                                                      | なし                                                                                                                                                                                                  |
| `1.2.1.句点(。)と読点(、)`                        | 指摘(初期状態は無効)       | 和文の句読点に `,` `.` を使う                                                                                        | なし                                                                                                                                                                                                  |
| `1.2.2.ピリオド(.)とカンマ(,)`                    | 指摘(初期状態は無効)       | 全角の `，` `．` を使う                                                                                              | なし                                                                                                                                                                                                  |
| `2.1.2.漢字`                                      | 指摘(初期状態は無効)       | 常用漢字表にない漢字を使う                                                                                           | なし                                                                                                                                                                                                  |
| `2.1.5.カタカナ`                                  | 修正と指摘(初期状態は無効) | 半角カナを全角にする。カタカナ語の表記を辞書で指摘する                                                               | なし                                                                                                                                                                                                  |
| `2.1.6.カタカナの長音`                            | 指摘(初期状態は無効)       | カタカナ語の末尾の長音の表記を辞書で指摘する                                                                         | なし                                                                                                                                                                                                  |
| `2.1.8.算用数字`                                  | 修正(初期状態は無効)       | 全角の数字を半角にする                                                                                               | なし                                                                                                                                                                                                  |
| `2.1.9.アルファベット`                            | 修正(初期状態は無効)       | 全角のアルファベットを半角にする                                                                                     | なし                                                                                                                                                                                                  |
| `2.1.10.算用数字の位取りの表記`                   | 指摘(初期状態は無効)       | 小数点に `,` を使う                                                                                                  | なし                                                                                                                                                                                                  |
| `2.2.1.ひらがなと漢字の使い分け`                  | 指摘(初期状態は無効)       | ひらがなで書く語(`予め` など)を漢字で書く。語は辞書で見る                                                            | なし                                                                                                                                                                                                  |
| `2.2.2.算用数字と漢数字の使い分け`                | 指摘(初期状態は無効)       | 算用数字と漢数字を使い分ける。`arabic-kanji-numbers` と同じパターンで、すべての一致を指摘する                        | なし                                                                                                                                                                                                  |
| `2.2.3.一部の助数詞の表記`                        | 指摘(初期状態は無効)       | 数字に続く `ヶ月` などの `ヶ` を使う。語は辞書で見る                                                                 | なし                                                                                                                                                                                                  |
| `3.1.1.全角文字と半角文字の間`                    | 修正(初期状態は無効)       | 全角文字と半角英数字の間の半角空白を削除する                                                                         | なし                                                                                                                                                                                                  |
| `3.1.2.全角文字どうし`                            | 修正(初期状態は無効)       | 全角文字どうしの間の半角空白を削除する                                                                               | なし                                                                                                                                                                                                  |
| `3.2.カタカナ語間のスペースの有無`                | 指摘(初期状態は無効)       | カタカナ語の間を全角空白で区切る                                                                                     | なし                                                                                                                                                                                                  |
| `3.3.かっこ類と隣接する文字の間のスペースの有無`  | 修正と指摘(初期状態は無効) | 括弧の外側と内側の空白を削除する。`requireOutsideHalfParentheses` なら、半角の丸括弧の外側に空白が無い箇所を指摘する | `allowOutsideHalfParentheses`(true)、`requireOutsideHalfParentheses`(false)                                                                                                                           |
| `4.1.1.句点(。)`                                  | 指摘(初期状態は無効)       | 閉じ括弧の前に `。` を付ける                                                                                         | なし                                                                                                                                                                                                  |
| `4.1.3.ピリオド(.)、カンマ(,)`                    | 指摘(初期状態は無効)       | 和文の句点に `.` を使う                                                                                              | なし                                                                                                                                                                                                  |
| `4.2.1.感嘆符(！)`                                | 指摘(初期状態は無効)       | 和文に半角の `!` を使うか、文末の `！` の後に半角空白を続ける                                                        | なし                                                                                                                                                                                                  |
| `4.2.2.疑問符(？)`                                | 指摘(初期状態は無効)       | 和文に半角の `?` を使うか、文末の `？` の後に半角空白を続ける                                                        | なし                                                                                                                                                                                                  |
| `4.2.4.中黒(・)`                                  | 修正(初期状態は無効)       | 半角の中黒 `･` を全角の `・` にする                                                                                  | なし                                                                                                                                                                                                  |
| `4.2.5.波線(〜)`                                  | 指摘(初期状態は無効)       | 数値の範囲に `~` を使う                                                                                              | なし                                                                                                                                                                                                  |
| `4.2.6.ハイフン(-)`                               | 指摘(初期状態は無効)       | 和文にハイフン `-` を使う                                                                                            | なし                                                                                                                                                                                                  |
| `4.2.7.コロン(：)`                                | 指摘(初期状態は無効)       | 和文に半角のコロン `:` を使う                                                                                        | なし                                                                                                                                                                                                  |
| `4.2.8.セミコロン(;)`                             | 指摘(初期状態は無効)       | 和文にセミコロン `;` を使う                                                                                          | なし                                                                                                                                                                                                  |
| `4.2.9.ダッシュ(-)`                               | 指摘(初期状態は無効)       | 和文にダッシュ(U+2012からU+2015)を使う                                                                               | なし                                                                                                                                                                                                  |
| `4.3.1.丸かっこ（）`                              | 指摘(初期状態は無効)       | 和文に半角の丸括弧 `(` `)` を使う                                                                                    | なし                                                                                                                                                                                                  |
| `4.3.2.大かっこ［］`                              | 指摘(初期状態は無効)       | 和文に半角の大括弧 `[` `]` を使う                                                                                    | なし                                                                                                                                                                                                  |
| `4.3.3.かぎかっこ「」`                            | 指摘(初期状態は無効)       | 段落の中で `「` `」` が対になっていない                                                                              | なし                                                                                                                                                                                                  |
| `4.3.4.二重かぎかっこ『』`                        | 指摘(初期状態は無効)       | 段落の中で `『` `』` が対になっていない                                                                              | なし                                                                                                                                                                                                  |
| `4.3.5.二重引用符`                                | 指摘(初期状態は無効)       | 段落の中の `"` の数が奇数である                                                                                      | なし                                                                                                                                                                                                  |
| `4.3.6.中かっこ{ }`                               | 指摘(初期状態は無効)       | 段落の中で `{` `}` が対になっていない                                                                                | なし                                                                                                                                                                                                  |
| `4.3.7.山かっこ<>`                                | 指摘(初期状態は無効)       | 段落の中で `<` `>` が対になっていない                                                                                | なし                                                                                                                                                                                                  |
| `4.3.8.一重引用符`                                | なし(初期状態は無効)       | 何も指摘しない。textlintのpresetのキーを書けるようにIDだけを持つ                                                     | なし                                                                                                                                                                                                  |
| `ja-hiragana-hojodoushi`                          | 指摘(初期状態は無効)       | 補助動詞(`お願い致します` の `致し` など)を漢字で書く。語は品詞と読みで見分ける                                      | `rulePath`(なし)                                                                                                                                                                                      |
| `ja-hiragana-keishikimeishi`                      | 指摘(初期状態は無効)       | 形式名詞(`見た事がある` の `事` など)を漢字で書く。語は品詞と前の語で見分ける                                        | なし                                                                                                                                                                                                  |
| `ja-keishikimeishi`                               | 指摘(初期状態は無効)       | 形式名詞を漢字で書く。辞書と判定は形式名詞の別のルールと同じで、`ほう`・`うえ` の語をオプションで外せる              | `detection_hou_kata`・`detection_ue`(いずれもtrue)                                                                                                                                                    |
| `ja-hiragana-fukushi`                             | 指摘(初期状態は無効)       | 副詞(`既に`・`却って` など)を漢字で書く。語は品詞と読みで見分ける                                                    | `rulePath`(なし)                                                                                                                                                                                      |
| `ja-hiragana-daimeishi`                           | 指摘(初期状態は無効)       | 代名詞(`彼処`・`何処` など)を漢字で書く。語は品詞と読みで見分ける                                                    | なし                                                                                                                                                                                                  |
| `@textlint-ja/no-insert-dropping-sa`              | 指摘(初期状態は無効)       | さ入れ言葉(`辛さそう`)かさ抜き言葉(`良そう`)を使う                                                                   | なし                                                                                                                                                                                                  |
| `@textlint-ja/no-synonyms`                        | 指摘(初期状態は無効)       | 文書の中で、同義語の別の表記(`サーバ` と `サーバー` など)を使い分けずに混ぜる                                        | `allows`・`preferWords`(いずれも[])、`allowAlphabet`・`allowNumber`・`allowLexeme`(いずれもtrue)                                                                                                      |
| `no-todo`                                         | 指摘(初期状態は無効)       | `TODO:` か、リスト項目の未完了のタスクの記号 `[ ]` が残っている                                                      | なし                                                                                                                                                                                                  |
| `date-weekday-mismatch`                           | 指摘              | 日付(`2024年4月23日`・`2024-04-23`・`April 23, 2024` など)の直後の括弧の中の曜日が、日付と食い違う                   | `lang`(なし)、`useCurrentYearIfMissing`(false)、`currentYear`(実行した時点の年)                                                                                                                       |
| `no-dead-link`                                    | 指摘(初期状態は無効)       | リンク先のファイルが無いか、URLが届かないかリダイレクトする。外部のURLは `jafix check` だけが確かめる                | `checkRelative`(true)、`ignore`・`preferGET`(いずれも[])、`retry`(3)、`concurrency`(8)、`maxRetryTime`・`maxRetryAfterTime`(いずれも10)など                                                           |
| `terminology`                                     | 修正と指摘(初期状態は無効) | 英語の技術語・ブランド・略語の表記が辞書と違う。利用者の `terms` の項目の箇所は直し、組み込みの辞書の箇所は指摘する  | `terms`([])、`skip`(["BlockQuote"])、`defaultTerms`(true)、`exclude`([])                                                                                                                              |
| `spelling`                                        | 指摘(初期状態は無効)       | 英単語がen_USのhunspellの辞書に無い。辞書の候補を文面に示す                                                          | `language`("en")、`skipPatterns`([])、`wordDefinitionRegexp`(`/\b[\w']+\b/g`)、`suggestCorrections`(true)                                                                                             |
| `common-misspellings`                             | 指摘(初期状態は無効)       | 英語のよくある綴りの誤り(Wikipediaの一覧の4,310件)を使う。正しい語を文面に示す                                       | `ignore`([])                                                                                                                                                                                          |
| `write-good`                                      | 指摘(初期状態は無効)       | 英語の曖昧な語・受動態・冗長な句・決まり文句などを使う                                                               | `weasel`・`illusion`・`so`・`thereIs`・`passive`・`adverb`・`tooWordy`・`cliches`(いずれもtrue)、`eprime`(false)、`whitelist`([])                                                                     |

オプションの意味はtextlintのルールと同じです。`sentence-length` の `countBy` は、長さをUTF-16のコードユニットで数える `"codeunits"` か、文字で数える `"codepoints"` です。`sentence-length` の `skipPatterns`、`no-exclamation-question-mark` と `ja-unnatural-alphabet` の `allow` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書きます。`max-kanji-continuous-len` の `allow` の要素は、漢字の連続の全体と一致する文字列で、`no-invalid-control-character` の `allow` の要素は、1文字の文字列です。

形態素解析を使う11ルールのオプションは、次のとおりです。

- `max-ten` の `max` は0以上の整数です。`touten` と `kuten` は空でない文字列で、`kuten` は読点の数を0に戻す記号を決めるだけです。文の区切り方は変えません
- `no-doubled-joshi` の `min_interval` は1以上の整数です。`allow` の要素は、指摘しない助詞の文字列です。`separatorCharacters` は数えるトークンを選ぶときだけ使い、文の区切り方は変えません
- `no-mix-dearu-desumasu` の `preferInHeader`・`preferInBody`・`preferInList` は、`""`(多いほうに合わせる)・`"ですます"`・`"である"` のどれかです
- `ja-no-successive-word` の `allow` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書き、2つ目の語に当たれば指摘しません。品詞が記号のトークンの連続は、句点、読点、括弧開、括弧閉を指摘します。踊り字(`々`・`〻`・`ゝ`・`ゞ`・`ヽ`・`ヾ`)の連続も指摘し、伏せ字や罫線の記号(`○○`・`──`・`△△`・`……`)は指摘しません
- `ja-no-redundant-expression` の `allowNodeTypes` の要素は、`BlockQuote`・`ListItem`・`Link`・`LinkReference`・`Image`・`Emphasis`・`Strong`・`Delete`・`Code`・`ReferenceDef` のどれかです。`BlockQuote` と `ListItem` は、引用とリスト項目の中の段落を対象から外します。`Link` から `Delete` までは、一致の先頭がその要素の中にあれば指摘しません。`Code` と `ReferenceDef` は書けますが、何も変えません
- `ja-no-redundant-expression` の `dictOptions` は、キーが `dict1` から `dict6` の表です。値の表には、`disabled`(真偽値)と `allows`(パターンの配列)を書けます。`allows` を書くと、その項目の既定の `allows` を置き換えます

AIらしい書き方を指摘する7ルールのオプションは、次のとおりです。

- `no-ai-list-formatting`・`no-ai-hype-expressions`・`no-ai-emphasis-patterns`・`no-ai-colon-continuation`・`ai-tech-writing-guideline` の `allows` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書きます。ルールが見る要素の文字列のどこかに当たれば、その要素からの指摘をすべて出しません。要素は、`no-ai-list-formatting` がリスト項目(入れ子の項目を含む)、`no-ai-hype-expressions` が本文の範囲、`no-ai-emphasis-patterns` が段落と見出し(リスト項目の中の段落では、その段落を含む最も内側のリスト項目)、`no-ai-colon-continuation` が段落、`ai-tech-writing-guideline` が段落の文字列です
- `disable` で始まるオプションは、`true` にすると、その型かカテゴリの指摘を止めます。`no-ai-hype-expressions` の `disabledPredictivePatterns` は、textlintの名前のとおり `disabled` で始まります。`ai-tech-writing-guideline` の5つのカテゴリは、`disableRedundancyGuidance` が簡潔性、`disableVoiceGuidance` が明確性、`disableClarityGuidance` が具体性、`disableConsistencyGuidance` が一貫性、`disableStructureGuidance` が構造化です
- `ai-tech-writing-guideline` の `enableDocumentAnalysis` を `true` にすると、このルールが文書の中で1件以上指摘したときに、文書の先頭(1行1列)へ、指摘の件数とカテゴリ別の内訳を示す指摘を1件足します。この指摘は箇所を持たず、hookでは1行目が対象行のときだけ出るので、textlintと違って `false` を既定値にしています
- `no-ai-words` の `allows` の要素はパターンで、一致した範囲の元の文字列に当たれば、その一致を指摘しません。`dictionaryPath` は、組み込みの54件の辞書に足す利用者の辞書のJSONファイルのパスで、空でない文字列です。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。`dictionaryMode` は、組み込みの辞書と利用者の辞書の両方を使う `"append"` か、利用者の辞書だけを使う `"override"` です
- `no-short-topic-comma` の `maxLength` は1以上の整数です。文頭から読点の手前までの文字数がこれ以下なら指摘します

利用者の辞書は、textlintの `textlint-rule-preset-ai-words-ja` と同じ形のJSONです。

```json
{
  "entries": [
    { "message": "「再考」は言い換える", "tokens": [{ "pos": "名詞", "basic_form": "再考" }] }
  ]
}
```

`entries` の各項目は、指摘の文面の `message` (空でない文字列)と、期待するトークンの並びの `tokens` (空でない配列)を持ちます。項目のほかのキーは読みません。`tokens` の要素は、トークンの項目の名前をキーにした表で、値は文字列か文字列の配列(どれかに一致)です。キーには `surface_form`・`pos`・`pos_detail_1`・`pos_detail_2`・`pos_detail_3`・`conjugated_type`・`conjugated_form`・`basic_form`・`reading`・`pronunciation` を書けます。`_` で始まるキーは一致を調べるときに使わず、`_skippable` (真偽値)が `true` のトークンは、一致しなければ飛ばして次のトークンを当てます。
