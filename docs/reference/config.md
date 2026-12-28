# 設定仕様とエラー条件

設定ファイル(`.jafix.toml` / `config.toml`)のパターン記法、正規表現のフラグ、設定が不正になる条件をまとめます。基本的な書き方は[設定とプリセット](../guides/configuration.md)を参照してください。

## パターン記法 {#patterns}

ルールの`allow`・`allows`・`skipPatterns`や`[filters]`の`allowlist`には文字列または`/source/flags`形式の正規表現を配列で指定します。正規表現はJavaScriptの正規表現(`u`フラグ付き)として解釈します。

| 項目 | 仕様 |
| --- | --- |
| 正規表現とみなす形 | `^/(.+)/([guimysd]*)$`に一致する場合のみ(`/usr/bin`や`//`は文字列そのもの) |
| 使用できるフラグ | `i`・`m`・`s`が有効。`g`・`u`・`d`は無視。`y`は不正 |
| 使える構文 | 先読み・後読み・後方参照、`\p{sc=Han}` / `\p{Script=Han}` |
| ASCII基準の文字クラス | `\d`・`\w`・`\b`はASCIIのみ対象(`/\d!/`は`1!`に一致し`１!`に不一致) |
| 改行・空白 | `.`は`\r`・U+2028・U+2029に不一致、`m`付きの`^`・`$`はこれらも区切り、`\s`はU+FEFFを含む |
| 不正になる記法 | Rust `regex`固有記法(`\p{Han}`・`(?i)`・`[[:alpha:]]`・`\z`)、`u`フラグで不正な退避(`\-`等)、空文字列 |

## 独自ルールの正規表現フラグ {#regex}

`custom.prh`と`custom.pattern`の正規表現は`/source/flags`で書きます。

| 設定 | 正規表現を見分ける形 | 常に付く | 書いたときに付く | 無視する |
| --- | --- | --- | --- | --- |
| `custom.prh` | `^/(.*)/([gimsuy]*)$` | `g`、`m`、`u` | `i`、`s` | `y` |
| `custom.pattern` | `^/(.+)/([guimysd]*)$` | `g`、`u` | `i`、`m`、`s` | `d` |

`custom.pattern`に`y`を指定すると設定が不正になります。

## 設定が不正になる条件 {#errors}

設定に誤りがあると理由を標準エラーに出力して終了します(終了コードは`check`・`fix`・`rules`が2、`hook`が1)。理由には該当する分野名・ルールID・オプション名・ファイルパスが含まれます。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

### トップレベル・`exclude`・`presets` {#errors-top-level}

- TOML構文エラー、または`presets`・`exclude`・`report-exclude`・`rules`・`filters`以外の未知のキーがある。
- `presets`に未知の名前または文字列以外の要素がある。
- `exclude` / `report-exclude`がglobとして不正、または共通設定で絶対パス・`~/`・`**/`以外から始まるパターンを指定した。

### `[rules]`の指定とオプションの型 {#errors-rules}

- `[rules]`に未知の分野・ルールIDがある、または値が`true`・`false`・表以外。
- そのルールに存在しないオプションを書いた(オプションを持たないルールに表を書いた場合を含む)。
- jafix非対応のtextlintオプションを書いた: `exclusionPatterns`・`forceAppendPeriod`・`checkFootnote`・`checkCode`・`checkImage`・`separatorChars`・`severity`・`exceptPunctuation`・`dotInIgnore`・`interval`・`intervalCap`・`linkMaxAge`・`checks`・`checkCodeComment`・`debug`・`forceCode`。

主な型・値・ファイル制約は次のとおりです。

