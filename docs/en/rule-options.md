# Rule options

Set options under `[builtin]`. Each rule links to its option reference in Japanese. [Configuration syntax](./configuration.md#rules) · [Rule list](./rules.md) · [Rule examples](./rule-examples.mdx)

## Settings by purpose {#groups}

Set a rule to `true` to enable all its checks or `false` to disable them. A table selects only the listed checks, replacing any selection from presets or global settings. This example checks only code and links.

```toml
[builtin]
ja-inline-spacing = { code = true, link = true }
```

`jafix rules` shows a rule as enabled if any check is enabled. Findings and disable comments use the rule ID before the first dot. Disabling `ja-inline-spacing` in a comment excludes both code and links.

When checks overlap, sentence-level bracket checks and part-of-speech suggestions take precedence. Prohibited exclamation and question marks receive no additional width or spacing suggestions.

### Parenthesis width and AI vocabulary

`ja-brackets = true` converts parentheses to half-width and enables the other bracket checks. Set `prefer = "全角"` to flag half-width parentheses in Japanese. Omit `prefer` from the table to skip width checks. This example also checks unmatched brackets and selects only words and phrases within AI vocabulary.

```toml
[builtin]
ja-brackets = { prefer = "全角", sentence = true }
ai-vocabulary = { words = true, phrases = true }
```

### Individual settings

Use the key in the first column. Former IDs are provided for migration.

| Setting | Check | Enabled by | Former ID |
| --- | --- | --- | --- |
| `ai-vocabulary.hype` | Flags listed hype expressions such as `革命的な`, meaning “revolutionary” | `@textlint-ja/preset-ai-writing`, `preset-anti-ai-slop` | `no-ai-hype-expressions` |
| `ai-vocabulary.loanwords` | Flags katakana loanwords that tend to lose meaning, such as `シナジー` and `ロードマップ` | - | `yomiyasu-katakana-term` |
| `ai-vocabulary.metaphors` | Flags figurative words common in AI writing, such as `解像度`, `手触り`, and `羅針盤` | `preset-anti-ai-slop` | `yomiyasu-slop-vocabulary` |
| `ai-vocabulary.phrases` | Flags phrases common in AI writing, such as `多岐にわたる` and `が求められている` | `preset-anti-ai-slop` | `yomiyasu-ai-phrase` |
| `ai-vocabulary.words` | Flags words common in AI writing by matching their base form and part of speech | `preset-ai-words-ja` | `no-ai-words` |
| `alphabet-width.half` | Converts full-width Latin letters to half-width | `preset-jtf-style` | `2.1.9.アルファベット` |
| `alphabet-width.preferWidth` | Standardizes Latin letters to the configured half-width or full-width form | - | `no-mixed-zenkaku-and-hankaku-alphabet` |
| `draft-residue.chat` | Flags stock chat replies left in prose, such as `ご質問ありがとうございます` | `preset-anti-ai-slop` | `yomiyasu-chat-response` |
| `draft-residue.instruction` | Flags writing instructions left in the prose and scope exclusions without a reference | `preset-anti-ai-slop` | `yomiyasu-instruction-residue` |
| `draft-residue.placeholder` | Flags placeholders left in prose: `〇〇`, `XXX`, `[ここに…]`, and `【要確認】` | `preset-anti-ai-slop` | `yomiyasu-placeholder-residue` |
| `draft-residue.todo` | Flags `TODO:` and unchecked task items | - | `no-todo` |
| `invisible-characters.control` | Removes disallowed control characters | Default, `preset-ja-technical-writing` | `no-invalid-control-character` |
| `invisible-characters.zeroWidth` | Removes zero-width spaces | Default, `preset-ja-technical-writing` | `no-zero-width-spaces` |
| `ja-boilerplate.count` | Flags count announcements such as `ポイントは3つです` | `preset-anti-ai-slop` | `yomiyasu-count-declaration` |
| `ja-boilerplate.filler` | Flags stock openers and closers left in prose, such as `重要なのは` and `いかがでしたでしょうか` | `preset-anti-ai-slop` | `yomiyasu-meta-filler` |
| `ja-boilerplate.intro` | Flags previews that start with `本記事では` | - | `yomiyasu-meta-intro` |
| `ja-boilerplate.ofCourse` | Flags short sentences in which only a few words follow a leading `もちろん、` | - | `yomiyasu-short-mochiron` |
| `ja-boilerplate.summary` | Flags sentences that restate a point starting with `まとめると、` or `総じて、` | `preset-anti-ai-slop` | `yomiyasu-summary-restatement` |
| `ja-brackets.adjacent` | Removes spaces inside and outside brackets. An option can require spaces outside half-width parentheses | `preset-jtf-style` | `3.3.かっこ類と隣接する文字の間のスペースの有無` |
| `ja-brackets.angles` | Flags unmatched angle brackets within a paragraph, excluding arrows and operators such as `<=` | `preset-jtf-style` | `4.3.7.山かっこ<>` |
| `ja-brackets.asciiQuotes` | Flags an odd number of ASCII double quotation marks in a paragraph | `preset-jtf-style` | `4.3.5.二重引用符` |
| `ja-brackets.braces` | Flags unmatched braces within a paragraph | `preset-jtf-style` | `4.3.6.中かっこ{ }` |
| `ja-brackets.doubleQuotes` | Flags unmatched double corner brackets within a paragraph | `preset-jtf-style` | `4.3.4.二重かぎかっこ『』` |
| `ja-brackets.outer` | Removes spaces between Japanese characters and parentheses | Default | `space-between-ja-and-paren` |
| `ja-brackets.prefer = "全角"` | Flags half-width parentheses in Japanese prose | `preset-jtf-style` | `4.3.1.丸かっこ（）` |
| `ja-brackets.prefer = "半角"` | Converts full-width parentheses to half-width | Default | `fullwidth-paren` |
| `ja-brackets.quotes` | Flags unmatched Japanese corner brackets within a paragraph | `preset-jtf-style` | `4.3.3.かぎかっこ「」` |
| `ja-brackets.sentence` | Flags unmatched brackets and quotation marks | Default, `preset-ja-technical-writing` | `no-unmatched-pair` |
| `ja-brackets.spacing` | Removes spaces inside and outside the brackets covered by the rule | `preset-ja-spacing` | `ja-no-space-around-parentheses` |
| `ja-brackets.square` | Flags half-width square brackets in Japanese prose | `preset-jtf-style` | `4.3.2.大かっこ［］` |
| `ja-comma-count.ascii` | Flags sentences with too many ASCII commas | `preset-ja-technical-writing` | `max-comma` |
| `ja-comma-count.japanese` | Flags sentences with too many Japanese commas | `preset-ja-technical-writing` | `max-ten` |
| `ja-common-kanji` | Flags kanji outside the jōyō kanji list | - | `2.1.2.漢字` |
| `ja-dash.character` | Flags dashes from U+2012 through U+2015 in Japanese prose | `preset-jtf-style` | `4.2.9.ダッシュ(-)` |
| `ja-dash.decoration` | Flags dashes such as `——` used for asides or a trailing effect | - | `yomiyasu-dash-decoration` |
| `ja-dash.hyphen` | Flags hyphens in Japanese prose | `preset-jtf-style` | `4.2.6.ハイフン(-)` |
| `ja-dash.insertion` | Flags asides set off between dashes, such as `今日——正確には昨日——` | - | `yomiyasu-dash-insertion` |
| `ja-dash.listEnding` | Flags sentences that end a list of nouns with a dash, such as `速さ、軽さ、静けさ──。` | - | `yomiyasu-dash-list-ending` |
| `ja-enumeration.commaNoun` | Flags sentences that put a comma between a modifier and a short final noun, such as `軽い、美しい仕様。` | - | `yomiyasu-copy-comma-noun` |
| `ja-enumeration.fragments` | Flags runs of three or more very short sentences, such as `速い。軽い。安い。` | - | `yomiyasu-fragment-run` |
| `ja-enumeration.nouns` | Flags sentences that follow `〜のは、` with a list of nouns and no predicate | - | `yomiyasu-cleft-list-ending` |
| `ja-enumeration.verbs` | Flags sentences that list verbs with commas and no subject or object, such as `書く、試す、直す。` | - | `yomiyasu-bare-verb-chain` |
| `ja-hedging.ending` | Flags sentences ending in `と言えるでしょう` | - | `yomiyasu-say-hedge` |
| `ja-hedging.weak` | Flags hedges such as `かも` and `思う` | `preset-ja-technical-writing` | `ja-no-weak-phrase` |
| `ja-hiragana.adverb` | Flags kanji spellings of adverbs normally written in hiragana, such as `既に` | - | `ja-hiragana-fukushi` |
| `ja-hiragana.auxiliary` | Flags auxiliary verbs written in kanji, such as `致し` in `お願い致します` | - | `ja-hiragana-hojodoushi` |
| `ja-hiragana.dictionary` | Flags kanji spellings such as `予め` where the dictionary calls for hiragana | - | `2.2.1.ひらがなと漢字の使い分け` |
| `ja-hiragana.noun` | Flags formal nouns written in kanji, with options to exclude `ほう` and `うえ` | - | `ja-keishikimeishi` |
| `ja-hiragana.pronoun` | Flags kanji spellings of pronouns normally written in hiragana, such as `何処` | - | `ja-hiragana-daimeishi` |
| `ja-inflection.ra` | Flags forms that drop `ら`, such as `見れる` | `preset-ja-technical-writing` | `no-dropping-the-ra` |
| `ja-inflection.sa` | Flags an extra `さ`, as in `辛さそう`, or a missing `さ`, as in `良そう` | - | `@textlint-ja/no-insert-dropping-sa` |
| `ja-inline-spacing.code` | Checks spaces before and after inline code next to Japanese characters, using separate settings for each side | `preset-ja-spacing` | `ja-space-around-code` |
| `ja-inline-spacing.emphasis` | Checks spaces before and after emphasis next to Japanese characters, using separate settings for each side | - | `ja-space-around-emphasis` |
| `ja-inline-spacing.link` | Checks spaces before and after links next to Japanese characters, using separate settings for each side | `preset-ja-spacing` | `ja-space-around-link` |
| `ja-inline-spacing.strong` | Checks spaces before and after bold text next to Japanese characters, using separate settings for each side | - | `ja-space-around-strong` |
| `ja-katakana.longVowel` | Checks the use of a final long vowel mark in listed katakana words | - | `2.1.6.カタカナの長音` |
| `ja-katakana.middleDot` | Converts half-width middle dots to full-width | `preset-jtf-style` | `4.2.4.中黒(・)` |
| `ja-katakana.spacing` | Flags full-width spaces between katakana words | `preset-ja-spacing`, `preset-jtf-style` | `ja-nakaguro-or-halfwidth-space-between-katakana` |
| `ja-katakana.spelling` | Converts half-width kana to full-width and flags listed katakana spellings | - | `2.1.5.カタカナ` |
| `ja-katakana.width` | Converts half-width kana to full-width kana | `preset-ja-technical-writing` | `no-hankaku-kana` |
| `ja-number.counter` | Flags listed counter spellings, such as `ヶ月` after a number | `preset-jtf-style` | `2.2.3.一部の助数詞の表記` |
| `ja-number.decimal` | Flags commas used as decimal separators | `preset-jtf-style` | `2.1.10.算用数字の位取りの表記` |
| `ja-number.notation` | Checks where to use Arabic numerals or kanji numerals | `preset-ja-technical-writing`, `preset-jtf-style` | `arabic-kanji-numbers` |
| `ja-number.range` | Flags half-width tildes in numeric ranges | `preset-jtf-style` | `4.2.5.波線(〜)` |
| `ja-number.width` | Converts full-width Arabic numerals to half-width | `preset-jtf-style` | `2.1.8.算用数字` |
| `ja-period.beforeClosing` | Flags Japanese full stops just before closing brackets | `preset-jtf-style` | `4.1.1.句点(。)` |
| `ja-period.heading` | Flags Japanese full stops at the end of headings | `preset-jtf-style` | `1.1.2.見出し` |
| `ja-period.paragraph` | Flags paragraph-ending punctuation, including missing Japanese full stops where required | `preset-ja-technical-writing` | `ja-no-mixed-period` |
| `ja-punctuation.colon` | Flags half-width colons in Japanese prose | `preset-jtf-style` | `4.2.7.コロン(：)` |
| `ja-punctuation.japanese` | Flags half-width commas and periods used as Japanese punctuation | `preset-jtf-style` | `1.2.1.句点(。)と読点(、)` |
| `ja-punctuation.semicolon` | Flags semicolons in Japanese prose | `preset-jtf-style` | `4.2.8.セミコロン(;)` |
| `ja-punctuation.width` | Flags full-width commas and periods | `preset-jtf-style` | `1.2.2.ピリオド(.)とカンマ(,)` |
| `ja-repetition.conjunctions` | Flags repetition of the first conjunction in sentences that contain one within the same paragraph | `preset-ja-technical-writing` | `no-doubled-conjunction` |
| `ja-repetition.ga` | Flags sentences with two or more uses of the adversative particle `が` | `preset-ja-technical-writing` | `no-doubled-conjunctive-particle-ga` |
| `ja-repetition.particles` | Flags repeated particles close together in a sentence | `preset-ja-technical-writing` | `no-doubled-joshi` |
| `ja-sentence-marks.afterExclamation` | Flags a half-width space after a full-width exclamation mark when another sentence follows | `preset-ja-spacing` | `ja-space-after-exclamation` |
| `ja-sentence-marks.afterQuestion` | Flags a half-width space after a full-width question mark when another sentence follows | `preset-ja-spacing` | `ja-space-after-question` |
| `ja-sentence-marks.exclamation` | Flags half-width exclamation marks in Japanese prose and half-width spaces after sentence-ending full-width exclamation marks | `preset-jtf-style` | `4.2.1.感嘆符(！)` |
| `ja-sentence-marks.prohibit` | Flags exclamation and question marks | `preset-ja-technical-writing` | `no-exclamation-question-mark` |
| `ja-sentence-marks.question` | Flags half-width question marks in Japanese prose and half-width spaces after sentence-ending full-width question marks | `preset-jtf-style` | `4.2.2.疑問符(？)` |
| `ja-spacing.ascii` | Removes half-width spaces between Japanese characters and half-width letters or digits | `preset-jtf-style` | `3.1.1.全角文字と半角文字の間` |
| `ja-spacing.boundary` | Removes spaces between full-width characters and half-width letters or digits, or reports missing spaces, depending on the setting | `preset-ja-spacing` | `ja-space-between-half-and-full-width` |
| `ja-spacing.fullWidth` | Removes half-width spaces between full-width characters | `preset-ja-spacing`, `preset-jtf-style` | `ja-no-space-between-full-width` |
| `ja-spacing.outer` | Removes spaces between Japanese characters and half-width alphanumerics | Default | `space-between-ja-and-alnum` |
| `ja-spacing.slash` | Removes spaces around slashes | `preset-ja-spacing` | `ja-no-space-around-slash` |
| `ja-style.body` | Counts polite and plain forms in prose and flags the less frequent style when they are mixed | `preset-jtf-style` | `1.1.1.本文` |
| `ja-style.caption` | Flags a mixture of polite and plain styles in image alt text | `preset-jtf-style` | `1.1.5.図表のキャプション` |
| `ja-style.consistency` | Flags mixtures of polite and plain styles separately in headings, prose, and lists | `preset-ja-technical-writing` | `no-mix-dearu-desumasu` |
| `ja-style.list` | Flags inconsistent use of final Japanese full stops or mixed writing styles across list items | `preset-jtf-style` | `1.1.3.箇条書き` |
| `ja-synonyms` | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` | - | `@textlint-ja/no-synonyms` |
| `ja-verbal-noun` | Flags verb stems used as nouns after `の`, such as `結果の確かめ` | - | `yomiyasu-renyo-noun` |
| `markdown-colon` | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block | `@textlint-ja/preset-ai-writing` | `no-ai-colon-continuation` |
| `markdown-emphasis.bold` | Fixes pairs of `**` that appear as literal text instead of rendering as bold, and flags the pairs it cannot fix | - | `yomiyasu-bold-not-rendered` |
| `markdown-emphasis.emoji` | Flags emoji in prose | - | `yomiyasu-emoji-prohibited` |
| `markdown-emphasis.emphasis` | Flags patterns such as combining emoji with bold text or using bold text inside headings | `@textlint-ja/preset-ai-writing` | `no-ai-emphasis-patterns` |
| `markdown-emphasis.list` | Flags patterns such as bold text followed by a colon at the start of a list item, and emoji in list items | `@textlint-ja/preset-ai-writing`, `preset-anti-ai-slop` | `no-ai-list-formatting` |
| `spelling.common` | Shows listed misspellings and their correct forms | - | `common-misspellings` |
| `spelling.dictionary` | Flags words outside the US English Hunspell dictionary and provides suggestions when configured | - | `spelling` |
| `technical-style` | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling | `@textlint-ja/preset-ai-writing` | `ai-tech-writing-guideline` |

## Technical writing {#technical-writing}

### `sentence-length` {#sentence-length}

[Options and defaults](../rule-options.md#sentence-length)

### `ja-comma-count.ascii` {#ja-comma-count-ascii}

[Options and defaults](../rule-options.md#ja-comma-count-ascii)

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

[Options and defaults](../rule-options.md#max-kanji-continuous-len)

### `ja-period.paragraph` {#ja-period-paragraph}

[Options and defaults](../rule-options.md#ja-period-paragraph)

### `invisible-characters.control` {#invisible-characters-control}

[Options and defaults](../rule-options.md#invisible-characters-control)

### `ja-sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

[Options and defaults](../rule-options.md#ja-sentence-marks-prohibit)

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

[Options and defaults](../rule-options.md#ja-unnatural-alphabet)

### `ja-comma-count.japanese` {#ja-comma-count-japanese}

[Options and defaults](../rule-options.md#ja-comma-count-japanese)

### `ja-repetition.particles` {#ja-repetition-particles}

[Options and defaults](../rule-options.md#ja-repetition-particles)

### `ja-style.consistency` {#ja-style-consistency}

[Options and defaults](../rule-options.md#ja-style-consistency)

### `ja-no-successive-word` {#ja-no-successive-word}

[Options and defaults](../rule-options.md#ja-no-successive-word)

### `ja-no-redundant-expression` {#ja-no-redundant-expression}

[Options and defaults](../rule-options.md#ja-no-redundant-expression)

## AI writing {#ai-writing-options}

### `markdown-emphasis.list` {#markdown-emphasis-list}

[Options and defaults](../rule-options.md#markdown-emphasis-list)

### `ai-vocabulary.hype` {#ai-vocabulary-hype}

[Options and defaults](../rule-options.md#ai-vocabulary-hype)

### `markdown-emphasis.emphasis` {#markdown-emphasis-emphasis}

[Options and defaults](../rule-options.md#markdown-emphasis-emphasis)

### `markdown-colon` {#markdown-colon}

[Options and defaults](../rule-options.md#markdown-colon)

### `technical-style` {#technical-style}

[Options and defaults](../rule-options.md#technical-style)

### `ai-vocabulary.words` {#ai-vocabulary-words}

[Options and defaults](../rule-options.md#ai-vocabulary-words)

### `no-short-topic-comma` {#no-short-topic-comma}

[Options and defaults](../rule-options.md#no-short-topic-comma)

## Spacing and character forms {#spacing}

### `ja-spacing.boundary` {#ja-spacing-boundary}

[Options and defaults](../rule-options.md#ja-spacing-boundary)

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

### `ja-brackets.adjacent` {#3.3}

[Options and defaults](../rule-options.md#3.3)

## Hiragana and synonyms {#japanese-wording}

### `ja-hiragana.auxiliary` {#ja-hiragana-auxiliary}

[Options and defaults](../rule-options.md#ja-hiragana-auxiliary)

### `ja-hiragana.noun` {#ja-hiragana-noun}

[Options and defaults](../rule-options.md#ja-hiragana-noun)

### `ja-hiragana.adverb` {#ja-hiragana-adverb}

[Options and defaults](../rule-options.md#ja-hiragana-adverb)

### `ja-synonyms` {#ja-synonyms}

[Options and defaults](../rule-options.md#ja-synonyms)

## Dates and links {#general}

### `date-weekday-mismatch` {#date-weekday-mismatch}

[Options and defaults](../rule-options.md#date-weekday-mismatch)

### `no-dead-link` {#no-dead-link}

[Options and defaults](../rule-options.md#no-dead-link)

## English spelling and style {#english}

### `terminology` {#terminology}

Provide `terms` to replace project-specific terms. Matches in the built-in dictionary produce findings. See the [default options](../rule-options.md#terminology) and a [configuration example](./rule-examples.mdx#terminology).

### `spelling.dictionary` {#spelling}

If both checks flag the same word, the known correction takes precedence over the dictionary warning.

[Options and defaults](../rule-options.md#spelling)

### `spelling.common` {#spelling-common}

[Options and defaults](../rule-options.md#spelling-common)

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
