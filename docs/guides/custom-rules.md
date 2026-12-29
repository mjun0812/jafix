# 独自ルールを作る

プロジェクト固有の表記統一や禁止表現には次の2ルールを使います。

| ルールID | 用途 |
| --- | --- |
| `custom.prh` | prh YAML辞書による用語の表記統一・置き換え |
| `custom.pattern` | 正規表現・文字列パターンによる個別の指摘・置き換え |

英語用語の辞書統一には[`english.terminology`](../reference/rule-options.md#terminology)も使えます。置き換えの適用順と競合は[判定と修正の仕組み](../concepts/behavior.md#application)にあります。

## 辞書で表記を統一する(`custom.prh`) {#prh}

### 辞書ファイルと対象の設定 {#prh-options}

`rulePaths`または`ruleContents`に辞書を1つ以上指定します(`custom.prh = true`のみは不正)。

| オプション | 指定値と動作 |
| --- | --- |
| `rulePaths` | 空でないパス文字列の配列(相対パスは設定ファイル基準、`~/`展開対応) |
| `ruleContents` | YAML辞書文字列の配列 |
| `checkLink`、`checkBlockQuote`、`checkEmphasis` | `true`でリンク文字列、引用、強調(`*x*`)を対象に含める(既定`false`) |
| `checkHeader`、`checkParagraph` | `false`で見出し、段落を対象外にする(既定`true`) |

裸URLと自動リンク文字列は対象外です。textlint-rule-prhの`checkCodeComment`と`debug`は非対応です。

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml", "~/dict/shared.yml"]
ruleContents = ["rules:\n  - expected: JavaScript\n"]
checkBlockQuote = true
```

### 辞書のYAMLと指定できるキー {#prh-dictionary-format}

辞書はprh 6.1.0互換のYAMLです。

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

`rules`の各要素には文字列または以下のキーを持つ表を書きます。文字列のみの場合は`expected`として扱い、英数字の大文字・小文字と全角・半角を区別せず当て、英数字以外の正規表現記号は文字リテラルとして扱います。

| キー | 内容 |
| --- | --- |
| `expected` | 置き換え後の文字列(必須)。`$1`〜`$99`で捕捉グループを参照可 |
| `pattern` | 置き換え前の正規表現または文字列(配列可) |
| `patterns` | `pattern`省略時に使う同形式の指定 |
| `regexpMustEmpty` | `$1`形式で番号を指定。そのグループが空でない一致を除外 |
| `options` | `wordBoundary = true`で正規表現全体を`\b`で挟む |
| `specs` | `from`/`to`の組の配列。辞書読み込み時に変換結果を検証 |
| `prh` | 指摘文面に添える補足 |

捕捉グループは`$`直後の2桁までを番号として解釈します(`$01`は1番目)。`$0`とグループ数を超える番号はそのまま残ります。

`jafix variants`が生成するルールにはjafix独自の`options.jafixMatchNouns = true`が付き、一覧と同じ名詞抽出でパターンを名詞全体に当てます。`version`、`meta`、`targets`と未知キーは無視します。

### 辞書の読み込み順と取り込み {#prh-imports}

`rulePaths`、`ruleContents`の順に配列の並びで読み込み、各辞書の`imports`はその辞書のルールを読み込んだ後、順に取り込みます。

- 複数辞書間(および`imports`間)で`expected`が重複した場合、先に読んだルールを残します。同一辞書内の重複はprh 6.1.0と同様にすべて残します。
- `imports`の相対パスは取り込む側の辞書ファイル基準(`ruleContents`内は設定ファイル基準)で解決します。
- `imports`要素に`disableImports = true`を付けると取り込み先の`imports`を無視します。`ignoreRules`は`expected`または`pattern`が一致するルールを取り込み対象から外します。

## 表記揺れの候補から辞書を作る {#variants}

`jafix variants docs/`で複数ファイルにまたがる表記揺れ(例: 「申し込み」「申込み」「申込」)の件数と出現箇所を集計します。装飾を外し文字参照を解いた本文で数え、コードとURLは除外します。

- 組み込み同義語辞書で同じ語彙番号の名詞(形態素解析で分割される表記を含む)をグループ化します。
- 未登録名詞も漢字列・読みが同じ表記や長音符のみ異なるカタカナ表記(例: 「ユーザーID」と「ユーザID」)をまとめます(末尾英数字は全角を含めそのまま比較)。同音異義語(「確率」「確立」等)や文脈依存の語は対象外です。

確認後、採用表記を`--prefer`、置換対象を`--replace`で指定してprh辞書を出力します。

```sh
jafix variants docs/ --prefer 申し込み --replace 申込 > dict/prh.yml
```

生成した辞書を`rulePaths`へ登録します。名詞全体が一致する箇所を置き換え、途中に装飾記号を含む箇所は記号保護のためスキップします。適用範囲は[`custom.prh`の設定](#prh-options)に従います。`jafix fix --dry-run --show-diff docs/guide.md`で差分を確認できます。

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml"]
```

## パターンで指摘・置き換えする(`custom.pattern`) {#textlint-rule-pattern}

### パターンのキーと対象範囲 {#pattern-options}

`patterns`に1つ以上の表を指定します。`replace`があれば修正、省略すれば指摘になります(`$1`〜`$9`で捕捉グループ参照可。未参加・範囲外の番号はそのまま残る)。

| キー | 内容 |
| --- | --- |
| `message` | 指摘文面(空でない文字列、必須) |
| `pattern` | 比較するパターン(空でない文字列、必須) |
| `replace` | 置き換え後の文字列(`""`で一致を削除) |
| `allows` | 除外パターンの配列 |
| `allowNodeTypes` | 対象外のノード型名の配列 |

`allowNodeTypes`の指定可能値: `Paragraph`、`Header`、`BlockQuote`、`List`、`ListItem`、`Table`、`TableRow`、`TableCell`、`Emphasis`、`Strong`、`Delete`、`Link`、`LinkReference`。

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

正規表現のフラグ仕様は[設定仕様とエラー条件](../reference/config.md#regex)にあります。
