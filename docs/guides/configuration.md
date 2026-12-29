# 設定とプリセット

設定ファイルがない場合、[既定の7ルール](#defaults)が有効になります。変更にはTOML形式の設定ファイルを使います([設定ファイルを作る](./config-builder.mdx)でGUI生成も可)。

## 設定ファイルの場所 {#files}

| 種類             | パス                          | 用途                             |
| ---------------- | ----------------------------- | -------------------------------- |
| 共通設定         | `~/.config/jafix/config.toml` | 複数プロジェクト共通の設定       |
| プロジェクト設定 | `.jafix.toml`                 | プロジェクト固有のルール・除外設定 |

`XDG_CONFIG_HOME`が空でない場合、共通設定は`$XDG_CONFIG_HOME/jafix/config.toml`を使います。

プロジェクト設定は、対象ファイルの実体があるディレクトリ(標準入力時はカレントディレクトリ)から親へたどり、最初に見つかった`.jafix.toml`を使います(`.git`のあるディレクトリが上限)。1回の実行で複数プロジェクトのファイルを渡しても、ファイルごとに対応する設定を適用します。

## 優先順位 {#precedence}

既定値 → 共通設定 → プロジェクト設定の順に上書きします。各ファイル内では`presets`を左から順に適用し、最後に`[rules]`を適用します。プロジェクト設定の`presets`は共通設定の個別指定も上書きします。

| 項目                          | 上書きの単位                                                 |
| ----------------------------- | ------------------------------------------------------------ |
| `presets` | 指定したプリセットが扱う判定項目ごと |
| `[rules]`と`[filters]`    | ルールまたはfilterごと。未指定の項目は引き継ぐ     |
| ルールとfilterのオプション    | 表全体。省略したオプションは既定値に戻る |
| `exclude`と`report-exclude` | 一覧ごと(空にするには`[]`を指定)                             |

設定内の相対パス(辞書ファイル等)は、その設定ファイルのあるディレクトリ基準で解決し、`~/`はホームディレクトリに展開します。設定ファイルがどちらもなければファイル除外はせず、2つのfilterも無効です。

次の例ではプロジェクト設定で`max`を省略しているため`sentence.length`の上限は既定値の100に戻り、`typography.brackets`は共通設定を引き継いで無効のままになります。

```toml filename="~/.config/jafix/config.toml"
[rules]
sentence.length = { max = 120 }
typography.brackets = false
```

```toml filename=".jafix.toml"
[rules]
sentence.length = { countBy = "codepoints" }
```

## 既定の7ルール {#defaults}

| ルールID                       | 種類       | 内容                                                             |
| ------------------------------ | ---------- | ---------------------------------------------------------------- |
| `typography.brackets` | 修正と指摘 | 丸括弧を半角化、日本語と括弧間の空白削除、閉じ忘れの指摘 |
| `typography.spacing`   | 修正       | 日本語と半角英数字間の空白削除                           |
| `characters.kangxi-radicals`           | 修正       | 康熙部首を対応する漢字へ変換                             |
| `characters.normalization`                       | 修正と指摘 | 分離した濁点・半濁点の合成。合成不能な組み合わせの指摘 |
| `characters.invisible` | 修正 | 制御文字とゼロ幅スペースの削除 |
| `sentence.successive-word`        | 指摘       | 同じ語の連続                                             |
| `markdown.date-weekday-mismatch`        | 指摘       | 日付と曜日の食い違い                                     |

「修正」は`jafix fix`・hookが書き換えるルール、「指摘」は報告のみのルールです。

## プリセット {#presets}

トップレベルの`presets`に用途別の配列を指定します。各プリセットは対象項目を既定オプションで有効にします(重複する項目は1回だけ実行)。省略または`[]`なら前の設定を引き継ぎます。

| プリセット | 用途と判定内容 | 既定を含む有効ルール数 |
| --- | --- | ---: |
| 指定なし | 既定の校正 | 7 |
| `standard` | 一般文向け(文の長さ、文体混在、読点数、語句の誤用) | 11 |
| `technical` | 技術文書向け(`standard`に加え数字表記、句点、助詞の重複、冗長表現など) | 22 |
| `anti-ai-slop` | [下書きの残り、定型句、AI語、箇条書きの装飾](../rules/index.md#anti-ai-slop) | 11 |
| `readability` | [修飾の長さ、述語数、文字種比率、指示語、段落の書き出し](../reference/rule-options.md#readability) | 14 |

```toml filename=".jafix.toml"
# 技術文書 + AI表現チェックを有効化し、文長上限を120文字へ変更(計26ルール有効)
presets = ["technical", "anti-ai-slop"]

[rules]
sentence.length = { max = 120 }
```

各プリセットが有効にする判定項目は[判定ごとの設定キー](../reference/rule-options.md#groups)にあります。英語など1分野をまとめて有効にするには`[rules]`に`english = true`と書きます。

## 分野やルールごとの設定 {#rules}

ルールIDは「分野.ルール」の2階層です(`[rules]`直下、または`[rules.<分野>]`配下に記述)。

| 値              | 意味                           |
| --------------- | ------------------------------ |
| `true`          | 既定オプションで有効化         |
| `false`         | 無効化                         |
| `{ max = 120 }` | オプション指定で有効化         |

複数の判定を持つルールに表を指定する(ドット区切りキーを含む)と、[表に書いた項目](../reference/rule-options.md#groups)だけが有効になり、省略した項目は既定やプリセットで有効でも無効になります。分野単位の`true` / `false`と同じファイル内で表を併用できません。`custom.prh`と`custom.pattern`は辞書やパターンを個別に指定します。

```toml
[rules]
typography.brackets = { prefer = "全角", outer = true, sentence = true } # 省略項目は無効になる
typography.spacing = true
english.spelling.common = true
sentence.length = { max = 120, countBy = "codepoints" }
sentence.kanji-run = { allow = ["情報処理推進機構"] }
wording.redundancy = { dictOptions = { dict5 = { disabled = true } } }

[rules.expression]
ai-vocabulary = true
boilerplate = true
```

無効にしたルールは`check`・`fix`・hookのいずれでも動作しません。`typography.spacing.outer`と`typography.brackets.outer`を無効にすると見出し内の空白指摘も止まります。

## 設定が不正なとき {#errors}

未定義キーや競合設定などがあると、理由を標準エラーに出力して終了コード2で終了します(hookでは1)。条件一覧は[設定仕様とエラー条件](../reference/config.md#errors)にあります。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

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

## 関連ページ {#more}

- [独自ルールを作る(`custom.prh`・`custom.pattern`)](./custom-rules.md)
- [ルール一覧](../rules/index.md)
- [ルールのオプション](../reference/rule-options.md)
- [置き換えの適用順と競合](../concepts/behavior.md#application)