| ルール・領域 | 制約 |
| --- | --- |
| 数値オプション | `sentence.length.max`・`punctuation.comma-count.japanese.max`・`markdown.links`の`retry`/`maxRetryTime`/`maxRetryAfterTime`は0以上の整数。`comma-count.ascii.max`・`sentence.kanji-run.max`・`min_interval`・`maxLength`・`currentYear`・`concurrency`は1以上の整数 |
| 列挙値 | `countBy`は`"codeunits"`/`"codepoints"`、`preferIn*`は`""`/`"ですます"`/`"である"`、`dictionaryMode`は`"append"`/`"override"`、`prefer`は`"全角"`/`"半角"`、`lang`は`"ja"`/`"en"`、`language`は`"en"`、`space`は`"never"`/`"always"`または`"alphabets"`/`"numbers"`/`"punctuation"`の配列 |
| パターン・文字 | `characters.invisible.control.allow`は1字だけの文字列の配列、`wordDefinitionRegexp`は`/source/flags`形式(`y`不可)、その他パターン配列は[パターン記法](#patterns)に準拠 |
| 外部辞書ファイル | `expression.ai-vocabulary.words.dictionaryPath`(JSON)・`characters.hiragana.{auxiliary,adverb}.rulePath`(YAML)・`english.terminology.terms`(JSON/JSONC)が読めない、形式不正、または`tokens`に無効キー(`word_id`・`word_type`・`word_position`等)を含む。`dictionaryMode = "override"`で`dictionaryPath`省略も不正 |
| `wording.redundancy` | `allowNodeTypes`は対応10型のみ、`dictOptions`は`dict1`〜`dict6`キーで`disabled`/`allows`のみ |
| `typography.brackets.adjacent` | `allowOutsideHalfParentheses = false`と`requireOutsideHalfParentheses = true`の同時指定は不正 |

### 独自ルール(`custom.prh` / `custom.pattern`) {#errors-custom}

- **`custom.prh`**: `rulePaths`と`ruleContents`がどちらも空(`custom.prh = true`を含む)、YAML読み込み失敗、`expected`欠落、空パターン、正規表現不正・フラグ不一致、`regexpMustEmpty`が`$1`形式でない、`specs`の`from`→`to`不一致、`imports`の循環。
- **`custom.pattern`**: `patterns`が空(`custom.pattern = true`を含む)、`message`または`pattern`欠落、未知のキー、`allowNodeTypes`が対応13型以外、正規表現不正または`y`フラグ指定。

### 競合する設定 {#errors-conflicts}

修正ルールと指摘ルールが互いに逆の書き方を求めると、hookの指摘が消えず修正ループも止まらないため不正にします(`typography.inline-spacing`の`true`側は他ルールと競合しません)。

- **組み込みルール同士の逆設定**:
  - 空白を求める`typography.spacing.boundary`(`"always"`または`"alphabets"`/`"numbers"`を含む)と`typography.spacing.outer`または`typography.spacing.ascii`
  - `requireOutsideHalfParentheses = true`の`typography.brackets.adjacent`と`typography.brackets.outer`
  - `prefer = "全角"`の`typography.alphabet-width.preferWidth`と`typography.alphabet-width.half`
- **組み込み修正ルールと逆の置き換え**: 利用者の置き換え(`expected`・`replace`・`terms`)の固定部分を、有効な組み込み修正ルールが書き換える場合。
- **組み込み辞書ルールと逆の置き換え**: 利用者の置き換えの固定部分を、有効な辞書指摘ルール(`typography.katakana.{spelling,longVowel}`・`characters.hiragana`・`characters.number.counter`・`characters.katakana-lookalikes`・`wording.misuse`・`wording.okurigana`・`preferWords`指定の`wording.synonyms`・`english.terminology`組み込み辞書・`english.spelling.common`)が指摘する場合。

### `[filters]` {#errors-filters}

- `comments`・`allowlist`以外のキー、値が`true`・`false`・表以外、または未知のオプションがある。
- `disablingComment`・`enablingComment`が空文字列。
- `allow`の要素が[パターン記法](#patterns)として不正、または`allowlistConfigPaths`のファイルを読めない・拡張子が`.json`/`.yml`/`.yaml`以外・文字列配列でない。
