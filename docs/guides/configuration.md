# 設定とプリセット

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
[標準入力](./usage.md#stdin)を校正するときは、カレントディレクトリから同じように探します。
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
| `readability` | [修飾の長さ、述語の数、文字種の比率、指示語、段落の書き出し](../reference/rule-options.md#readability)を確認 | 14 |

次の例では技術文書の校正とAI表現のチェックを組み合わせ、文の長さの上限を120文字に変更します。ほかに設定がなければ、26ルールが有効になります。

```toml filename=".jafix.toml"
presets = ["technical", "anti-ai-slop"]

[rules]
sentence.length = { max = 120 }
```

`technical`は19ルールの23項目を有効にします。うち4ルールは既定の7ルールと重なるため、合計は22ルールです。ルール内のどの項目を選ぶかは[判定ごとの設定キー](../reference/rule-options.md#groups)で確認できます。英語のように1分野をまとめて有効にするには`[rules]`に`english = true`と書きます。

## 分野やルールごとの設定 {#rules}

[ルール一覧](../rules/index.md)、指摘、無効化コメントでは「分野.ルール」の形で同じIDを使います。`[rules]`に`typography.brackets`と書くか、次のように分野を見出しにしてルール名を書きます。複数の判定をまとめたルールに表を指定すると、[表に書いた項目](../reference/rule-options.md#groups)だけが有効になります。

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

jafixは設定に誤りがあると、理由を標準エラーに表示して終了コード2を返します(hookでは終了コード1)。
未定義のキーや、同じ箇所に空白の追加と削除を求める設定はエラーになります。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

不正と判定される条件の一覧と競合ルールは[設定仕様とエラー条件](../reference/config.md#errors)を参照してください。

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

- [独自ルールを作る(`custom.prh`・`custom.pattern`)](./custom-rules.md)
- [ルールIDと内容を調べる](../rules/index.md)
- [ルールのオプションと既定値を調べる](../reference/rule-options.md)
- [置き換えの適用順と競合を確認する](../concepts/behavior.md#application)
