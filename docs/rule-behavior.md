# ルールの判定とtextlintとの違い

## 修正ルール {#fixes}

修正ルールの対象はMarkdownの本文です。`jafix fix` とhookは当てはまる箇所を書き換え、`jafix check` は位置を表示します。

`space-between-ja-and-alnum` と `space-between-ja-and-paren` の日本語の文字は、漢字・ひらがな・カタカナと長音符 `ー` です。句読点(`。` `、`)は日本語の文字に含めないので、`です。 Rust` の空白は残ります。空白は半角空白と全角空白で、続けて並んだものはまとめて削除します。textlintから移したルールの日本語の文字は、ルールごとにtextlintと同じ範囲です(「[空白と字種の13ルール](./rule-options-style.md#spacing)」「[JTFスタイルガイドの37ルール](./rule-options-style.md#jtf-style)」)。

`no-nfd` は、結合文字の濁点・半濁点や単独の `゛` `゜` を前の文字と合成して、1文字にします。合成して1文字にならない組み合わせ(`あ` と濁点など)は、直さずに指摘します。`no-invalid-control-character` が削除するのは、タブ・改行・復帰を除く制御文字と、U+202AからU+202Eの方向制御文字です。`no-nfd` は引用・強調・リンクの中の文字列を見ません。`no-hankaku-kana` は、段落の直下の文字列だけを直します。表のセル・強調・太字・リンク・引用・見出しの中の半角カナは、直さず指摘もしません。

本文は、段落・リスト・見出し・表のセル・強調・取り消し線・リンクの文字列・引用・脚注の本文と、インラインのHTMLのタグに挟まれた文字列です。コードブロック、インラインコード、画像、URL、front matter、HTMLのタグとHTMLブロックは直しません。`space-between-ja-and-alnum`・`space-between-ja-and-paren` と、本文の範囲に当てる13ルールの修正は、インラインコード・強調・リンク・HTMLのタグとの境目の空白(`` `code` の `` や `**強調** の`)を残します。インラインコード・リンク・太字・強調との境目の空白を削除するのは、`ja-space-around-code`・`ja-space-around-link`・`ja-space-around-strong`・`ja-space-around-emphasis` を有効にしたときだけです。HTMLのタグとの境目の空白は、どのルールも削除しません。

参照形式のリンクのうち、定義を持つ省略形(`[設定 API]`)とcollapsed形(`[設定 API][]`)の文字列は、直さず指摘もしません。この文字列は定義のラベルを兼ねるので、書き換えると定義との対応が切れるためです。full形(`[設定 API][api]`)の文字列は、他の本文と同じく直します。

見出しの本文では、アンカーが変わる修正ルール(空白を削除する2つ、`no-nfd`、`no-zero-width-spaces`、`no-invalid-control-character`、空白と字種の13ルールの修正、`yomiyasu-bold-not-rendered`)に当たる箇所を直さず、指摘にします(「[指摘ルール](#findings)」)。見出しの文字を変えると自動で付くアンカーが変わり、見出しへのリンクが切れるためです。たとえば `## API の設計` のアンカーは `api-の設計` で、空白を消すと `apiの設計` になります。全角括弧は置き換えてもアンカーが変わらないので、見出しでも直します。JTFスタイルガイドの37ルールの修正ルールは、段落の直下の文字列だけに当たるので、見出しの中の箇所はありません。

組み込みの修正ルールの箇所どうしが重なるときは、1件だけを残して直し、`jafix check` もその1件だけを出します。先に始まる箇所を残し、同じ位置で始まるなら長い箇所を、範囲も同じなら「[組み込みのルール](./rule-options.md)」の表で前にあるルールの箇所を残します。たとえば `preset-ja-spacing = true` では、`日本語 Rust と語 （補足） です` の `Rust` の前後の空白が `space-between-ja-and-alnum` の箇所、`（` の前と `）` の後の空白が `space-between-ja-and-paren` の箇所になり、`ja-space-between-half-and-full-width` と `ja-no-space-around-parentheses` の箇所は出ません。各ルールの判定はそれぞれのままなので、jafix独自のルールが当たらない空白には、移したルールの箇所が出ます。`space = ["punctuation"]` の `ja-space-between-half-and-full-width` が当たる `です。 Rust` の空白がその例です。見出しの中で指摘にする箇所も、重なりを解いてから指摘にします。JTFスタイルガイドの37ルールは表の最後にあるので、ほかの修正ルールと同じ範囲に当たれば、ほかのルールの箇所が残ります(「[JTFスタイルガイドの37ルール](./rule-options-style.md#jtf-style)」)。

`jafix fix` とhookは、組み込みの修正ルールを、対象行の内容が変わらなくなるまで繰り返し当てます。ある修正ルールの結果に別の修正ルールが当たる箇所も、1回の実行で直ります。たとえば `no-mixed-zenkaku-and-hankaku-alphabet` が `日本語 Ｒｕｓｔ` を `日本語 Rust` にすると、その空白を `space-between-ja-and-alnum` が削除して、`日本語Rust` になります。設定を書かない場合も、この繰り返しで修正の結果の変わる組があります。`日本語 Rust` の空白の後にゼロ幅スペースがある箇所は、ゼロ幅スペースを削除する `no-zero-width-spaces` の後に、空白を削除する `space-between-ja-and-alnum` も当たるので、1回で `日本語Rust` になります。`か` と結合文字の濁点の後に空白と英字が続く箇所も、`no-nfd` が濁点を合成した後の空白まで1回で削除します。JTFスタイルガイドの37ルールの修正ルールも、この繰り返しに入ります。`"2.1.9.アルファベット" = true` の設定では、`2.1.9` が `日本語 ＡＢＣ です` の英字を半角にした後の空白まで、1回で削除されて `日本語ABCです` になります。`jafix check` が出すのは、元の内容に当たる箇所だけで、繰り返しの2回目以降に当たる箇所は出しません。

## 指摘ルール {#findings}

指摘ルールは、ファイルを直さずに指摘だけを出すルールです。組み込みの指摘ルール(`replace` の無い `@textlint-rule/pattern` の要素を含む)と、直さない修正ルールの箇所の2種類があります。直さない箇所は、見出しの中の修正ルールの箇所と、見出しの中や改行を含む利用者の置き換えの箇所です(「[修正の順と直さない箇所](./replacements.md#application)」)。`@textlint-rule/pattern` は、`allowNodeTypes` に書いた型の中を除き、引用・強調・見出しの中の本文にも当たります。見出しの中の指摘は、修正ルールのIDで出し、見出しへのリンクも直すことを文面で伝えます。

組み込みの指摘ルールは、ルールごとに当てる単位が違います。

- 本文の範囲ごとに当てるルール: `max-kanji-continuous-len`・`arabic-kanji-numbers`・`no-exclamation-question-mark`・`ja-unnatural-alphabet`・`no-double-negative-ja`・`no-dropping-the-ra`・`ja-no-weak-phrase`・`ja-no-successive-word`・`ja-no-abusage`・`no-ai-hype-expressions`・`no-ai-words`・`no-short-topic-comma`・`ja-nakaguro-or-halfwidth-space-between-katakana`・`ja-space-after-exclamation`・`ja-space-after-question`・空白を求める側の `ja-space-between-half-and-full-width`・ひらがな系の5ルール・`@textlint-ja/no-insert-dropping-sa`・`no-todo` の `TODO:`・`date-weekday-mismatch`・`@textlint-rule/pattern` です。形態素解析を使うルールは、本文の範囲を1つずつトークンへ分けます。本文の範囲は、インラインコード・強調・リンク・HTMLのタグで区切られるので、境目をまたいでは一致せず、`照**合**` は `照合` に当たりません。長さ0の一致は指摘にしません。組み込みのルールは、引用・強調・リンクの中、段落の直下でない範囲を、ルールごとにtextlintと同じ文脈で対象から外します。`@textlint-rule/pattern` は、`allowNodeTypes` に書いた型の中だけを対象から外します
- インラインコード・リンク・太字・強調の前後に当てるルール: 4つの `ja-space-around-*` の `true` の側です。nodeの直前か直後の文字が日本語の文字で、間に空白が無ければ指摘します。nodeの前か後ろに文字が無い側(文書の先頭か末尾)は見ません
- 段落と文の単位で当てるルール: `sentence-length`・`max-comma`・`ja-no-mixed-period`・`no-unmatched-pair`・`max-ten`・`no-doubled-joshi`・`no-doubled-conjunctive-particle-ga`・`no-doubled-conjunction`・`ja-no-redundant-expression` です。Markdownの解析結果のままの段落を見ます。リスト項目・引用・脚注の定義の中の段落も見ますが、`ja-no-mixed-period` はこの3つの中の段落を対象にせず、`sentence-length` は引用の中の段落と、子がリンク1つだけの段落を対象にしません。段落の文字列には、本文のほかにインラインコードの中身と画像のaltも入ります。文は、`。` `.` `?` `!` などで区切り、括弧と引用符が開いている間と、`Mr.` のような英語の略語の `.` では区切りません。ハード改行(行末の2つの空白か `\`)では、次の行が列挙の記号で始まる場合だけ、括弧が開いていても文を区切ります。記号は `– `・`— `・`• `・`・` とMarkdownの箇条書きの記号、数字に `.`・`．`・`)`・`、` を続けた番号、括弧で囲んだ数字か英字です。小数点と数字の続く番号は除きます。`api -> micro` のように、英数字の名前と空白を挟んだ矢印(`->`・`=>`・`→`)、空白の無い値だけからなる対応表の行でも区切ります。`**項目名**:` にインラインコードの値だけを続けたラベル行の末尾でも区切ります。コロンで終わる紹介文の次がURLだけの行である場合も、そこで区切ります。記号やラベルの無い行は、文の途中とみなします。独立した項目にも読める場合は、長い文の見逃しを避けるため、同じ扱いとします。ただし、`no-unmatched-pair` はハード改行で文を区切りません。ハード改行は書き手が行を分けただけなので、括弧と引用符はその行をまたいで閉じてよいからです。`sentence-length` は、継続行の行頭の空白とタブを長さに数えません。形態素解析を使うルールは、引用の中の段落を対象にしません(`ja-no-redundant-expression` は `allowNodeTypes` で決まります)。また、インラインコードを中身と同じ文字数の `ー` に置き換えてから文をトークンに分けるので、コードの中身を判定に入れません
- リスト項目・見出し・段落の元の文字列に当てるルール: `no-ai-list-formatting` はリスト項目ごとに、項目の先頭の太字の型と、項目の範囲にある段落(入れ子の項目の段落を含む)の最初の絵文字を見ます。`no-ai-emphasis-patterns` は段落と見出しごとに見ます。どちらも、インラインコードとHTMLのタグの中で始まるか終わる一致を捨てるので、コードの中の `**` や絵文字には当たりません。リスト項目の中のコードブロックも見ません
- リスト項目の直下の段落に当てるルール: `no-todo` のタスクです。項目の先頭のタスクの記号と、項目の直下の段落の文字列を見ます。インラインコード・リンク・強調の中と、入れ子の項目は見ません
- リンクの宛先に当てるルール: `no-dead-link` です。インラインのリンク・自動リンク・裸のURL・参照リンクの定義の宛先を、見出し・表のセル・リスト項目・脚注の中を含めて見ます
- 段落の全体の文字列に当てるルール: `ai-tech-writing-guideline` です。リスト項目・引用・脚注の定義の中の段落も見ます。段落の文字列は、段落の単位のルールと同じ作り方で、インラインコードだけを中身と同じ文字数の半角空白に置き換えます。コードを挟んだ語はつながりません
- 文書の直下の段落と、その次のブロックに当てるルール: `no-ai-colon-continuation` と、`ai-tech-writing-guideline` の構造化の一部です。リスト項目・引用・脚注の定義の中の段落は見ません。`no-ai-colon-continuation` は、次のブロックがコードブロック・リスト・引用・表の段落を、`ai-tech-writing-guideline` は、次のブロックがリストの段落を見ます
- JTFスタイルガイドの37ルールの指摘ルール: 段落の直下の文字列、見出し、リスト、段落、文書の全体のどれかに当てます。辞書の4ルールは、`prh` と同じく対象行と重なる本文の範囲だけに当てます。ルールごとの単位は「[JTFスタイルガイドの37ルール](./rule-options-style.md#jtf-style)」にあります
- 見出しに当てるルール: `1.1.2.見出し` です。引用の外の見出しの末尾を見ます
- リストごとに当てるルール: `1.1.3.箇条書き` です。リストの直下の項目を数えてから、指摘する項目を決めます。hookでは、リストの全体を数えたうえで、対象行にある指摘だけを返します
- 段落ごとに記号の対を数えるルール: `4.3.3`〜`4.3.7` です。段落の中の本文の記号を数えてから、対にならない記号を決めます。段落と文の単位のルールと違い、インラインコードの中身と画像のaltを数えません
- 文書の全体で当てるルール: `no-mix-dearu-desumasu`、`ai-tech-writing-guideline` の件数の要約、`1.1.1.本文`、`1.1.5.図表のキャプション`、`@textlint-ja/no-synonyms` です。`@textlint-ja/no-synonyms` は、文書の全体で同義語の見出しを数えてから、指摘する箇所を決めます。`no-mix-dearu-desumasu` は、引用の外の見出し・箇条書き(リスト項目の中の段落)・本文(それ以外の段落)のそれぞれで、「である」と「ですます」を文書の全体で数えてから、指摘する箇所を決めます。hookでは、全体を数えたうえで、対象行にある指摘だけを返します

## textlintとの違い {#textlint}

形態素解析を使わない12ルールは、同じ入力に対して、textlint 15.8.0のpreset 12.0.2と同じ箇所を指摘します。textlintと違うのは次の点です。

- 本文ではない箇所を見ません。本文の範囲ごとに当てるルールは、裸のURLと自動リンクの文字列、定義を持つ省略形・collapsed形の参照リンクの文字列、画像、コード、HTMLのタグを見ません。textlintは、`no-zero-width-spaces`・`ja-unnatural-alphabet`・`no-invalid-control-character` でURLと参照リンクの文字列も見て、`no-invalid-control-character` では画像の原文も見ます。段落と文の単位で当てるルールは、textlintと同じく、インラインコードの中身と画像のaltも数えます
- 位置を直しました。textlintが誤った位置を出す3か所を、正しい位置にします。`sentence-length` は文の先頭、`max-comma` はその文の最後の `,`、`ja-no-mixed-period` は末尾の文字(末尾が空白なら空白の先頭)です
- 列は文字で数えます。textlintはUTF-16のコードユニットで数えます。長さの上限(`sentence-length`、`max-kanji-continuous-len`)は、textlintと同じくUTF-16のコードユニットで数えます
- `arabic-kanji-numbers` は、textlintが例外で全体を止める入力(`十十回` など)でも、止まらずに指摘します。textlintが文面に入れる変換後の文字列は入れず、「算用数字で書く」か「漢数字で書く」の後に、一致した文字列を続けます
- `no-nfd` は、合成できない組み合わせを直さずに指摘します。textlintは、文字列を変えないfixerを返します
- 見出しの中では、空白を削除する2つ、`no-nfd`、`no-zero-width-spaces`、`no-invalid-control-character` の箇所を直さず、指摘にします。アンカーが変わるためです
- `ja-no-mixed-period` と `arabic-kanji-numbers` は、textlintと違って自動で直さず、指摘だけを出します
- `exclusionPatterns`・`forceAppendPeriod`・`checkFootnote`・`checkCode`・`checkImage` のオプションは使えません
- `max-comma` と `max-kanji-continuous-len` の `max` に0は書けません。textlintは0をルール自身の既定値(4と5)に読み替えるので、同じ設定でも結果が変わります
- 文は、ハード改行(行末の2つの空白か `\`)の次の行が列挙の記号で始まる場合と、ラベル行の末尾で区切ります。`– 項目A` と `– 項目B` などを1文に数えません。記号の条件は、上の段落と文の単位の説明のとおりです。記号の無い行は文の継続として扱うので、折り返した長い文も `sentence-length` で指摘します。textlintはハード改行で文を区切りません。文の単位で当てるほかのルール(`max-comma` と、形態素解析を使う文の単位のルール)も、同じ区切りを使います。`no-unmatched-pair` は、textlintと同じくハード改行で文を区切らないので、ハード改行をまたいで閉じた括弧と引用符を指摘しません
- `sentence-length` は、リスト項目などの継続行の行頭の空白とタブを、文の長さに数えません。CommonMarkでは、この空白は段落の内容に入りません。textlintは数えるので、深く字下げした継続行のある文を長すぎると指摘します
- 指摘の文面は、textlintの文面ではなく、jafixの1行の日本語です

形態素解析を使う11ルールは、判定の条件(どのトークンの並びを指摘するか、例外、辞書)をtextlintから写していますが、textlintと同じ箇所を指摘するとは限りません。上の点のうち、列の数え方、パターン、文面は11ルールにも当てはまります。ほかに次の点が違います。

- トークンは、kuromojiではなくlinderaとIPADICで分けます。句読点の直後の語などで品詞がkuromojiと変わることがあり、その文では指摘の有無が変わります
- 位置は、指摘するトークンの元のソースでの位置です。textlintは、絵文字などの後ろ、同じ文字列の子が複数ある文、`no-doubled-conjunctive-particle-ga` の2文目以降などで、位置がずれます
- トークンの並びを当てる途中の状態を、本文の範囲・文・段落・ファイルをまたいで持ち越しません。textlintは、インラインコードや段落をまたいだ並びも指摘します
- 並びは、トークン列のすべての位置から当てます。一致の途中で外れたトークンも次の開始位置として試すので、textlintが指摘しない `ないないことはない` の `ないことはない` も指摘します
- 段落と文の単位のルールは、文から作った文字列を解析します。インラインコードの中身、リンクの宛先、リンクや強調の記号、HTMLのタグは判定に入りません。段落の直下の文字列は元のソースのまま解析するので、エスケープと文字参照は記号として残ります
- 文の区切り方は、ほかの組み込みのルールと同じです。textlintの `max-ten` と `no-doubled-joshi` はオプションで文の区切り文字を変えますが、jafixの `kuten` と `separatorCharacters` は文の区切り方を変えません
- `no-mix-dearu-desumasu` は、引用の中の文を数えず、入れ子のリスト項目の段落も1回ずつ数えます。textlintはリスト項目の原文を丸ごと解析するので、入れ子の項目を二重に数えます
- `no-mix-dearu-desumasu` は、文に区切ってから文末を見るので、`．` で終わる文の文末も数えます。textlintの `analyze-desumasu-dearu` 5.0.2は、文末を `。` `!` `?` `！` `？` の前でだけ判定するので、`，` `．` で書いた文書の文体の混在を見逃します
- `ja-no-successive-word` は、品詞が記号のトークンの連続を、句点、読点、括弧開、括弧閉のほかは指摘しません。踊り字の連続はトークンの境界によらず指摘します。`「「`・`」」`・`時々々々` の打ち間違いを見逃さないためです。伏せ字の `○○`、2倍のダッシュ `──`、2倍の三点リーダー `……` は正しい書き方だからです。textlintは、オプションを書かなければ指摘します
- `no-doubled-conjunctive-particle-ga` の `separatorChars` は使えません。textlintのREADMEに無いオプションです
- `ja-no-abusage` は、`prh:disable` のコメントを扱いません
- `ja-no-abusage` と `ja-no-redundant-expression` は、textlintと違って自動で直さず、指摘だけを出します

AIらしい書き方を指摘する7ルールも、判定の条件(何を指摘するか、例外、語・絵文字・正規表現・辞書)を `@textlint-ja/textlint-rule-preset-ai-writing` 1.7.0と `textlint-rule-preset-ai-words-ja` 1.2.1から写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方、パターン、文面は7ルールにも当てはまります。形態素解析を使う3つ(`no-ai-colon-continuation`・`no-ai-words`・`no-short-topic-comma`)のトークンの分け方と位置も、11ルールと同じです。ほかに次の点が違います。

- インラインコードの中身とHTMLのタグを判定に入れません。`no-ai-list-formatting` と `no-ai-emphasis-patterns` は、インラインコードの中の絵文字や `**` に当てません。太字の中にインラインコードがあっても、太字には当てます。`ai-tech-writing-guideline` は、インラインコードを空にせず、同じ文字数の半角空白に置き換えてから当てるので、コードを挟んだ語はつながりません
- `no-ai-list-formatting` と `no-ai-emphasis-patterns` は、リスト項目の中の段落だけを見ます。textlintはリスト項目の原文の全体を見るので、項目の中のコードブロックやHTMLのブロックにも当てます
- `no-ai-colon-continuation` は、コロンの前の空白を除いてから最後のトークンを見ます。textlintは除かないので、`使用方法 :` を空白で終わる文として指摘します
- `no-ai-words` は、語の並びを当てる途中の状態を、本文の範囲をまたいで持ち越しません。並びは、すべての位置から当てます。textlintは、段落の境目の `腑に` と `落ちる` のように、本文の範囲をまたいだ並びも指摘します
- `no-ai-words` の利用者の辞書では、jafixのトークンに無い項目(`word_id`・`word_type`・`word_position`)と知らない項目の名前を、設定の不正にします。textlintでは、その項目を持つトークンが当たらなくなるだけです
- `no-short-topic-comma` は、`true` を書けば既定のオプションで有効になります。文頭から読点の手前までの長さは、UTF-16のコードユニットではなく文字で数えます
- `ai-tech-writing-guideline` の `enableDocumentAnalysis` の既定値は `false` です。件数の要約の文面は、件数とカテゴリ別の内訳だけの1行です。textlintの `severity` のオプションは使えません
- `no-ai-emphasis-patterns` は、見出しの中の太字を自動で直さず、指摘だけを出します

`prh` と `@textlint-rule/pattern` も、判定の条件(辞書の形式、一致の条件、`replace` の展開)を `textlint-rule-prh` 6.1.1・`prh` 6.1.0・`@textlint-rule/textlint-rule-pattern` 2.0.2・`@textlint/regexp-string-matcher` 2.0.2から写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方と文面は2つのルールにも当てはまります。ほかに次の点が違います。

- `prh` の `/source/flags` で、`s` と `u` のフラグを読みます。prh 6.1.0は `g`・`i`・`m`・`y` だけを読み、`/a/s` を文字列そのものとして扱います
- `prh` の `expected` だけのルールは、英数字以外の正規表現の記号をエスケープします。textlintでは `expected: C++` の辞書が読み込みで失敗します。そのため、記号を含む `expected` だけのルールは、`ignoreRules` の `pattern` にprhの `--rules-yaml` の出力を写しても外れません。`ignoreRules` の `expected` で外します
- `prh` の `options.wordBoundary` は、正規表現の全体を `\b` で挟みます。prhは括弧で囲まずにつなぐので、`/a|b/` の `\b` が片方ずつにしか掛かりません
- `prh` の箇所の重なりは、残した箇所と比べて解きます。prhは1つ前の箇所(捨てたものを含む)と比べるので、重なったまま残る箇所があります。`$1` を展開した結果が一致した文字列と同じ箇所は、他のルールの重なる箇所を捨てさせません
- `prh` の `prh:disable` のプラグマを扱いません。`version` の食い違いは不正にしません。`imports` の絶対パスはそのまま使い、`ruleContents` の中の `imports` は設定ファイルのあるディレクトリから解決します。`imports` の循環は設定の不正にします
- `prh` の `checkCodeComment` と `debug`、`@textlint-rule/pattern` の `forceCode` は使えません
- `@textlint-rule/pattern` の `allowNodeTypes` は、当たった要素の、そのnodeの中の箇所だけを除きます。textlintは、そのnodeの以降の箇所と以降の要素も調べません
- `@textlint-rule/pattern` の `replace = ""` は、一致した文字列を消す修正にします。textlintは指摘だけを出します
- `@textlint-rule/pattern` の `patterns` が空なら、設定の不正にします。textlintは文書の先頭に指摘を1件出します。`y` フラグも、先頭から続く一致だけになるので不正にします
- 利用者の置き換えの重なりは、元の内容に対して1回だけ解きます。textlintの `--fix` は、修正を持つルールを1つずつ当てます。ルールを1つ当てるごとに、直した文書を解析し直します。そのため、`@textlint-rule/pattern` の要素どうしが重なると、textlintは後ろで終わる箇所を、jafixは先に始まる箇所を残します。`prh` と `@textlint-rule/pattern` が重なると、textlintは片方で直した後の文書にもう片方を当てます。`jafix check` は、重なりを解いた後の箇所だけを出します。textlintの `@textlint-rule/pattern` は、重なる `replace` 付きの一致もすべて指摘します
- 裸のURL・自動リンク・定義を持つ省略形とcollapsed形の参照リンクの文字列を、`prh` と `@textlint-rule/pattern` は見ません。`prh` は `checkLink = true` のときも見ません。textlintでは、これらも `Str` なので、`@textlint-rule/pattern` は常に調べます。textlint-rule-prhは、参照リンクの文字列を常に、URLの文字列を `checkLink = true` のときに調べます
- 長さ0の一致は箇所にしません
- 見出しの中の箇所と、改行を含む箇所は、直さず指摘だけを出します
- 組み込みの修正ルールと逆の置き換えと、辞書で語を別の書き方にするよう求める組み込みの指摘ルールと逆の置き換えは、固定の部分だけで判定できる範囲で設定の不正にします。捕捉参照の端を文書の先頭や末尾とはみなさず、参照の内容で変わる指摘や空白の修正は判定から外します。textlintは、どちらの組も読み込みます
- 一致の周りがすでに置き換え後の文字列になっている箇所は、直さず、指摘もしません(「[修正の順と直さない箇所](./replacements.md#application)」)。textlintは直すので、`サーバ` を `サーバー` にする辞書では、すでに書いた `サーバー` が直すたびに `サーバーー`、`サーバーーー` と伸びます
- 位置は元のソースでの位置で、列は文字で数えます

空白と字種の13ルールも、判定の条件を `textlint-rule-preset-ja-spacing` 3.0.4・`textlint-rule-no-mixed-zenkaku-and-hankaku-alphabet` 1.0.1・`textlint-rule-no-kangxi-radicals` 0.2.2から写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方、パターン、文面は13ルールにも当てはまります。ほかに次の点が違います。

- 当たる箇所をすべて指摘します。textlintは一致を重ねずに探すので、`ja-no-space-between-full-width` の `日 本 語`、`ja-nakaguro-or-halfwidth-space-between-katakana` の `ア　イ　ウ`、`ja-space-after-exclamation` の `あ！ ！ これ` で、2件のうち1件だけを指摘します
- `ja-no-space-around-parentheses` は括弧に隣り合って続く空白を、`ja-no-space-around-slash` は `/` の前後に続く空白を、まとめて1件にして削除します。textlintは、括弧では1文字だけを、`/` では前後それぞれ10文字までを削除するので、1回の修正で消し切りません。行頭から続く空白(リストの継続行の字下げ)は、括弧と同じく `/` の前でも削除しません
- 4つの `ja-space-around-*` は、文字で日本語かを判定し、U+20000からU+2FFFFの漢字も日本語の文字に数えます。textlintはUTF-16のコードユニットで判定するので、サロゲートペアの漢字を日本語の文字とみなしません
- `ja-space-between-half-and-full-width` と `ja-no-space-between-full-width` は、U+20000からU+2FFFFの漢字の直後の空白を、その空白の位置で削除します。textlintは、一致の位置にUTF-16のコードユニット1つ分を足して空白の位置とするので、`𠮷 A` では漢字の後半を削除して文字を壊します
- `ja-no-space-around-slash` の位置は、削除する空白の並びの先頭です。`/` の前に空白が無ければ、`/` の後ろの空白の先頭です。textlintは一致の先頭に出すので、`/` の前に空白が無いと `/` に出します
- 4つの `ja-space-around-*` は、nodeの前か後ろに文字が無ければ、その側を判定しません。textlintの `before: true` は、文書の先頭のインラインコードにも指摘を出します。`after: false` の位置は、削除する空白です。textlintは空白の次の文字に出します
- `ja-space-around-link` は、裸のURLに当てません。textlintは裸のURLの前後の空白も削除するので、前の空白を消すとURLとして読まれなくなり、後ろの空白を消すと続く文字がURLに入ります。自動リンク(`<…>`)とインラインのリンクには当てます
- `ja-space-around-strong` と `ja-space-around-emphasis` は、空白を削除すると強調として読まれなくなる箇所(区切りが `_` のときや、区切りの内側の文字が句読点か記号のとき)を判定しません。textlintは削除して強調を壊します
- `ja-space-between-half-and-full-width` の `allows` は、判定で見た並びの先頭が、一致の範囲の中(終わりの位置を含まない)にあれば外します。textlintは終わりの位置も含めるので、許した文字列の直後の文字で始まる並びも外します。`allows` の要素は、「[パターン](./configuration.md#patterns)」の書き方で読みます
- `no-mixed-zenkaku-and-hankaku-alphabet` の `prefer` は、`"全角"` か `"半角"` だけを受け付けます。textlintは `"半角"` 以外のすべての値を `"全角"` とみなします
- 本文でない箇所(裸のURL、自動リンクの文字列、定義を持つ省略形とcollapsed形の参照リンクの文字列)を見ません。textlintでは、これらも文字列のnodeです。そのため `no-kangxi-radicals` と `lintStyledNode = true` の `ja-space-between-half-and-full-width` が当たり、`no-mixed-zenkaku-and-hankaku-alphabet` は参照リンクの文字列を直して定義との対応を切ります
- 見出しの中の修正の箇所は直さず、指摘として出します
- 組み込みの修正ルールの箇所の重なりを1件にし、修正を繰り返し当てます。textlintは、ルールごとに修正を当て、同じ空白に2つのルールの指摘を出します
- `ja-space-between-half-and-full-width` の `exceptPunctuation` は使えません

JTFスタイルガイドの37ルールも、判定の条件を `textlint-rule-preset-jtf-style` 3.0.3と、その依存の `analyze-desumasu-dearu` 2.1.5・`moji` 0.5.1・`textlint-rule-prh` 6.1.1から写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方と文面は37ルールにも当てはまり、辞書の4ルールは `prh` の違いも持ちます。ほかに次の点が違います。

- 記号の種類を変える箇所・記号を外す箇所・空白を足す箇所・辞書で語を置き換える箇所は、textlintと違って自動で直さず、指摘だけを出します(「[JTFスタイルガイドの37ルール](./rule-options-style.md#jtf-style)」)
- `1.1.1`・`1.1.3`・`1.1.5` は、常体の文末の形の `ではない｜ないか` を、`ではない` と `ないか` の2つの形として数えます。textlintは全角の縦線を含む1つの文字列として探すので、どちらの形も常体に数えません
- `1.1.1`・`1.1.3`・`1.1.5` は、1行の中の文末の形をすべて数えます。textlintは1行に1件だけ数えます
- `1.1.3` は、リストごとに、そのリストの直下の項目だけを数えます。項目の文字列は、入れ子のリストを除いた、項目の直下の段落の本文で、インラインコードの中身、コードブロック、HTMLを入れません。textlintは入れ子の項目を親のリストでも数え直すので、子の項目に互いに逆の指摘を出します
- `1.2.2` は、本文の範囲のすべての `，` `．` を指摘します。textlintは最初の1件だけを指摘します
- `2.1.5` の辞書は、カタカナが前後に続く一致を指摘しません。`アンティーク` の `アンティ`、`バレーボール` の `バレー` のように、別の語の一部に当たる誤検知を避けます。`2.2.1` も、漢字だけの一致の前後に漢字が続くときは指摘せず、`何時間` の `何時` や `最早期` の `最早` を残します。辞書のファイルは変更しません。この判定では、辞書の語にカタカナや漢字をつないだ複合語も指摘から外れます
- `2.1.9` は、全角の大文字に加えて、全角の小文字(`ａ` から `ｚ`)も半角にします
- `2.2.2` はすべての一致を指摘し、無視パターンは一致と重なるときだけその一致を外します。textlintは、パターンごとに最初の一致だけを指摘し、無視パターンが文字列のどこかに当たれば、そのパターンを指摘しません。文面には変換後の数字を入れず、`arabic-kanji-numbers` と同じく一致した文字列を続けるので、textlintが例外で止まる `十十回` でも止まりません
- 前後の文字で判定する `3.1.2`・`3.2`・`4.2.4`、`4.2.1`・`4.2.2` の後ろの空白、`4.3.1` の前後がどちらも日本語の文字の括弧は、当たる箇所をすべて見ます。textlintは一致を重ねずに探すので、`日 本 語`、`ア　イ　ウ`、`あ！ ！ これ`、`ア･イ･ウ` の2つ目と、`日(日)日(日)日(日)日` の2つ目の `)` を指摘しません
- `3.3` は、括弧に隣り合って続く空白をまとめて1件にして削除し、行頭の字下げは削除しません。textlintは括弧に接する1文字だけを削除し、字下げも削除します
- `4.3.1` の位置は、正規表現が捕捉した括弧の位置です。textlintは、捕捉した文字を一致の先頭から探すので、`関数 foo() と bar() を呼ぶ` の後ろの括弧を、`bar()` の `)` ではなく `foo()` の `)` と報告します
- 同じルールの、位置と文面が同じ指摘は1件にします
- 本文でない箇所(裸のURL、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません。`4.3.3`〜`4.3.7` の段落の中の記号と、辞書の4ルールも同じです
- `4.3.7` は、矢印と比較の記号(`->`・`=>`・`<-`・`<=`・`>=`)の `<` `>` を山かっことして数えません。textlintは数えるので、`処理A -> 処理B` の `>` を対にならない山かっことして指摘します
- `1.1.5` は、altの元のソースに当て、元のソースでの位置を出します。textlintはエスケープを外したaltに当てるので、エスケープを含むaltで位置がずれます
- `2.1.2` の列は、ほかのルールと同じく文字で数えます。textlintは文字の添字を位置にするので、サロゲートペアの漢字の後ろで位置がずれます

ひらがな・さ入れ・同義語の7ルールも、判定の条件を7つのpackageから写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方と文面は7ルールにも当てはまります。ほかに次の点が違います。

- トークンは、kuromojiではなくlinderaとIPADICで分けます。品詞や読みがkuromojiと変わる文では、指摘の有無が変わります
- ひらがな系の5ルールとさ入れのルールは、辞書の並びを当てる途中の状態を、本文の範囲をまたいで持ち越しません。並びは、すべての位置から当てます。textlintは、前の本文の範囲のトークンから始まった一致を次の本文の範囲で完成させ、元の一致とは別の文字を置き換える指摘を出すことがあります
- `ja-hiragana-fukushi` の辞書の `却って` の項目は、キーの書き誤り(`po"`)を `pos` に直して写します。textlintでは、この項目は一度も当たりません。`薄々` の重複した項目は1つにします
- `ja-keishikimeishi` の `detection_hou_kata` と `detection_ue` は独立で、`false` にしたほうだけを止めます。textlintは、オプションの表にキーが1つでもあると、`true` と書かなかったほうも止めます
- `rulePath` の空文字列と、利用者の辞書のトークンの知らない項目名を、設定の不正にします。textlintは、空文字列ではルールの実行に失敗し、知らない項目名ではその項目が当たらなくなります
- `@textlint-ja/no-synonyms` は、語を `tiny-segmenter` ではなくlinderaのトークンの最長一致で区切ります。textlintが `極めて` を `極め` と `て` に割って出す指摘は出しません。textlintが1語にして当てない `カテゴリレベル` と `カテゴリーレベル` は、`カテゴリ` と `カテゴリー` の表記の揺れとして指摘します
- `@textlint-ja/no-synonyms` の集まりの指摘は、使われた表記ごとに、その表記が文書の中で最後に出た位置へ1件ずつ出します。textlintは集まりごとに1件だけを出し、その位置は、最初に出たのが最も遅い表記の最後の出現です
- 2つの形式名詞のルールを両方とも有効にすると、2つのIDの指摘を1件ずつ出します。textlintは、範囲と文面の同じ指摘を、ruleIdを問わず1件へまとめます。どちらのルールの指摘が残るかは、実行ごとに変わります
- 本文でない箇所(裸のURL、自動リンク、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません。textlintでは、ひらがな系の5ルールとさ入れのルールがこれらの文字列にも当たります。`@textlint-ja/no-synonyms` もリンクの中だけを外すので、参照リンクの文字列の語まで数えます
- `ja-hiragana-keishikimeishi`・`ja-keishikimeishi`・`@textlint-ja/no-insert-dropping-sa` は、絵文字や `𠮷` のようなサロゲートペアの文字の後でも、置き換える語の位置を指摘します。textlintの指摘の位置は、その文字の数だけ前へずれます
- 7つとも、textlintと違って自動で直さず、指摘だけを出します。`@textlint-ja/no-synonyms` の `preferWords` の置き換えも指摘にします

言語によらない3ルールも、判定の条件を `textlint-rule-no-todo` 2.0.1・`textlint-rule-date-weekday-mismatch` 1.1.1(`chrono-node` 1.4.9と `moment` 2.31.0)・`textlint-rule-no-dead-link` 6.2.3から写し、textlintの不具合に近い挙動は写しません。上の点のうち、列の数え方と文面は3ルールにも当てはまります。ほかに次の点が違います。

- `no-todo` は、本文の範囲ごとの最初の1件だけでなく、すべての `todo:` を指摘します
- `no-todo` のタスクは、項目の原文の全体ではなく、項目の直下の段落とタスクの記号だけを見ます。入れ子の子の `[ ]` を親の項目でも指摘せず、インラインコード・コードブロック・HTMLの中の `[ ]` には当てません
- `no-todo` は、項目の先頭の未完了のタスクの記号を後ろに何があっても指摘し、段落の末尾の `[ ]` も指摘します。textlintは項目の原文に `\[\s+\]\s` を当てるので、`[ ]` の後ろに空白か改行が続くときだけ指摘し、本文の無い `- [ ]` と `- a [ ]` を、行末の空白の有無で指摘したりしなかったりします
- `no-todo` は、本文でない箇所(裸のURL、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません
- `date-weekday-mismatch` は、曜日の言語を、日付を読んだparserの言語ではなく括弧の中身で決めます。textlintは、`lang` を書かなければ `2024-04-23(月)` を、`lang: "ja"` を書けば `2024年4月23日(Mon)` を確かめません
- `date-weekday-mismatch` は、日本語と英語以外の6言語(ドイツ語・オランダ語・ポルトガル語・スペイン語・フランス語・中国語)の日付と曜日を確かめません
- `date-weekday-mismatch` は、`同年` を現在の年とみなさず、元号の無い `元年` を西暦1年とみなしません。`今年`・`本年` には `currentYear` の年を使います。textlintは、`currentYear` によらずシステムの年を使います
- `date-weekday-mismatch` は、年を補うとき、日付の文字列に年を足して解析し直さず、読んだ月と日に年を直に当てます。textlintは `April 23 (Mon)` の年が決まらず、確かめません。元号の無い `元年` の後の月と日(`元年5月1日`)は、年の無い日付として補いません
- `date-weekday-mismatch` は、範囲の日付(`4月23日〜24日`・`April 23 - 25, 2024`)と、`BE`・`AD`・`BC` の付く年の日付を確かめません。textlintは、範囲の最初の日と、`AD` の付く年の日付を確かめます
- `date-weekday-mismatch` の位置は、括弧の中の前後の空白を除いた曜日の先頭です。textlintは、括弧の中に前の空白があると、その空白に出します
- `date-weekday-mismatch` は、http(s)のURLの中の日付を確かめません。裸のURLと、文字列がURLのリンクは、本文でない箇所だからです。textlintは、`[https://example.com/2019/07/08(Su)/x](https://e.com)` の日付も確かめます
- `date-weekday-mismatch` は、月が先の数字の日付(`4/23/2024`)の前に文字があっても、曜日を確かめます。textlintは、`chrono-node` 1.4.9の切り出しの誤りのため、行頭でない `会議は4/23/2024(Mon)です。` の日付を確かめません
- `no-dead-link` は、裸のURLを対にならない `）` の手前で終えます。GFMの裸のURLは空白まで続くので、textlintは `https://example.com）を参照。` へ接続します
- `no-dead-link` の相対のリンクの位置は、元のソースのリンク先の文字列です。textlintは、解決した後の `file:///...` の長さで範囲を計り、宛先の文字列をリンクの原文から探します。そのため、textlintの位置はずれることがあります
- `no-dead-link` は、1回の要求を10秒で打ち切ります。textlintは上限を持ちません。`User-Agent` の既定値は `jafix-no-dead-link/<jafixのversion>` です
- `no-dead-link` は、引用の中の参照リンクの定義の宛先も確かめません。textlintは、引用の中でも定義の宛先だけは確かめます
- `no-dead-link` は、パスで書いた `baseURI` を、末尾の `/` の有無によらずディレクトリとして扱います。textlintは、末尾に `/` が無いと1つ上のディレクトリで解決します
- `no-dead-link` は、`httpOnly` が `true` で `baseURI` が無いとき、相対のリンクと絶対パスを確かめません。textlintは、実行したディレクトリから見たファイルとして確かめます
- `no-dead-link` の `dotInIgnore`・`interval`・`intervalCap`・`linkMaxAge` は使えません。`ignore` のglobは `exclude` のglobと同じ読み方で、`*` と `?` は `/` をまたがず、`.` で始まる要素にも `*` が当たります
- `no-dead-link` は、リンクの宛先だけを確かめます。textlintは、文中の `//host.tld/...` の文字列も拾い、ローカルのファイルとして確かめます
- 3つとも、textlintと違って自動で直さず、指摘だけを出します。曜日とリダイレクト先のURLは文面に入れます

英語の4ルールも、判定の条件を `textlint-rule-terminology` 5.2.16・`textlint-rule-spelling` 0.3.0・`textlint-rule-common-misspellings` 1.0.1・`textlint-rule-write-good` 2.0.0 (`write-good` 1.0.8)から写し、textlintの不具合に近い挙動は写しません。`spelling` と `common-misspellings` のルールのコードはGPLなので、コードは写さず、判定の条件から書き直しました。上の点のうち、列の数え方と文面は4ルールにも当てはまります。ほかに次の点が違います。

- 4つとも、本文でない箇所(裸のURL、自動リンクの文字列、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません。textlintの `common-misspellings` は、`<https://example.com/teh>` の `teh` も指摘します
- `terminology` の語の直後の条件に、`’` (U+2019)を除くASCIIでない文字(日本語の文字、全角の記号、アクセント付きのラテン文字)を足します。textlintは、直後が空白・ASCIIの句読点・文字列の末尾のときだけ当てるので、`javascriptを使う`・`javascript、` の `javascript` に当てません。`’` を除くのは、`id’s` に、textlintと同じく `id['’]?s` の項目の1件だけを出すためです
- `terminology` の組み込みの辞書に、`\bHTTP(?!:)`・`\bHTTPS(?!:)` の2項目を入れません。textlintでは、JSONCの `"\b"` がバックスペースになり、2項目は一度も当たりません
- `terminology` の組み込みの辞書の `co[- ]locat(ion|ing|e|ed)` の項目は、置き換え後の語を `colocat$1` にします。textlintは `colocate$1` なので、`co-located` に `colocateed` を勧めます
- `terminology` の `terms` の項目も、`prh` と同じく、一致の周りがすでに置き換え後の文字列になっている箇所を直しません。`["JS", "JavaScript (JS)"]` は、`JavaScript (JS)` の `JS` を直しません
- `terminology` の置き換え後の語を決められない一致(文字列の項目の `.` が別の文字に当たったもの)は、修正と指摘のどちらにもせずに続けます。textlintは例外を投げて止まります
- `terminology` の `terms` のファイルのパスは、設定ファイルのあるディレクトリから解決し、npm moduleの名前は読みません。読んだ値が項目の配列でなければ、設定の不正にします。textlintは、配列でない値を空として扱います。項目の正規表現には、textlintと違って `u` を付けます
- `spelling` は、既定の除外に当たる語を辞書に当てません。textlintは、`123`・`foo_bar`・`README`・`JSON` と、`mytoken\_value` の全体、`README.md` の `md`、`src/rules/foo.rs` の `src`、`owner/zuikaku` の `zuikaku` も指摘します。スラッシュでつないだ普通の語は除外せず、`Demo/visualizaion` の `visualizaion` も調べます
- `spelling` の判定と候補は、textlintのnspellではなく `spellbook` に従います。既定の `wordDefinitionRegexp` で取り出し、既定の除外に当たらない語の判定は同じです。`-` か末尾の `.` を語に含める `wordDefinitionRegexp` では、`spellbook` は、ハイフンで分けた語がどれも辞書にある語(`well-known`・`up-to-date`)と、末尾の `.` を除けば辞書にある語(`Mr.`)を正しい語とします。nspellは辞書に無い語とします
- `spelling` の候補は、`spellbook` の候補をその順で出すので、並びと数がtextlintと違います。語を2つに分けた候補(`text lint`)も出ます。textlintが `textlint` に出す候補 `texting` は出ません
- `spelling` は、リンクと画像の `title` を見ません
- `spelling` の `wordDefinitionRegexp` は、READMEの書き方の `/source/flags` で読み、書いたフラグのまま当てます。textlintは、`/` を含む文字列をそのまま正規表現の元の文字列にするので、READMEの書き方では語を取り出せません。また、`g` 以外のフラグを落とします
- `spelling` は、`wordDefinitionRegexp` の空の一致を語にしません。textlintは、`/[a-z]*/g` のような正規表現で空の語を指摘します
- `spelling` の指摘の範囲は語の全体で、位置は元のソースでの位置です。textlintは、語の先頭の1文字を範囲にし、エスケープを解いた文字列の中の位置を出します。続く行の字下げ・引用の `> `・行末の空白を除いた文字列で数えるので、textlintの位置はその分もずれます
- `common-misspellings` の一覧は、textlintが使う `misspellings` 1.1.0の4,273件ではなく、Wikipediaの一覧のrevision 1199637275から作った4,310件です。4,266件は正しい語まで同じです。違いは、Wikipediaの一覧にだけある43件、`misspellings` にだけある6件、正しい語の違う1件です
- `common-misspellings` は、正しい語が複数ある項目(`alot`)でも、すべての正しい語を文面に入れます
- `write-good` の `whitelist` は、本文の範囲の先頭の出現を含む、すべての出現を見ます。textlintは、文字列が本文の範囲の先頭にあると、後ろの出現もすべて見ません
- `write-good` の `so` と `thereIs` は、終わりの記号(`.` `;` `!` `?`)の無い最後の文も見ます。位置は、文頭の空白をすべて飛ばした語の先頭です。textlintは終わりの記号の無い文を見ず、文頭の空白が2つ以上あると位置が空白の上にずれます
- `write-good` の `so` と `thereIs` は、文字参照(`&amp;`)の終わりの `;` で文を区切りません。textlintは原文の `;` で区切るので、`Read x &amp; so it works.` の `so` を文頭の語として指摘します
- `write-good` の `weasel` の `too many`・`too few` の例外は、一致の直前の4文字を `too ` と比べます。textlintは、一致が本文の範囲の先頭から4文字未満にあると、本文の範囲の末尾の4文字と比べます
- `write-good` の指摘の範囲は、当たった文字列の全体です。textlintは先頭の1文字を範囲にします
- `write-good` の `eprime` は、`‘` `’` を `'` とみなして当て、位置は元のソースの位置です
- `write-good` の `checks` (判定の一覧の置き換え)は使えません
- `terminology` の組み込みの辞書の箇所、`spelling`、`common-misspellings` は、textlintと違って自動で直さず、指摘だけを出します

2つのfilterも、外す範囲の求め方を `textlint-filter-rule-comments` 1.3.0と `textlint-filter-rule-allowlist` 4.0.0から写しています。ほかに次の点が違います。

- `comments` の外す範囲は、コメントを含むHTMLのnodeの先頭ではなく、そのコメントの `<!--` から始まります。textlintでは、1つのHTMLのブロックに複数のコメントがあると、どの範囲もブロックの先頭から始まります
- presetの下のルールにも、jafixのルールのIDで当たります。textlintでは、presetの下のルールに `sentence-length` とだけ書いても外れません
- `allowlist` のパターンは、`@textlint-rule/pattern` と同じくJavaScriptの正規表現(`u` フラグ付き)で読みます。textlintの4.0.0は `@textlint/regexp-string-matcher` 1.1.1で読むので、`u` を付けず、`s` と `d` をフラグとみなしません。空の文字列は設定の不正で、`//` は文字列そのものです。textlintの4.0.0は、`//` を書くと止まらなくなります
- 外すかどうかは、jafixの指摘と修正の箇所の範囲で判定します。textlintでは多くのルールが1文字の幅で報告するので、同じ設定でも外れる指摘は変わりえます。たとえば `allow = ["TODO"]` は、`TODO:` の5文字を範囲とする `no-todo` の指摘を外しません
