# 独自ルールを作る

プロジェクト固有の表記統一や禁止表現を追加したいときは、次の2つのルールを使います。

| ルールID | 使いどころ |
| --- | --- |
| `custom.prh` | 用語辞書(YAML)で表記をまとめて統一・置き換えしたいとき |
| `custom.pattern` | 正規表現や文字列パターンで個別の指摘や置き換えを書きたいとき |

英語の用語を辞書でそろえる場合は、[english.terminology](../reference/rule-options.md#terminology)も使えます。置き換えの適用順や組み込みルールとの競合の扱いは[判定と修正の仕組み](../concepts/behavior.md#application)を参照してください。

## 辞書で表記を統一する(`custom.prh`) {#prh}

### 辞書ファイルと対象の設定 {#prh-options}

辞書ファイルのパスは`rulePaths`、辞書を直接書く場合は`ruleContents`に指定します。どちらかに辞書を1つ以上指定してください。`custom.prh = true`だけの設定は不正です。

| オプション | 指定する値と動作 |
| --- | --- |
| `rulePaths` | 空でないパス文字列の配列。相対パスは設定ファイルのあるディレクトリを基準にし、`~/`はホームディレクトリに展開します。 |
| `ruleContents` | 辞書を書いた文字列の配列。 |
| `checkLink`、`checkBlockQuote`、`checkEmphasis` | `true`にすると、それぞれリンクの文字列、引用、強調(`*x*`)を対象にします。既定値は3つとも`false`です。 |
| `checkHeader`、`checkParagraph` | `false`にすると、それぞれ見出し、段落を対象から外します。既定値は2つとも`true`です。 |

裸のURLと自動リンクの文字列は対象外です。textlint-rule-prhの`checkCodeComment`と`debug`は指定できません。

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml", "~/dict/shared.yml"]
ruleContents = ["rules:\n  - expected: JavaScript\n"]
checkBlockQuote = true
```

### 辞書のYAMLと指定できるキー {#prh-dictionary-format}

辞書はprh 6.1.0のYAMLで書きます。`expected`に置き換え後の文字列を、`pattern`に置き換え前の正規表現か文字列を書きます。

```yaml filename="dict/prh.yml"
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

`rules`の各要素には、文字列か次のキーを持つ表を書けます。文字列だけを書いた場合は、その文字列を`expected`として使います。`expected`だけのルールは、英数字の大文字・小文字と全角・半角を区別せずに当て、英数字以外の正規表現の記号は文字そのものとして扱います。

| キー | 内容 |
| --- | --- |
| `expected` | 置き換え後の文字列(必須)。`$1`から`$99`で捕捉グループを参照できます。 |
| `pattern` | 置き換え前の正規表現または文字列。文字列の配列も指定できます。 |
| `patterns` | `pattern`と同じ形式。`pattern`を省いた場合に使います。 |
| `regexpMustEmpty` | `$1`の形で番号を指定します。指定したグループが空でない一致は対象から外します。 |
| `options` | 真偽値の`wordBoundary`を指定できます。`true`の場合は、正規表現全体を`\b`で挟みます。 |
| `specs` | `from`と`to`の組の配列。辞書を読み込むときに、そのルールを`from`に当てた結果が`to`と等しいかを確かめます。 |
| `prh` | 指摘の文面に添える補足。 |

`expected`で捕捉グループを参照するときは、`$`の後ろの2桁までを1つの番号として読みます。`$01`は1番目のグループです。`$0`と捕捉グループの数を超える番号は、書いたまま残します。

`jafix variants`が生成するルールには、jafix独自の`options.jafixMatchNouns`が付きます。値が`true`のときは一覧と同じ方法で本文から名詞を取り出し、パターンを名詞全体に当てます。生成した辞書はjafixの`custom.prh`で使います。

`version`、`meta`、`targets`と未知のキーは読み飛ばします。

### 辞書の読み込み順と取り込み {#prh-imports}

jafixは`rulePaths`、`ruleContents`の順に辞書を読みます。それぞれ、配列に書いた順です。辞書に`imports`があれば、その辞書のルールを読んだ後、参照先を`imports`の順に取り込みます。

複数の辞書で`expected`が同じなら、先に読んだ辞書のルールを残します。`imports`で取り込む辞書との重複も同じです。同じ辞書の中の重複は、prh 6.1.0と同じくすべて残します。

`imports`の相対パスは、取り込む側の辞書ファイルがあるディレクトリを基準にします。`ruleContents`に書いた辞書の中では、設定ファイルのあるディレクトリを基準にします。`imports`の要素に`disableImports = true`を書くと、取り込む辞書の`imports`は読み飛ばします。`ignoreRules`は、取り込む辞書から`expected`または`pattern`の文字列が等しいルールを外します。

## 表記揺れの候補から辞書を作る {#variants}

用語をそろえるときは、まず`jafix variants docs/`でファイルをまたいで表記を集計します。たとえば「申し込み」「申込み」「申込」が併用されていれば、表記ごとの件数と出現箇所が表示されます。太字などの装飾を外し、文字参照を解いた本文で語を数えます。出現箇所は元のファイルで確認できます。コードやURLにある語は集計から外れます。

組み込みの同義語辞書で同じ語彙番号を持つ名詞を候補にまとめます。形態素解析で複数の語に分かれた表記も、辞書にあり、名詞として使われる箇所は数えます。辞書にない名詞にも、漢字の並びと読みが同じ表記や、長音符だけが異なるカタカナ表記を探します。たとえば「ユーザーID」と「ユーザID」は候補にまとまります。末尾の英数字は全角も含め、そのまま比較します。「確率」と「確立」のような同音異義語や、「ユーザー識別子」のように文脈で意味を確認する必要がある語は、この推定の対象外です。

一覧で出現箇所を確認してから、採用する表記を`--prefer`で、置き換える表記を`--replace`で指定します。たとえば「申込」だけを「申し込み」にそろえる辞書は、次のように作れます。

```sh
mkdir -p dict
jafix variants docs/ --prefer 申し込み --replace 申込 > dict/prh.yml
```

辞書を`rulePaths`に登録します。選んだ表記と名詞全体が一致する箇所を置き換えます。語の途中に装飾などの記号がある箇所は、記号を保つため置き換えの対象から外れます。引用や強調などへの適用は[`custom.prh`の設定](#prh-options)に従います。`jafix fix --dry-run --show-diff docs/guide.md`で置き換えを確認できます。

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml"]
```

## パターンで指摘・置き換えする(`custom.pattern`) {#textlint-rule-pattern}

### パターンのキーと対象範囲 {#pattern-options}

`patterns`に、パターンと指摘の文面を持つ表を1つ以上書きます。

| キー | 内容 |
| --- | --- |
| `message` | 指摘の文面に使う空でない文字列(必須)。 |
| `pattern` | 本文と比べる空でない文字列(必須)。 |
| `replace` | 置き換え後の文字列。`""`を指定すると一致を削除します。 |
| `allows` | 一致した文字列を指摘から外すパターンの配列。 |
| `allowNodeTypes` | この要素の対象から外す型の名前の配列。 |

`replace`を持つ要素は修正になります。`$1`から`$9`で捕捉グループを参照でき、参加しなかったグループと存在しない番号は書いたまま残します。`replace`を省いた要素は指摘になります。

`allowNodeTypes`には、`Paragraph`、`Header`、`BlockQuote`、`List`、`ListItem`、`Table`、`TableRow`、`TableCell`、`Emphasis`、`Strong`、`Delete`、`Link`、`LinkReference`を書けます。配列の要素ごとに、指定した型を除く本文を調べます。

### 日付の置き換えとTODOの指摘の例 {#pattern-examples}

```toml filename=".jafix.toml"
[[rules.custom.pattern.patterns]]
message = "日付はYYYY-MM-DDで書く"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
allows = ["/1000/01/01/"]
allowNodeTypes = ["BlockQuote"]

[[rules.custom.pattern.patterns]]
message = "TODOを残さない"
pattern = "/TODO:/i"
```

正規表現のフラグや記法の詳細は[設定仕様とエラー条件](../reference/config.md#regex)を参照してください。
