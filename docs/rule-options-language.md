# 用語・リンク・英語のルール

オプションの設定方法は[設定](./configuration.md#rules)にあります。

## ひらがな・さ入れ・同義語の7ルール {#japanese-wording}

7ルールは、textlintで単独に配られている次の7つのpackageから移したものです。IDは、textlintが指摘に付けるruleIdと同じで、packageの名前から `textlint-rule-` を除いた名前です。

- `ja-hiragana-hojodoushi`: `textlint-rule-ja-hiragana-hojodoushi` 1.1.0
- `ja-hiragana-keishikimeishi`: `textlint-rule-ja-hiragana-keishikimeishi` 1.1.0
- `ja-keishikimeishi`: `textlint-rule-ja-keishikimeishi` 1.0.5
- `ja-hiragana-fukushi`: `textlint-rule-ja-hiragana-fukushi` 1.3.0
- `ja-hiragana-daimeishi`: `textlint-rule-ja-hiragana-daimeishi` 1.0.0
- `@textlint-ja/no-insert-dropping-sa`: `@textlint-ja/textlint-rule-no-insert-dropping-sa` 2.0.1
- `@textlint-ja/no-synonyms`: `@textlint-ja/textlint-rule-no-synonyms` 1.3.0

7つはどれも指摘ルールです。textlintのルールは組み込みの辞書の語に置き換えて直せますが、jafixは直さずに指摘します。`@textlint-ja/no-synonyms` の `preferWords` への置き換えも同じです。指摘の文面には置き換え後の語が入るので、agentはその場で直せます。設定を書かなければ7つとも無効で、7つを束ねるpresetの名前もありません。`[builtin]` にルールのIDのキーを書いて有効にします。`@textlint-ja/` で始まる2つのIDは、TOMLのキーとして引用符で囲みます。

```toml
[builtin]
ja-hiragana-hojodoushi = true
ja-keishikimeishi = { detection_ue = false }
"@textlint-ja/no-synonyms" = { preferWords = ["サーバー"] }
```

ひらがな系の5ルール(`ja-hiragana-hojodoushi`・`ja-hiragana-keishikimeishi`・`ja-keishikimeishi`・`ja-hiragana-fukushi`・`ja-hiragana-daimeishi`)は、漢字で書いた補助動詞・形式名詞・副詞・代名詞を、ひらがなで書くよう指摘します。語は、組み込みの辞書にあるトークンの並び(表層・品詞・活用形・読みなど)で見分けます。辞書の項目は、補助動詞が56、形式名詞が45、副詞が76、代名詞が15です。2つの形式名詞のルールは同じ45項目の辞書を使い、`ja-keishikimeishi` だけが `ほう` と `うえ` にする項目をオプションで外せます。文面は `補助動詞「致し」はひらがなの「いたし」にする` の形で、語の種類は `補助動詞`・`形式名詞`・`副詞`・`代名詞` のどれかです。`ja-hiragana-daimeishi` の辞書にある副詞の語も、textlintと同じく `代名詞` とします。

`@textlint-ja/no-insert-dropping-sa` は、さ入れ言葉とさ抜き言葉を指摘します。さ入れ言葉は、形容詞の後の `さそう`(`辛さそう`)と、動詞と `た` の後の `さそう`(`見たさそう`)です。さ抜き言葉は、`良い`・`無い` の後に `さ` の無い `そう`(`良そう`)です。文面は `さ入れ言葉「辛さそう」は「辛そう」にする` と `さ抜き言葉「良そう」は「良さそう」にする` です。

ひらがな系の5ルールとさ入れのルールは、本文の範囲のすべてに当てます。見出し・表のセル・引用・リンクの文字列・強調・太字の中も見ます。`@textlint-ja/no-synonyms` は、引用の中とリンクの文字列を除く本文の範囲を見ます。どれも、インラインコードの中身と本文でない箇所(裸のURL、自動リンク、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません。トークンの並びを当てる途中の状態は、本文の範囲をまたいで持ち越しません。

オプションは、次のとおりです。

- `ja-hiragana-hojodoushi` と `ja-hiragana-fukushi` の `rulePath` は、組み込みの辞書の代わりに使うYAMLの辞書のパスで、空でない文字列です。組み込みの辞書に足すのではなく、置き換えます。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します
- `ja-keishikimeishi` の `detection_hou_kata` を `false` にすると `ほう` にする項目を、`detection_ue` を `false` にすると `うえ` にする項目を当てません。2つは独立で、片方だけを書いても他方は変わりません
- `@textlint-ja/no-synonyms` の `allows` と `preferWords` は文字列の配列で、要素はパターンではなく、見出しの全体と比べる文字列です。`allowAlphabet`・`allowNumber`・`allowLexeme` は真偽値です。意味は下の段落にあります
- オプションを持たない3つ(`ja-hiragana-keishikimeishi`・`ja-hiragana-daimeishi`・`@textlint-ja/no-insert-dropping-sa`)の値は、`true`・`false`・空の表です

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

`message` は空でない文字列で、指摘の文面の先頭に使います(`ひらがなで書く補助動詞: 「致し」を「いたし」にする`)。`dict` は空でない配列です。各項目は、置き換え後の語の `expected` (文字列)と、期待するトークンの並びの `tokens` (空でない配列)を持ちます。項目のほかのキー(`extensions` など)は読みません。`tokens` の要素は、`no-ai-words` の利用者の辞書と同じく読みます(「[組み込みのルール](./rule-options.md)」)。

`@textlint-ja/no-synonyms` は、同じ同義語の集まりの別の表記が、1つの文書の中で2つ以上使われたら指摘します。辞書は、`sudachi-synonyms-dictionary` 20.0.0の `sudachi-synonyms-dictionary.json` から、判定に使う項目だけを取り出してbinaryに埋め込んだものです。このJSONは、SudachiDictの同義語辞書から作られています。

`@textlint-ja/no-synonyms` は、語をlinderaのトークンで区切ります。本文の範囲のトークンを先頭から見て、各トークンから、空白のトークンをまたがずに最大8個までつなげた並びを作ります。そのうち、辞書の見出しに一致する最も長いものを1語とし、その並びの次のトークンから続けます。一致が無ければ、次のトークンから続けます。そのため、`テンプレ` や `電子メール` のように複数のトークンに分かれる見出しにも当たります。一致はトークンの境目でだけ始まり、終わります。

同義語辞書のグループは、`allowLexeme` が `true` なら語彙番号ごとの集まりに分け、`false` ならグループの全体を1つの集まりにします。語彙番号の無い項目は、グループごとに1つの集まりにします。1つの見出しは、複数の集まりに入ることがあります。文書の全体で見出しを数えてから、集まりごとに、文書の中で使われた見出しを決めます。次の見出しは、使われた見出しに数えません。

- `allowAlphabet` が `true` なら、英字の表記(`server`)と英字の略語(`OS`)
- `allowNumber` が `true` なら、ASCIIの数字を含む見出し(`1位`)と、漢数字1字の見出し(`三`)
- `allows` の要素と同じ見出し

集まりの見出しに `preferWords` の要素があり、`allows` の要素がどれも無ければ、使われた見出しのうち `preferWords` の語でないものを指摘します。`preferWords` の要素が集まりに2つ以上あれば、配列で先にあるものを使います。この指摘は、使われた見出しが1つでも出ます。そうでなければ、使われた見出しが2つ以上ある集まりを指摘します。

指摘は、使われた見出しのそれぞれで、その見出しの文書の中の最後の出現の位置へ1件ずつ出します。文面は、`同義語の「サーバ」と「サーバー」が混ざっている` か、`「サーバ」は同義語の「サーバー」にする` です。前者の見出しの並びは、文書の中で最初に出た順です。hookは、文書の全体を数えてから、対象行にある指摘だけを返します。agentの書いた表記が文書の中でその1か所だけなら、既にある表記より前の行と後ろの行のどちらへ書いても、hookはその行の指摘を返します。

2つの形式名詞のルールを両方とも有効にすると、同じ形式名詞に2つのIDの指摘が1件ずつ出ます。辞書が同じなので、片方を使えば足ります。片方だけを使うには、`ja-hiragana-keishikimeishi = false` か `ja-keishikimeishi = false` を書きます。

`2.2.1.ひらがなと漢字の使い分け` は、ひらがな系の3ルール(`ja-hiragana-hojodoushi`・`ja-hiragana-fukushi`・`ja-hiragana-daimeishi`)と同じ語を、同じ向きに直すよう求めることがあります。両方を有効にすると、同じ箇所に2つのIDの指摘が出ます。組は、`下さい`(`ja-hiragana-hojodoushi`)、`更に`・`暫く`・`折角`(`ja-hiragana-fukushi`)、`何処`(`ja-hiragana-daimeishi`)などです。どちらも指摘ルールなので、設定の不正にはしません。片方だけを使うには、`"2.2.1.ひらがなと漢字の使い分け" = false` か、ひらがな系のルールのIDのキーを `false` にします。逆の向きの組もあり、`2.2.1` は `いたす` を `致す` に、`ja-hiragana-hojodoushi` は補助動詞の `致す` を `いたす` にするよう求めます。この組には両方を満たす書き方の無い場合があるので、片方を `false` にしてください。

利用者の置き換えの結果を、ひらがな系の5ルールか、`preferWords` を書いた `@textlint-ja/no-synonyms` が別の語にするよう求める組は、設定の不正です(「[不正な設定](./configuration.md#errors)」)。たとえば、`お願いいたします` を `お願い致します` にする `prh` の辞書と `ja-hiragana-hojodoushi` の組です。ひらがな系の5ルールは品詞で語を見分けるので、置き換えの結果の文字列だけでは指摘の出ない組もあり、その組は設定の不正にしません。`いたします` を `致します` にする辞書では、`致し` を補助動詞とみなすかを前の語で決めるので、`致します` だけでは指摘が出ません。`preferWords` を書かない `@textlint-ja/no-synonyms` は、表記の揺れを指摘するだけなので、置き換えの結果を指摘しても設定の不正にしません。この2つの組では、hookが置き換えた箇所をagentが指摘に従って戻し、次の編集でまた置き換わる往復が起きえます。どちらかのルールのIDのキーを `false` にするか、その置き換えを辞書やパターンから外してください。

## 言語によらない3ルール {#general}

3ルールは、textlintで単独に配られている次の3つのpackageから移したものです。IDは、packageの名前から `textlint-rule-` を除いた名前です。

- `no-todo`: `textlint-rule-no-todo` 2.0.1
- `date-weekday-mismatch`: `textlint-rule-date-weekday-mismatch` 1.1.1。日付の書式は、このpackageが使う `chrono-node` 1.4.9から写しています
- `no-dead-link`: `textlint-rule-no-dead-link` 6.2.3

3つはどれも指摘ルールで、`jafix fix` とhookは書き換えません。textlintの `date-weekday-mismatch` は曜日を、`no-dead-link` はリダイレクト先のURLを置き換えて直せます。jafixは直さずに、置き換え後の曜日かURLを文面に入れて指摘します。初期状態で有効なのは `date-weekday-mismatch` です。
3つを束ねるpresetはありません。
`no-todo` と `no-dead-link` を使う場合は、`[builtin]` にルールのIDを書きます。

```toml
[builtin]
no-todo = true
date-weekday-mismatch = { useCurrentYearIfMissing = true }
no-dead-link = { ignore = ["https://example.com/**"], retry = 1 }
```

`no-todo` は、`TODO:` と未完了のタスクを指摘します。`TODO:` は大文字と小文字を区別せず、語の途中(`mastodo:`)にも当たり、本文の範囲の中のすべての一致を指摘します。全角の `ＴＯＤＯ：` とコロンの無い `TODO` には当たりません。見るのは、リンクの文字列と引用の中を除く本文の範囲で、見出し・表のセル・強調・太字の中も見ます。タスクは、リスト項目ごとに、項目の先頭のタスクの記号と項目の直下の段落の文字列から `[ ]` を探し、最初の1つを指摘します。項目の先頭の未完了のタスクの記号は、後ろに何があっても指摘し、本文の無い `- [ ]` も指摘します。段落の文字列の `[ ]` は、角括弧の間が1文字以上の空白で、後ろに空白が続くか、段落の末尾にあるもの(`- a [ ]`)です。引用の中の項目も見ます。`[x]` と `[]` には当たらず、入れ子の項目の `[ ]` はその項目でだけ数えます。文面は `TODOが残っている: 「<TODO: から本文の範囲の末尾まで>」` と `未完了のタスクが残っている` です。

`date-weekday-mismatch` は、日付の直後の括弧の中身を曜日として読み、日付から求めた曜日と食い違えば指摘します。括弧は `(` か `（` で開き、`)` か `）` で閉じるもので、日付との間に空白があってもかまいません。日付と括弧は、同じ本文の範囲の中になければならないので、`**2024年4月23日**(月)` は確かめません。見るのは本文の範囲のすべてで、リンクの文字列・引用・見出し・表のセルの中も見ます。読む日付の書式は次のとおりです。

- 日本語: `2024年4月23日`・`2024年 4月 23日`・`令和6年4月23日`・`令和元年5月1日`・`今年4月23日`・`本年4月23日`・`4月23日`。元号は `令和`・`平成`・`昭和` で、全角の数字も読みます
- 年が先の数字: `2024-04-23`・`2024/04/23`・`2024.04.23`・`2024/Apr/23`と、時刻の続く `2024-04-23T10:00`・`2024-04-23T10:00:00+09:00`
- 月が先の数字: `04/23/2024`・`4.23.2024`・`4/23/24`・`4/23`。月が12を超え、日が12以下なら入れ替えます(`23/04/2024`)。2桁の年は、50より大きければ1900年代、それ以外は2000年代とします。年の無い形は、`/` で区切ったときだけ読みます
- 英語の月名: `April 23, 2024`・`Apr. 23rd 2024`・`23 April 2024`・`23rd of April, 2024`・`twenty-third of April, 2024`・`April 23`。月名の大文字と小文字は区別しません。前に英語の曜日の語を置いた `Tuesday, April 23, 2024` も読みます

曜日は、括弧の中の前後の空白を除いた文字列が、日本語の `日`〜`土` と `日曜日`〜`土曜日`、英語の `Su`〜`Sa`・`Sun`〜`Sat`・`Sunday`〜`Saturday` のどれかと全体が一致したときだけ確かめます。大文字と小文字は区別するので、`mon` は確かめず、`月曜`・`祝` も確かめません。曜日の言語は括弧の中身で決めるので、`2024-04-23(火)` と `2024年4月23日(Tue)` のどちらも確かめます。文面は `「2024-04-23 (」の曜日は「Tue」で、「Mon」ではない` の形で、位置は括弧の中の曜日の先頭です。

オプションは、次のとおりです。

- `lang` は `"ja"` か `"en"` で、書くとその言語の曜日だけを確かめます。書かなければ両方を確かめます
- `useCurrentYearIfMissing` を `true` にすると、年の無い日付(`4月23日`・`4/23`・`April 23`)を `currentYear` の年として確かめます。`false` のときは確かめません
- `currentYear` は1以上の整数で、`今年`・`本年` の日付と、年を補う日付に使う年です。書かなければ、実行した時点のシステムの年(UTC)です

`同年` と元号の無い `元年` の日付は、年が決まらないので確かめません。存在しない日付(`2016年2月30日`)、範囲(`4月23日〜24日`・`April 23 - 25, 2024`)、`BE`・`AD`・`BC` の付く年の日付も確かめません。

`no-dead-link` は、リンクの宛先のファイルかURLがあるかを確かめます。宛先は、インラインのリンク(`[x](u)`)と自動リンク(`<…>`)、裸のURL、参照リンクの定義(`[id]: u`)の宛先です。見出し・表のセル・リスト項目・脚注の中も見ます。引用の中、画像、インラインコード・コードブロック・HTMLの中のURLは確かめません。宛先が `http:`・`https:`・`file:` 以外の方式(`mailto:` など)なら確かめず、メールアドレスの自動リンクも確かめません。裸のURLは、本文の範囲と同じく、対にならない `）` の手前で終えます。`公式（https://example.com）を参照。` の宛先は `https://example.com` です。

相対のリンク(`exists.md`・`./x`・`#anchor`)は、`baseURI` があればそれを、無ければMarkdownのファイルの場所を基準に解決します。解決したパスから `?` と `#` から後ろを除き、そのファイルかディレクトリがあるかを確かめます。ページの中のアンカーがあるかは確かめません。`/` で始まる絶対パスは、ローカルのファイルとして確かめます。文面は `リンク先のファイルが無い: <宛先>` です。

`no-dead-link` は、hookでは外部のURLに接続しません。`http:`・`https:` のURLに接続して確かめるのは `jafix check` だけで、hookと `jafix fix` はローカルのファイルだけを確かめます。hookは編集のたびに速く終わる必要があり、外部のサーバーへの接続はそれを満たせないためです。`jafix check` は `HEAD` で要求し、2xxでなければ `GET` で `retry` の回数まで、間を空けて再試行します。`preferGET` のoriginのURLは、最初から `GET` で要求します。1回の要求は10秒で打ち切ります。リダイレクトを辿った先が2xxなら、リダイレクト先のURLを文面に入れて指摘します。同じ `jafix check` の中の同じURLは1回だけ確かめ、1つのファイルの宛先を最大 `concurrency` 個ずつ同時に確かめます。文面は `リンク先に届かない: <URL> (404 Not Found)` と、`リンク先が <最後のURL> へリダイレクトする (301 Moved Permanently)。宛先を <最後のURL> にする` です。TLSの証明書は、binaryに入れた `webpki-roots` の一覧で検証します。外部のURLへの接続は、環境変数の `ALL_PROXY`・`HTTPS_PROXY`・`HTTP_PROXY`(小文字の名前も読みます)のうち最初に見つかったproxyを通り、`NO_PROXY` に当たるホストへは直に接続します。

オプションは、次のとおりです。

- `checkRelative` を `false` にすると、相対のリンクを確かめません。`/` で始まる絶対パスは確かめます
- `baseURI` は、相対のリンクを解決する基準で、空でない文字列です。`http://`・`https://`・`file://` で始まればURL、それ以外はパスです。パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。末尾の `/` の有無によらず、ディレクトリとして扱います
- `ignore` は、確かめない宛先のglobの配列です。解決する前の宛先の文字列に当てます。`exclude` と同じく、`*` と `?` は `/` をまたがず、`**` はまたぎます
- `ignoreRedirects` を `true` にすると、リダイレクトする宛先を指摘しません
- `preferGET` は、最初から `GET` で要求するoriginのURLの配列です(`["https://example.com"]`)
- `retry` は再試行の回数の上限で、0以上の整数です。`concurrency` は同時に確かめる数で、1以上の整数です
- `userAgent` は要求の `User-Agent` で、空でない文字列です。書かなければ `jafix-no-dead-link/<jafixのversion>` です
- `maxRetryTime` と `maxRetryAfterTime` は、再試行の前に待つ時間の上限の秒数で、0以上の整数です。応答に `Retry-After` があればその秒数を `maxRetryAfterTime` まで待ちます。無ければ、`回数 ** 2 * 100` ミリ秒を `maxRetryTime` まで待ちます。上限を超えれば、待たずに再試行します
- `httpOnly` を `true` にすると、すべての宛先を `baseURI` を基準にURLとして解決します。`baseURI` が無ければ、相対のリンクと `/` で始まる絶対パスを確かめません

## 英語の4ルール {#english}

4ルールは、textlintで単独に配られている次の4つのpackageから移したものです。IDは、textlintの設定に書くルールの名前と同じです。

- `terminology`: `textlint-rule-terminology` 5.2.16
- `spelling`: `textlint-rule-spelling` 0.3.0。辞書は `dictionary-en` 4.0.0のen_USのhunspellの辞書です
- `common-misspellings`: `textlint-rule-common-misspellings` 1.0.1。誤綴りの一覧は、Wikipediaの一覧から作りました
- `write-good`: `textlint-rule-write-good` 2.0.0。判定の手順と単語リストは `write-good` 1.0.8と、それが使う6つのpackageから写しています

`jafix fix` とhookが直すのは、`terminology` の `terms` に利用者が書いた項目の箇所だけです。この箇所は、`prh` と同じ利用者の置き換えです(「[利用者の置き換え](./replacements.md)」)。`terminology` の組み込みの辞書の箇所と、ほかの3つのルールは指摘ルールで、置き換え後の語・辞書の候補・正しい語を文面に入れます。textlintは、組み込みの辞書の置き換えと、候補か正しい語が1つの箇所を自動で直します。jafixは、確かめないまま語を書き換えることを避けて、指摘にします。設定を書かなければ4つとも無効で、4つを束ねるpresetの名前もありません。`[builtin]` にルールのIDのキーを書いて有効にします。

```toml
[builtin]
terminology = { terms = ["jafix", ["front[- ]end(\\w*)", "frontend$1"]] }
spelling = { skipPatterns = ["jafix", "npm", "lindera"] }
common-misspellings = true
write-good = { passive = false, whitelist = ["read-only"] }
```

4つが同じ箇所に当たれば、有効なルールがそれぞれ指摘を出します。たとえば `teh` には `spelling` と `common-misspellings` の指摘が、`pacakge` には `terminology` と `spelling` の指摘が出ます。どのルールも、本文でない箇所(裸のURL、自動リンクの文字列、定義を持つ省略形・collapsed形の参照リンクの文字列)を見ません。文字参照(`&nbsp;`・`&#160;`)の名前と数字も、語として見ません。`\` でエスケープした `&` (`\&nbsp;`)は文字参照ではなく、描画でも `&nbsp;` の文字のまま残るので、中の `nbsp` を語として見ます。

`terminology` は、技術語・ブランド・略語の表記を揃えます。`skip` の型の中にない本文の範囲へ、利用者の `terms` の項目と、組み込みの辞書の341項目を、この順に並べて当てます。大文字と小文字は区別しません。項目は、正しい表記を書いた文字列か、正規表現と置き換え後の文字列を並べた2つの文字列の配列です。文字列の項目の置き換え後の語は、小文字にして一致と等しくなる最初の項目です。配列の項目の置き換え後の文字列には、JavaScriptの `replace` と同じく `$1`・`$&` などを書けます。文頭の一致が大文字で始まるなら、置き換え後の語の先頭を大文字にします。置き換え後の語が一致と同じなら、何も出しません。先読みか後読みを持たない項目には、語の前後の条件を付けます。直前が `-`・英数字・`.` でなく、直後が空白・句読点・本文の範囲の末尾か、`’` を除くASCIIでない文字のときだけ当たります。文面は `prh` と同じ `「<一致した文字列>」を「<置き換え後>」にする` です。

- `terms` は、項目の配列か、項目の配列を書いたファイルのパスです。ファイルはJSONか、`//` と `/* */` のコメントを持つJSONで、末尾のカンマは書けません。相対パスは設定ファイルのあるディレクトリから解決し、`~/` で始まればホームディレクトリに展開します。項目の正規表現は、`i`・`m`・`u` を付けたJavaScriptの正規表現として読みます
- `skip` は、対象から外す型の名前の配列です。型の名前は `@textlint-rule/pattern` の `allowNodeTypes` と同じで、書くと既定の `["BlockQuote"]` を置き換えます
- `defaultTerms` を `false` にすると、組み込みの辞書を使いません
- `exclude` は、使わない項目を書いた文字列の配列です。文字列の項目は項目の全体と、配列の項目は1つ目の要素と比べます

`terms` のファイルは、次のように書きます。

```json
[
  // 文字列の項目は、正しい表記を書く
  "jafix",
  // 配列の項目は、正規表現と置き換え後の文字列を書く
  ["front[- ]end(\\w*)", "frontend$1"]
]
```

日本語の文書では、`terminology` の語の直後の条件で結果が変わります。jafixは、textlintの条件に、`’` を除くASCIIでない文字を足しました。`space-between-ja-and-alnum` が日本語と英数字の間の空白を消すので、直した後の文では語の直後がたいてい日本語の文字になるためです。そのため、`javascriptを使う` の `javascript` にも当たります。

`spelling` は、`dictionary-en` 4.0.0に含まれる米国英語(en_US)のHunspell辞書で英単語の綴りを確かめます。
辞書の `index.aff` と `index.dic` は改変せずバイナリに埋め込みます。
辞書を引く処理には `spellbook` 0.4.2を使います。
`spelling` が有効で、確かめる語があるときだけ辞書を1回読み込みます。

`wordDefinitionRegexp` で本文の範囲とインライン画像のalt(入れ子のリンクと画像の宛先とtitleを除く)から語を取り出し、辞書にない語を指摘します。
本文には見出し、引用、表のセル、リンクの文字列、強調や太字の中も含まれます。
指摘の範囲は語全体です。

`suggestCorrections` が `true` なら、`英語の辞書に無い語「recieve」を使っている。候補: receive、relieve、reverie` のように、文面に候補を入れます。
候補がなければ `候補は無い` と続けます。
同じ入力と設定なら、候補は毎回同じ順序です。
語の判定と候補は `spellbook` に従います。
そのため、textlintと異なる結果になることがあります([textlintとの違い](./rule-behavior.md#textlint))。

`spelling` は、識別子として書かれた語を除外します。
ASCIIの数字を含む語(`50ms`)、`_` を含む語と `\_` に接する語、2文字目以降に大文字を含む語(`GitHub`)が対象です。
ファイル名とドメイン名は、ASCIIの英数字と `_`・`-`・`.`・`/` の並びのうち、英数字の続く `.` を含むものとして除外します。
文末の `.` (`recieve.`)と日本語の文字の前の `.` (`teh.の後`)、`...` の後ろの語は、この条件に当たりません。

`/` でつながった並びは、パスや名前と普通の語の列挙を次の条件で分けます。

- 文書内のGitHubリンク先にある `owner/repo` と一致する並びは、リポジトリ名として除外します
- `/` か `.` で始まるもの、`/` で終わるもの、先頭が `owner`・`src`・`lib`・`bin`・`etc`・`usr`・`var`・`tmp`・`home`・`docs`・`topics` のものは、パスか名前として除外します
- 数字、`_`、2文字目以降の大文字を含む要素があれば、並びを除外します。`fs` で終わるファイルシステム名や `stdin`・`stdout`・`stderr` を含む並びも除外します。辞書に無い要素がハイフンを含む場合、大文字で始まる場合、3文字以下で既知の誤綴りでもない場合も、名前や略語として除外します
- それ以外は、先頭の要素が辞書の語か `common-misspellings` の一覧の誤綴りなら、普通の語の列挙として調べます。3要素以上の並びは、どれかの要素が辞書にあれば調べます。`Demo/visualizaion`・`recieve/send`・`bicubic/lighweight/real-world` の誤綴りも対象です
- 先頭が辞書にも誤綴りの一覧にも無い2要素の並びは、名前を優先して除外します。`obra/superpowers` と `uid/gid` が該当します。形だけでは名前か誤綴りかを確定できない場合の扱いです

この除外は止められません。
プロジェクトで使う技術用語や固有名詞が指摘されたら、`skipPatterns` に書いて除外できます。
次の例は、`spelling` を有効にし、列挙した語を大文字と小文字の区別なく除外します。

```toml
[builtin.spelling]
skipPatterns = [
  '/\b(?:strikethrough|profiler|bicubic|grayscale|keypoints|monospaced|Linux)\b/i',
]
```

- `language` は `"en"` だけを書けます
- `skipPatterns` の要素は、「[パターン](./configuration.md#patterns)」の書き方で書きます。本文の範囲かaltに当てた一致と重なる語は、端が接するだけでも指摘しません
- `wordDefinitionRegexp` は、`/source/flags` の形の文字列です。書いたフラグ(`i`・`m`・`s`)のまま当て、`g` の有無は結果を変えません。空の一致は語にしません
- `suggestCorrections` を `false` にすると、候補を求めず、文面に入れません

よくある誤綴りに絞るには、`[builtin]` で `common-misspellings = true` を指定します。
`spelling` を有効にしている場合は、その設定を `spelling = false` に置き換えます。

`common-misspellings` は、引用の外の本文の範囲に、誤綴りの一覧の4,310件を、語の境界(ASCIIの `\b`)の間で大文字と小文字を区別せずに当てます。語の境界では、ASCIIの英数字と `_` に加えて、大文字と小文字を区別せずに当てると `s` と `k` に一致する `ſ` (U+017F)と `K` (U+212A)も語の文字とします。同じ位置では最も長い一致を取ります。`ignore` に書いた語は、大文字と小文字を区別せずに比べ、指摘しません。文面は `よくある綴りの誤り「Teh」を使っている。正しくは「The」` で、正しい語には一致の大文字を写します。正しい語が複数ある項目は、`正しくは「a lot」か「allot」` のように、すべてを入れます。一覧は、Wikipediaのページ「Wikipedia:Lists of common misspellings/For machines」のrevision 1199637275 (`oldid=1199637275`)から作り、CC BY-SA 3.0の条件でbinaryに埋め込んでいます。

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

`so` と `thereIs` の文は、改行と `.`・`;`・`!`・`?` で区切ります。文字参照(`&amp;`)の終わりの `;` では区切りません。同じ範囲に複数の判定が当たれば1件にまとめ、`「clearly」は曖昧な語、意味を弱める語である(weasel・adverb)` のように説明をつなぎます。`whitelist` は空でない文字列の配列で、その文字列の出現と重なる指摘を出しません。大文字と小文字は区別します。
