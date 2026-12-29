# 設定仕様とエラー条件

基本の書き方は[設定とプリセット](../guides/configuration.md)にあります。

## パターン記法 {#patterns}

`allow`・`allows`・`skipPatterns`や`[filters]`の`allowlist`には文字列または`/source/flags`形式のJavaScript正規表現(`u`フラグ付き)を配列で指定します。

| 項目 | 仕様 |
| --- | --- |
| 正規表現とみなす形 | `^/(.+)/([guimysd]*)$`に一致する場合のみ(`/usr/bin`や`//`は文字列リテラル) |
| フラグ | `i`・`m`・`s`有効、`g`・`u`・`d`無視、`y`不正 |
| 使える構文 | 先読み・後読み・後方参照、`\p{sc=Han}` / `\p{Script=Han}` |
| ASCII基準の文字クラス | `\d`・`\w`・`\b`はASCIIのみ(`/\d!/`は`1!`に一致、`１!`に不一致) |
| 改行・空白 | `.`は`\r`・U+2028・U+2029に不一致、`m`付き`^`・`$`はこれらも区切り、`\s`はU+FEFFを含む |
| 不正になる記法 | Rust `regex`固有記法(`\p{Han}`・`(?i)`・`[[:alpha:]]`・`\z`)、`u`フラグで不正な退避(`\-`等)、空文字列 |

## 独自ルールの正規表現フラグ {#regex}

`custom.prh`と`custom.pattern`の正規表現は`/source/flags`形式で書きます(`custom.pattern`の`y`は不正)。

| 設定 | 判定形式 | 常に付く | 指定時のみ | 無視 |
| --- | --- | --- | --- | --- |
| `custom.prh` | `^/(.*)/([gimsuy]*)$` | `g`、`m`、`u` | `i`、`s` | `y` |
| `custom.pattern` | `^/(.+)/([guimysd]*)$` | `g`、`u` | `i`、`m`、`s` | `d` |

## 設定が不正になる条件 {#errors}

設定不正時は理由(分野名・ルールID・オプション名・パスを含む)を標準エラーへ出力して終了します(終了コード: `check`・`fix`・`rules`は2、`hook`は1)。

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

### トップレベル・`exclude`・`presets` {#errors-top-level}

- TOML構文エラー、または`presets`・`exclude`・`report-exclude`・`rules`・`filters`以外の未知キー
- `presets`に未知の名前または文字列以外の要素
- `exclude` / `report-exclude`の不正glob、または共通設定での絶対パス・`~/`・`**/`以外始まり

### `[rules]`の指定とオプションの型 {#errors-rules}

- 未知の分野・ルールID、値が`true`・`false`・表以外、未定義オプション(オプションなしルールへの表指定を含む)
- 非対応のtextlintオプション: `exclusionPatterns`・`forceAppendPeriod`・`checkFootnote`・`checkCode`・`checkImage`・`separatorChars`・`severity`・`exceptPunctuation`・`dotInIgnore`・`interval`・`intervalCap`・`linkMaxAge`・`checks`・`checkCodeComment`・`debug`・`forceCode`

| 領域 | 制約 |
| --- | --- |
| 数値オプション | `sentence.length.max`・`punctuation.comma-count.japanese.max`・`markdown.links`の`retry`/`maxRetryTime`/`maxRetryAfterTime`は0以上の整数。`comma-count.ascii.max`・`sentence.kanji-run.max`・`min_interval`・`maxLength`・`currentYear`・`concurrency`は1以上の整数 |
| 列挙値 | `countBy`は`"codeunits"`/`"codepoints"`、`preferIn*`は`""`/`"ですます"`/`"である"`、`dictionaryMode`は`"append"`/`"override"`、`prefer`は`"全角"`/`"半角"`、`lang`は`"ja"`/`"en"`、`language`は`"en"`、`space`は`"never"`/`"always"`または`"alphabets"`/`"numbers"`/`"punctuation"`配列 |
| パターン・文字 | `characters.invisible.control.allow`は1字文字列の配列、`wordDefinitionRegexp`は`/source/flags`(`y`不可)、他パターン配列は[パターン記法](#patterns)準拠 |
| 外部辞書ファイル | `expression.ai-vocabulary.words.dictionaryPath`(JSON)・`characters.hiragana.{auxiliary,adverb}.rulePath`(YAML)・`english.terminology.terms`(JSON/JSONC)の読込失敗・形式不正・`tokens`無効キー(`word_id`・`word_type`・`word_position`等)。`dictionaryMode = "override"`での`dictionaryPath`省略も不正 |
| `wording.redundancy` | `allowNodeTypes`は対応10型のみ、`dictOptions`は`dict1`〜`dict7`の`disabled`/`allows`のみ |
| `typography.brackets.adjacent` | `allowOutsideHalfParentheses = false`と`requireOutsideHalfParentheses = true`の同時指定は不正 |

### 独自ルール(`custom.prh` / `custom.pattern`) {#errors-custom}

- **`custom.prh`**: `rulePaths`・`ruleContents`両方空(`custom.prh = true`含む)、YAML読込失敗、`expected`欠落、空パターン、正規表現不正・フラグ不一致、`regexpMustEmpty`が`$1`形式外、`specs`の`from`→`to`不一致、`imports`循環
- **`custom.pattern`**: `patterns`空(`custom.pattern = true`含む)、`message`/`pattern`欠落、未知キー、`allowNodeTypes`が対応13型外、正規表現不正・`y`フラグ

### 競合する設定 {#errors-conflicts}

修正ルールと指摘ルールが逆の書き方を求めると修正ループや消えないhook指摘が生じるため、設定読み込み時に拒否します(`typography.inline-spacing`の`true`側は他ルールと競合しません)。

- **組み込みルール間の逆設定**:
  - 空白を求める`typography.spacing.boundary`(`"always"`または`"alphabets"`/`"numbers"`含む)と`typography.spacing.outer` / `typography.spacing.ascii`
  - `requireOutsideHalfParentheses = true`の`typography.brackets.adjacent`と`typography.brackets.outer`
- **組み込み修正ルールと逆の置き換え**: 利用者の置き換え(`expected`・`replace`・`terms`)の固定部分を、有効な組み込み修正ルールが書き換える場合
- **組み込み辞書ルールと逆の置き換え**: 利用者の置き換えの固定部分を、有効な辞書指摘ルール(`typography.katakana.{spelling,longVowel}`・`characters.hiragana`・`characters.number.counter`・`characters.katakana-lookalikes`・`wording.misuse`・`wording.okurigana`・`preferWords`指定の`wording.synonyms`・`english.terminology`組み込み辞書・`english.spelling.common`)が指摘する場合

### `[filters]` {#errors-filters}

- `comments`・`allowlist`以外のキー、値が`true`・`false`・表以外、未知オプション
- `disablingComment`・`enablingComment`が空文字列
- `allow`要素の[パターン記法](#patterns)不正、`allowlistConfigPaths`の読込失敗・拡張子(`.json`/`.yml`/`.yaml`)外・文字列配列以外
