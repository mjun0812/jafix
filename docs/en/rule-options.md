# Rule options

Set options under `[builtin]`. Each rule links to its option reference in Japanese. [Configuration syntax](./configuration.md#rules) · [Rule list](./rules.md) · [Rule examples](./rule-examples.mdx)

## Grouped rules and former IDs {#groups}

Set a rule to `true` to enable all its checks or `false` to disable them. A table selects only the listed checks, replacing any selection from presets or global settings. This example checks only code and links.

```toml
[builtin]
ja-inline-spacing = { code = true, link = true }
```

`jafix rules` shows a rule as enabled if any check is enabled. Findings and disable comments use the rule ID before the first dot. Disabling `ja-inline-spacing` in a comment excludes both code and links.

When checks overlap, sentence-level bracket checks and part-of-speech suggestions take precedence. Prohibited exclamation and question marks receive no additional width or spacing suggestions.

| Setting | Former ID | Enabled by | Check |
| --- | --- | --- | --- |
| `ja-alnum-spacing.outer` | `space-between-ja-and-alnum` | Default | Removes spaces between Japanese characters and half-width alphanumerics |
| `ja-alnum-spacing.boundary` | `ja-space-between-half-and-full-width` | `preset-ja-spacing` | Removes spaces between full-width characters and half-width letters or digits, or reports missing spaces, depending on the setting |
| `ja-alnum-spacing.ascii` | `3.1.1.全角文字と半角文字の間` | `preset-jtf-style` | Removes half-width spaces between Japanese characters and half-width letters or digits |
| `ja-paren-spacing.outer` | `space-between-ja-and-paren` | Default | Removes spaces between Japanese characters and parentheses |
| `ja-paren-spacing.brackets` | `ja-no-space-around-parentheses` | `preset-ja-spacing` | Removes spaces inside and outside the brackets covered by the rule |
| `ja-paren-spacing.all` | `3.3.かっこ類と隣接する文字の間のスペースの有無` | `preset-jtf-style` | Removes spaces inside and outside brackets. An option can require spaces outside half-width parentheses |
| `ja-inline-spacing.code` | `ja-space-around-code` | `preset-ja-spacing` | Checks spaces before and after inline code next to Japanese characters, using separate settings for each side |
| `ja-inline-spacing.emphasis` | `ja-space-around-emphasis` | - | Checks spaces before and after emphasis next to Japanese characters, using separate settings for each side |
| `ja-inline-spacing.link` | `ja-space-around-link` | `preset-ja-spacing` | Checks spaces before and after links next to Japanese characters, using separate settings for each side |
| `ja-inline-spacing.strong` | `ja-space-around-strong` | - | Checks spaces before and after bold text next to Japanese characters, using separate settings for each side |
| `ja-sentence-marks.prohibit` | `no-exclamation-question-mark` | `preset-ja-technical-writing` | Flags exclamation and question marks |
| `ja-sentence-marks.afterExclamation` | `ja-space-after-exclamation` | `preset-ja-spacing` | Flags a half-width space after a full-width exclamation mark when another sentence follows |
| `ja-sentence-marks.afterQuestion` | `ja-space-after-question` | `preset-ja-spacing` | Flags a half-width space after a full-width question mark when another sentence follows |
| `ja-sentence-marks.exclamation` | `4.2.1.感嘆符(！)` | `preset-jtf-style` | Flags half-width exclamation marks in Japanese prose and half-width spaces after sentence-ending full-width exclamation marks |
| `ja-sentence-marks.question` | `4.2.2.疑問符(？)` | `preset-jtf-style` | Flags half-width question marks in Japanese prose and half-width spaces after sentence-ending full-width question marks |
| `ja-pairs.sentence` | `no-unmatched-pair` | Default, `preset-ja-technical-writing` | Flags unmatched brackets and quotation marks |
| `ja-pairs.quotes` | `4.3.3.かぎかっこ「」` | `preset-jtf-style` | Flags unmatched Japanese corner brackets within a paragraph |
| `ja-pairs.doubleQuotes` | `4.3.4.二重かぎかっこ『』` | `preset-jtf-style` | Flags unmatched double corner brackets within a paragraph |
| `ja-pairs.asciiQuotes` | `4.3.5.二重引用符` | `preset-jtf-style` | Flags an odd number of ASCII double quotation marks in a paragraph |
| `ja-pairs.braces` | `4.3.6.中かっこ{ }` | `preset-jtf-style` | Flags unmatched braces within a paragraph |
| `ja-pairs.angles` | `4.3.7.山かっこ<>` | `preset-jtf-style` | Flags unmatched angle brackets within a paragraph, excluding arrows and operators such as `<=` |
| `ja-style.consistency` | `no-mix-dearu-desumasu` | `preset-ja-technical-writing` | Flags mixtures of polite and plain styles separately in headings, prose, and lists |
| `ja-style.body` | `1.1.1.本文` | `preset-jtf-style` | Counts polite and plain forms in prose and flags the less frequent style when they are mixed |
| `ja-style.list` | `1.1.3.箇条書き` | `preset-jtf-style` | Flags inconsistent use of final Japanese full stops or mixed writing styles across list items |
| `ja-style.caption` | `1.1.5.図表のキャプション` | `preset-jtf-style` | Flags a mixture of polite and plain styles in image alt text |
| `ja-hiragana.auxiliary` | `ja-hiragana-hojodoushi` | - | Flags auxiliary verbs written in kanji, such as `致し` in `お願い致します` |
| `ja-hiragana.noun` | `ja-keishikimeishi` | - | Flags formal nouns written in kanji, with options to exclude `ほう` and `うえ` |
| `ja-hiragana.adverb` | `ja-hiragana-fukushi` | - | Flags kanji spellings of adverbs normally written in hiragana, such as `既に` |
| `ja-hiragana.pronoun` | `ja-hiragana-daimeishi` | - | Flags kanji spellings of pronouns normally written in hiragana, such as `何処` |
| `ja-hiragana.dictionary` | `2.2.1.ひらがなと漢字の使い分け` | - | Flags kanji spellings such as `予め` where the dictionary calls for hiragana |
| `ja-dash.decoration` | `yomiyasu-dash-decoration` | - | Flags dashes such as `——` used for asides or a trailing effect |
| `ja-dash.insertion` | `yomiyasu-dash-insertion` | - | Flags asides set off between dashes, such as `今日——正確には昨日——` |
| `ja-dash.listEnding` | `yomiyasu-dash-list-ending` | - | Flags sentences that end a list of nouns with a dash, such as `速さ、軽さ、静けさ──。` |
| `ja-dash.character` | `4.2.9.ダッシュ(-)` | `preset-jtf-style` | Flags dashes from U+2012 through U+2015 in Japanese prose |
| `draft-residue.instruction` | `yomiyasu-instruction-residue` | `preset-anti-ai-slop` | Flags writing instructions left in the prose and scope exclusions without a reference |
| `draft-residue.placeholder` | `yomiyasu-placeholder-residue` | `preset-anti-ai-slop` | Flags placeholders left in prose: `〇〇`, `XXX`, `[ここに…]`, and `【要確認】` |
| `draft-residue.chat` | `yomiyasu-chat-response` | `preset-anti-ai-slop` | Flags stock chat replies left in prose, such as `ご質問ありがとうございます` |
| `ja-comma-count.ascii` | `max-comma` | `preset-ja-technical-writing` | Flags sentences with too many ASCII commas |
| `ja-comma-count.japanese` | `max-ten` | `preset-ja-technical-writing` | Flags sentences with too many Japanese commas |
| `alphabet-width.preferWidth` | `no-mixed-zenkaku-and-hankaku-alphabet` | - | Standardizes Latin letters to the configured half-width or full-width form |
| `alphabet-width.half` | `2.1.9.アルファベット` | `preset-jtf-style` | Converts full-width Latin letters to half-width |
| `ja-katakana.width` | `no-hankaku-kana` | `preset-ja-technical-writing` | Converts half-width kana to full-width kana |
| `ja-katakana.spelling` | `2.1.5.カタカナ` | - | Converts half-width kana to full-width and flags listed katakana spellings |
| `ja-katakana.middleDot` | `4.2.4.中黒(・)` | `preset-jtf-style` | Converts half-width middle dots to full-width |

## Technical writing {#technical-writing}

### `sentence-length` {#sentence-length}

[Options and defaults](../rule-options.md#sentence-length)

### `ja-comma-count.ascii` {#ja-comma-count-ascii}

[Options and defaults](../rule-options.md#ja-comma-count-ascii)

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

[Options and defaults](../rule-options.md#max-kanji-continuous-len)

### `ja-no-mixed-period` {#ja-no-mixed-period}

[Options and defaults](../rule-options.md#ja-no-mixed-period)

### `no-invalid-control-character` {#no-invalid-control-character}

[Options and defaults](../rule-options.md#no-invalid-control-character)

### `ja-sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

[Options and defaults](../rule-options.md#ja-sentence-marks-prohibit)

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

[Options and defaults](../rule-options.md#ja-unnatural-alphabet)

### `ja-comma-count.japanese` {#ja-comma-count-japanese}

[Options and defaults](../rule-options.md#ja-comma-count-japanese)

### `no-doubled-joshi` {#no-doubled-joshi}

[Options and defaults](../rule-options.md#no-doubled-joshi)

### `ja-style.consistency` {#ja-style-consistency}

[Options and defaults](../rule-options.md#ja-style-consistency)

### `ja-no-successive-word` {#ja-no-successive-word}

[Options and defaults](../rule-options.md#ja-no-successive-word)

### `ja-no-redundant-expression` {#ja-no-redundant-expression}

[Options and defaults](../rule-options.md#ja-no-redundant-expression)

## AI writing {#ai-writing-options}

### `no-ai-list-formatting` {#no-ai-list-formatting}

[Options and defaults](../rule-options.md#no-ai-list-formatting)

### `no-ai-hype-expressions` {#no-ai-hype-expressions}

[Options and defaults](../rule-options.md#no-ai-hype-expressions)

### `no-ai-emphasis-patterns` {#no-ai-emphasis-patterns}

[Options and defaults](../rule-options.md#no-ai-emphasis-patterns)

### `no-ai-colon-continuation` {#no-ai-colon-continuation}

[Options and defaults](../rule-options.md#no-ai-colon-continuation)

### `ai-tech-writing-guideline` {#ai-tech-writing-guideline}

[Options and defaults](../rule-options.md#ai-tech-writing-guideline)

### `no-ai-words` {#no-ai-words}

[Options and defaults](../rule-options.md#no-ai-words)

### `no-short-topic-comma` {#no-short-topic-comma}

[Options and defaults](../rule-options.md#no-short-topic-comma)

## Spacing and character forms {#spacing}

### `ja-alnum-spacing.boundary` {#ja-alnum-spacing-boundary}

[Options and defaults](../rule-options.md#ja-alnum-spacing-boundary)

### `ja-inline-spacing.code` {#ja-inline-spacing-code}

[Options and defaults](../rule-options.md#ja-inline-spacing-code)

### `ja-inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

[Options and defaults](../rule-options.md#ja-inline-spacing-emphasis)

### `ja-inline-spacing.link` {#ja-inline-spacing-link}

[Options and defaults](../rule-options.md#ja-inline-spacing-link)

### `ja-inline-spacing.strong` {#ja-inline-spacing-strong}

[Options and defaults](../rule-options.md#ja-inline-spacing-strong)

### `alphabet-width.preferWidth` {#alphabet-width-preferWidth}

[Options and defaults](../rule-options.md#alphabet-width-preferWidth)

## JTF style guide {#jtf-style}

### `ja-paren-spacing.all` {#3.3}

[Options and defaults](../rule-options.md#3.3)

## Hiragana and synonyms {#japanese-wording}

### `ja-hiragana.auxiliary` {#ja-hiragana-auxiliary}

[Options and defaults](../rule-options.md#ja-hiragana-auxiliary)

### `ja-hiragana.noun` {#ja-hiragana-noun}

[Options and defaults](../rule-options.md#ja-hiragana-noun)

### `ja-hiragana.adverb` {#ja-hiragana-adverb}

[Options and defaults](../rule-options.md#ja-hiragana-adverb)

### `@textlint-ja/no-synonyms` {#textlint-ja-no-synonyms}

[Options and defaults](../rule-options.md#textlint-ja-no-synonyms)

## Dates and links {#general}

### `date-weekday-mismatch` {#date-weekday-mismatch}

[Options and defaults](../rule-options.md#date-weekday-mismatch)

### `no-dead-link` {#no-dead-link}

[Options and defaults](../rule-options.md#no-dead-link)

## English spelling and style {#english}

### `terminology` {#terminology}

Provide `terms` to replace project-specific terms. Matches in the built-in dictionary produce findings. See the [default options](../rule-options.md#terminology) and a [configuration example](./rule-examples.mdx#terminology).

### `spelling` {#spelling}

[Options and defaults](../rule-options.md#spelling)

### `common-misspellings` {#common-misspellings}

[Options and defaults](../rule-options.md#common-misspellings)

### `write-good` {#write-good}

[Options and defaults](../rule-options.md#write-good)

## Dictionaries and patterns {#custom-rules}

### `prh` {#prh}

Set `rulePaths` to dictionary file paths or `ruleContents` to inline YAML dictionaries. Supply at least one dictionary. Relative paths resolve from the configuration file.

```toml
[builtin.prh]
rulePaths = ["dict/prh.yml"]
```

See the [YAML dictionary format](../rule-options.md#prh-dictionary-format) for supported fields and imports.

### `@textlint-rule/pattern` {#textlint-rule-pattern}

Each `patterns` entry needs a `message` and a `pattern`. Add `replace` to fix matches. Omit it to report a finding.

```toml
[[builtin."@textlint-rule/pattern".patterns]]
message = "Use ISO dates"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
```

See the [full option reference](../rule-options.md#textlint-rule-pattern) for exclusions and supported node types.

### Regular expressions {#regex}

Write regular expressions in the form `/source/flags`. See [supported flags for each rule](../rule-options.md#regex).

## Rules adapted from yomiyasu {#yomiyasu}

These rules have no options. Set each rule ID to `true` or `false`. [Rule list](./rules.md#yomiyasu)
