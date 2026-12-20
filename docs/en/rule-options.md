# Rule options

Set options under `[rules]`. Each rule links to its option reference in Japanese. [Configuration syntax](./configuration.md#rules) · [Rule list](./rules.md) · [Rule examples](./rule-examples.mdx)

## Settings by purpose {#groups}

Set a rule to `true` to enable all its checks or `false` to disable them. A table selects only the listed checks, replacing any selection from presets or global settings. This example checks only code and links.

```toml
[rules]
typography.inline-spacing = { code = true, link = true }
```

`jafix rules` shows a rule as enabled if any check is enabled. Findings and disable comments use the two-part ID (`category.rule`). Disabling `typography.inline-spacing` in a comment excludes both code and links.

When checks overlap, sentence-level bracket checks and part-of-speech suggestions take precedence. Prohibited exclamation and question marks receive no additional width or spacing suggestions.

### Parenthesis width and AI vocabulary

`typography.brackets = true` converts parentheses to half-width and enables the other bracket checks. Set `prefer = "全角"` to flag half-width parentheses in Japanese. Omit `prefer` from the table to skip width checks. This example also checks outer spacing and unmatched brackets and selects only words and phrases within AI vocabulary.

```toml
[rules]
typography.brackets = { prefer = "全角", outer = true, sentence = true }
expression.ai-vocabulary = { words = true, phrases = true }
```

### Individual settings

Use the key in the first column. Former IDs are provided for migration.

Dotted keys and section headers such as `[rules.characters.invisible.control]` define tables. Each table replaces the checks for that rule. Omitted checks from defaults, presets and global settings turn off. Include every check you want to keep. For example, under `[rules]`, use `characters.invisible = { control = { allow = [] }, zeroWidth = true }` to keep removing zero-width spaces.

| Setting | Check | Enabled by | Former ID |
| --- | --- | --- | --- |
| `expression.ai-vocabulary.hype` | Flags listed hype expressions such as `革命的な`, meaning “revolutionary” | `anti-ai-slop` | `no-ai-hype-expressions` |
| `expression.ai-vocabulary.loanwords` | Flags katakana loanwords that tend to lose meaning, such as `シナジー` and `ロードマップ` | - | `yomiyasu-katakana-term` |
| `expression.ai-vocabulary.metaphors` | Flags figurative words common in AI writing, such as `解像度`, `手触り`, and `羅針盤` | `anti-ai-slop` | `yomiyasu-slop-vocabulary` |
| `expression.ai-vocabulary.phrases` | Flags phrases common in AI writing, such as `多岐にわたる` and `が求められている` | `anti-ai-slop` | `yomiyasu-ai-phrase` |
| `expression.ai-vocabulary.words` | Flags words common in AI writing by matching their base form and part of speech | - | `no-ai-words` |
| `typography.alphabet-width.half` | Converts full-width Latin letters to half-width | - | `2.1.9.アルファベット` |
| `typography.alphabet-width.preferWidth` | Standardizes Latin letters to the configured half-width or full-width form | - | `no-mixed-zenkaku-and-hankaku-alphabet` |
| `expression.draft-residue.chat` | Flags stock chat replies left in prose, such as `ご質問ありがとうございます` | `anti-ai-slop` | `yomiyasu-chat-response` |
| `expression.draft-residue.instruction` | Flags writing instructions left in the prose and scope exclusions without a reference | `anti-ai-slop` | `yomiyasu-instruction-residue` |
| `expression.draft-residue.placeholder` | Flags placeholders left in prose: `〇〇`, `XXX`, `[ここに…]`, and `【要確認】` | `anti-ai-slop` | `yomiyasu-placeholder-residue` |
| `expression.draft-residue.todo` | Flags `TODO:` and unchecked task items | - | `no-todo` |
| `characters.invisible.control` | Removes disallowed control characters | `technical` | `no-invalid-control-character` |
| `characters.invisible.zeroWidth` | Removes zero-width spaces | `technical` | `no-zero-width-spaces` |
| `expression.boilerplate.count` | Flags count announcements such as `ポイントは3つです` | `anti-ai-slop` | `yomiyasu-count-declaration` |
| `expression.boilerplate.filler` | Flags stock openers and closers left in prose, such as `重要なのは` and `いかがでしたでしょうか` | `anti-ai-slop` | `yomiyasu-meta-filler` |
| `expression.boilerplate.intro` | Flags previews that start with `本記事では` | - | `yomiyasu-meta-intro` |
| `expression.boilerplate.ofCourse` | Flags short sentences in which only a few words follow a leading `もちろん、` | - | `yomiyasu-short-mochiron` |
| `expression.boilerplate.summary` | Flags sentences that restate a point starting with `まとめると、` or `総じて、` | `anti-ai-slop` | `yomiyasu-summary-restatement` |
| `typography.brackets.adjacent` | Removes spaces inside and outside brackets. An option can require spaces outside half-width parentheses | - | `3.3.かっこ類と隣接する文字の間のスペースの有無` |
| `typography.brackets.angles` | Flags unmatched angle brackets within a paragraph, excluding arrows and operators such as `<=` | - | `4.3.7.山かっこ<>` |
| `typography.brackets.asciiQuotes` | Flags an odd number of ASCII double quotation marks in a paragraph | - | `4.3.5.二重引用符` |
| `typography.brackets.braces` | Flags unmatched braces within a paragraph | - | `4.3.6.中かっこ{ }` |
| `typography.brackets.doubleQuotes` | Flags unmatched double corner brackets within a paragraph | - | `4.3.4.二重かぎかっこ『』` |
| `typography.brackets.outer` | Removes spaces between Japanese characters and parentheses | - | `space-between-ja-and-paren` |
| `typography.brackets.prefer = "全角"` | Flags half-width parentheses in Japanese prose | - | `4.3.1.丸かっこ（）` |
| `typography.brackets.prefer = "半角"` | Converts full-width parentheses to half-width | - | `fullwidth-paren` |
| `typography.brackets.quotes` | Flags unmatched Japanese corner brackets within a paragraph | - | `4.3.3.かぎかっこ「」` |
| `typography.brackets.sentence` | Flags unmatched brackets and quotation marks | `technical` | `no-unmatched-pair` |
| `typography.brackets.spacing` | Removes spaces inside and outside the brackets covered by the rule | - | `ja-no-space-around-parentheses` |
| `typography.brackets.square` | Flags half-width square brackets in Japanese prose | - | `4.3.2.大かっこ［］` |
| `punctuation.comma-count.ascii` | Flags sentences with too many ASCII commas | `technical` | `max-comma` |
| `punctuation.comma-count.japanese` | Flags sentences with too many Japanese commas | `standard`, `technical` | `max-ten` |
| `characters.common-kanji` | Flags kanji outside the jōyō kanji list | - | `2.1.2.漢字` |
| `punctuation.dash.character` | Flags dashes from U+2012 through U+2015 in Japanese prose | - | `4.2.9.ダッシュ(-)` |
| `punctuation.dash.decoration` | Flags dashes such as `——` used for asides or a trailing effect | - | `yomiyasu-dash-decoration` |
| `punctuation.dash.hyphen` | Flags hyphens in Japanese prose | - | `4.2.6.ハイフン(-)` |
| `punctuation.dash.insertion` | Flags asides set off between dashes, such as `今日——正確には昨日——` | - | `yomiyasu-dash-insertion` |
| `punctuation.dash.listEnding` | Flags sentences that end a list of nouns with a dash, such as `速さ、軽さ、静けさ──。` | - | `yomiyasu-dash-list-ending` |
| `sentence.enumeration.commaNoun` | Flags sentences that put a comma between a modifier and a short final noun, such as `軽い、美しい仕様。` | - | `yomiyasu-copy-comma-noun` |
| `sentence.enumeration.fragments` | Flags runs of three or more very short sentences, such as `速い。軽い。安い。` | - | `yomiyasu-fragment-run` |
| `sentence.enumeration.nouns` | Flags sentences that follow `〜のは、` with a list of nouns and no predicate | - | `yomiyasu-cleft-list-ending` |
| `sentence.enumeration.verbs` | Flags sentences that list verbs with commas and no subject or object, such as `書く、試す、直す。` | - | `yomiyasu-bare-verb-chain` |
| `wording.hedging.ending` | Flags sentences ending in `と言えるでしょう` | - | `yomiyasu-say-hedge` |
| `wording.hedging.weak` | Flags hedges such as `かも` and `思う` | `technical` | `ja-no-weak-phrase` |
| `characters.hiragana.adverb` | Flags kanji spellings of adverbs normally written in hiragana, such as `既に` | - | `ja-hiragana-fukushi` |
| `characters.hiragana.auxiliary` | Flags auxiliary verbs written in kanji, such as `致し` in `お願い致します` | - | `ja-hiragana-hojodoushi` |
| `characters.hiragana.dictionary` | Flags kanji spellings such as `予め` where the dictionary calls for hiragana | - | `2.2.1.ひらがなと漢字の使い分け` |
| `characters.hiragana.noun` | Flags formal nouns written in kanji, with options to exclude `ほう` and `うえ` | - | `ja-keishikimeishi` |
| `characters.hiragana.pronoun` | Flags kanji spellings of pronouns normally written in hiragana, such as `何処` | - | `ja-hiragana-daimeishi` |
| `sentence.inflection.ra` | Flags forms that drop `ら`, such as `見れる` | `technical` | `no-dropping-the-ra` |
| `sentence.inflection.sa` | Flags an extra `さ`, as in `辛さそう`, or a missing `さ`, as in `良そう` | - | `@textlint-ja/no-insert-dropping-sa` |
| `typography.inline-spacing.code` | Checks spaces before and after inline code next to Japanese characters, using separate settings for each side | - | `ja-space-around-code` |
| `typography.inline-spacing.emphasis` | Checks spaces before and after emphasis next to Japanese characters, using separate settings for each side | - | `ja-space-around-emphasis` |
| `typography.inline-spacing.link` | Checks spaces before and after links next to Japanese characters, using separate settings for each side | - | `ja-space-around-link` |
| `typography.inline-spacing.strong` | Checks spaces before and after bold text next to Japanese characters, using separate settings for each side | - | `ja-space-around-strong` |
| `typography.katakana.longVowel` | Checks the use of a final long vowel mark in listed katakana words | - | `2.1.6.カタカナの長音` |
| `typography.katakana.middleDot` | Converts half-width middle dots to full-width | - | `4.2.4.中黒(・)` |
| `typography.katakana.spacing` | Flags full-width spaces between katakana words | - | `ja-nakaguro-or-halfwidth-space-between-katakana` |
| `typography.katakana.spelling` | Converts half-width kana to full-width and flags listed katakana spellings | - | `2.1.5.カタカナ` |
| `typography.katakana.width` | Converts half-width kana to full-width kana | `technical` | `no-hankaku-kana` |
| `characters.number.counter` | Flags listed counter spellings, such as `ヶ月` after a number | - | `2.2.3.一部の助数詞の表記` |
| `characters.number.decimal` | Flags commas used as decimal separators | - | `2.1.10.算用数字の位取りの表記` |
| `characters.number.notation` | Checks where to use Arabic numerals or kanji numerals | `technical` | `arabic-kanji-numbers` |
| `characters.number.range` | Flags half-width tildes in numeric ranges | - | `4.2.5.波線(〜)` |
| `characters.number.width` | Converts full-width Arabic numerals to half-width | - | `2.1.8.算用数字` |
| `punctuation.period.beforeClosing` | Flags Japanese full stops just before closing brackets | - | `4.1.1.句点(。)` |
| `punctuation.period.heading` | Flags Japanese full stops at the end of headings | - | `1.1.2.見出し` |
| `punctuation.period.paragraph` | Flags paragraph-ending punctuation, including missing Japanese full stops where required | `technical` | `ja-no-mixed-period` |
| `punctuation.marks.colon` | Flags half-width colons in Japanese prose | - | `4.2.7.コロン(：)` |
| `punctuation.marks.japanese` | Flags half-width commas and periods used as Japanese punctuation | - | `1.2.1.句点(。)と読点(、)` |
| `punctuation.marks.semicolon` | Flags semicolons in Japanese prose | - | `4.2.8.セミコロン(;)` |
| `punctuation.marks.width` | Flags full-width commas and periods | - | `1.2.2.ピリオド(.)とカンマ(,)` |
| `sentence.repetition.conjunctions` | Flags repetition of the first conjunction in sentences that contain one within the same paragraph | `technical` | `no-doubled-conjunction` |
| `sentence.repetition.ga` | Flags sentences with two or more uses of the adversative particle `が` | `technical` | `no-doubled-conjunctive-particle-ga` |
| `sentence.repetition.particles` | Flags repeated particles close together in a sentence | `technical` | `no-doubled-joshi` |
| `punctuation.sentence-marks.afterExclamation` | Flags a half-width space after a full-width exclamation mark when another sentence follows | - | `ja-space-after-exclamation` |
| `punctuation.sentence-marks.afterQuestion` | Flags a half-width space after a full-width question mark when another sentence follows | - | `ja-space-after-question` |
| `punctuation.sentence-marks.exclamation` | Flags half-width exclamation marks in Japanese prose and half-width spaces after sentence-ending full-width exclamation marks | - | `4.2.1.感嘆符(！)` |
| `punctuation.sentence-marks.prohibit` | Flags exclamation and question marks | `technical` | `no-exclamation-question-mark` |
| `punctuation.sentence-marks.question` | Flags half-width question marks in Japanese prose and half-width spaces after sentence-ending full-width question marks | - | `4.2.2.疑問符(？)` |
| `typography.spacing.ascii` | Removes half-width spaces between Japanese characters and half-width letters or digits | - | `3.1.1.全角文字と半角文字の間` |
| `typography.spacing.boundary` | Removes spaces between full-width characters and half-width letters or digits, or reports missing spaces, depending on the setting | - | `ja-space-between-half-and-full-width` |
| `typography.spacing.fullWidth` | Removes half-width spaces between full-width characters | - | `ja-no-space-between-full-width` |
| `typography.spacing.outer` | Removes spaces between Japanese characters and half-width alphanumerics | - | `space-between-ja-and-alnum` |
| `typography.spacing.slash` | Removes spaces around slashes | - | `ja-no-space-around-slash` |
| `sentence.style.body` | Counts polite and plain forms in prose and flags the less frequent style when they are mixed | - | `1.1.1.本文` |
| `sentence.style.caption` | Flags a mixture of polite and plain styles in image alt text | - | `1.1.5.図表のキャプション` |
| `sentence.style.consistency` | Flags mixtures of polite and plain styles separately in headings, prose, and lists | `standard`, `technical` | `no-mix-dearu-desumasu` |
| `sentence.style.list` | Flags inconsistent use of final Japanese full stops or mixed writing styles across list items | - | `1.1.3.箇条書き` |
| `wording.synonyms` | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` | - | `@textlint-ja/no-synonyms` |
| `wording.verbal-noun` | Flags verb stems used as nouns after `の`, such as `結果の確かめ` | - | `yomiyasu-renyo-noun` |
| `markdown.colon` | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block | - | `no-ai-colon-continuation` |
| `markdown.emphasis.bold` | Fixes pairs of `**` that appear as literal text instead of rendering as bold, and flags the pairs it cannot fix | - | `yomiyasu-bold-not-rendered` |
| `markdown.emphasis.emoji` | Flags emoji in prose | - | `yomiyasu-emoji-prohibited` |
| `markdown.emphasis.emphasis` | Flags patterns such as combining emoji with bold text or using bold text inside headings | - | `no-ai-emphasis-patterns` |
| `markdown.emphasis.list` | Flags patterns such as bold text followed by a colon at the start of a list item, and emoji in list items | `anti-ai-slop` | `no-ai-list-formatting` |
| `english.spelling.common` | Shows listed misspellings and their correct forms | - | `common-misspellings` |
| `english.spelling.dictionary` | Flags words outside the US English Hunspell dictionary and provides suggestions when configured | - | `spelling` |
| `wording.technical-style` | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling | - | `ai-tech-writing-guideline` |
| `characters.normalization` | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose | `technical` | `no-nfd` |
| `characters.unnatural-alphabet` | Flags a single Latin letter between Japanese characters | `technical` | `ja-unnatural-alphabet` |
| `sentence.length` | Flags sentences that exceed the length limit | `standard`, `technical` | `sentence-length` |
| `sentence.kanji-run` | Flags runs of consecutive kanji that exceed the limit | `technical` | `max-kanji-continuous-len` |
| `sentence.successive-word` | Flags repeated words and certain repeated marks, including brackets | `technical` | `ja-no-successive-word` |
| `sentence.double-negative` | Flags double negatives such as `ないこともない` | `technical` | `no-double-negative-ja` |
| `wording.misuse` | Flags listed usage errors, such as `値を返却する` | `standard`, `technical` | `ja-no-abusage` |
| `wording.redundancy` | Flags redundant expressions such as `することができる` | `technical` | `ja-no-redundant-expression` |

## Technical writing {#technical-writing}

### `sentence.length` {#sentence-length}

[Options and defaults](../rule-options.md#sentence-length)

### `punctuation.comma-count.ascii` {#ja-comma-count-ascii}

[Options and defaults](../rule-options.md#ja-comma-count-ascii)

### `sentence.kanji-run` {#max-kanji-continuous-len}

[Options and defaults](../rule-options.md#max-kanji-continuous-len)

### `punctuation.period.paragraph` {#ja-period-paragraph}

[Options and defaults](../rule-options.md#ja-period-paragraph)

### `characters.invisible.control` {#invisible-characters-control}

[Options and defaults](../rule-options.md#invisible-characters-control)

### `punctuation.sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

[Options and defaults](../rule-options.md#ja-sentence-marks-prohibit)

### `characters.unnatural-alphabet` {#ja-unnatural-alphabet}

[Options and defaults](../rule-options.md#ja-unnatural-alphabet)

### `punctuation.comma-count.japanese` {#ja-comma-count-japanese}

[Options and defaults](../rule-options.md#ja-comma-count-japanese)

### `sentence.repetition.particles` {#ja-repetition-particles}

[Options and defaults](../rule-options.md#ja-repetition-particles)

### `sentence.style.consistency` {#ja-style-consistency}

[Options and defaults](../rule-options.md#ja-style-consistency)

### `sentence.successive-word` {#ja-no-successive-word}

[Options and defaults](../rule-options.md#ja-no-successive-word)

### `wording.redundancy` {#ja-no-redundant-expression}

[Options and defaults](../rule-options.md#ja-no-redundant-expression)

## AI writing {#ai-writing-options}

### `markdown.emphasis.list` {#markdown-emphasis-list}

[Options and defaults](../rule-options.md#markdown-emphasis-list)

### `expression.ai-vocabulary.hype` {#ai-vocabulary-hype}

[Options and defaults](../rule-options.md#ai-vocabulary-hype)

### `markdown.emphasis.emphasis` {#markdown-emphasis-emphasis}

[Options and defaults](../rule-options.md#markdown-emphasis-emphasis)

### `markdown.colon` {#markdown-colon}

[Options and defaults](../rule-options.md#markdown-colon)

### `wording.technical-style` {#technical-style}

[Options and defaults](../rule-options.md#technical-style)

### `expression.ai-vocabulary.words` {#ai-vocabulary-words}

[Options and defaults](../rule-options.md#ai-vocabulary-words)

### `punctuation.short-topic-comma` {#no-short-topic-comma}

[Options and defaults](../rule-options.md#no-short-topic-comma)

## Spacing and character forms {#spacing}

### `typography.spacing.boundary` {#ja-spacing-boundary}

[Options and defaults](../rule-options.md#ja-spacing-boundary)

### `typography.inline-spacing.code` {#ja-inline-spacing-code}

[Options and defaults](../rule-options.md#ja-inline-spacing-code)

### `typography.inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

[Options and defaults](../rule-options.md#ja-inline-spacing-emphasis)

### `typography.inline-spacing.link` {#ja-inline-spacing-link}

[Options and defaults](../rule-options.md#ja-inline-spacing-link)

### `typography.inline-spacing.strong` {#ja-inline-spacing-strong}

[Options and defaults](../rule-options.md#ja-inline-spacing-strong)

### `typography.alphabet-width.preferWidth` {#alphabet-width-preferWidth}

[Options and defaults](../rule-options.md#alphabet-width-preferWidth)

## JTF style guide {#jtf-style}

### `typography.brackets.adjacent` {#3.3}

[Options and defaults](../rule-options.md#3.3)

## Hiragana and synonyms {#japanese-wording}

### `characters.hiragana.auxiliary` {#ja-hiragana-auxiliary}

[Options and defaults](../rule-options.md#ja-hiragana-auxiliary)

### `characters.hiragana.noun` {#ja-hiragana-noun}

[Options and defaults](../rule-options.md#ja-hiragana-noun)

### `characters.hiragana.adverb` {#ja-hiragana-adverb}

[Options and defaults](../rule-options.md#ja-hiragana-adverb)

### `wording.synonyms` {#ja-synonyms}

[Options and defaults](../rule-options.md#ja-synonyms)

## Dates and links {#general}

### `markdown.date-weekday-mismatch` {#date-weekday-mismatch}

[Options and defaults](../rule-options.md#date-weekday-mismatch)

### `markdown.links` {#no-dead-link}

[Options and defaults](../rule-options.md#no-dead-link)

## English spelling and style {#english}

### `english.terminology` {#terminology}

Provide `terms` to replace project-specific terms. Matches in the built-in dictionary produce findings. See the [default options](../rule-options.md#terminology) and a [configuration example](./rule-examples.mdx#english.terminology).

### `english.spelling.dictionary` {#spelling}

If both checks flag the same word, the known correction takes precedence over the dictionary warning.

[Options and defaults](../rule-options.md#spelling)

### `english.spelling.common` {#spelling-common}

[Options and defaults](../rule-options.md#spelling-common)

### `english.write-good` {#write-good}

[Options and defaults](../rule-options.md#write-good)

## Dictionaries and patterns {#custom-rules}

### `custom.prh` {#prh}

Set `rulePaths` to dictionary file paths or `ruleContents` to inline YAML dictionaries. Supply at least one dictionary. Relative paths resolve from the configuration file.

```toml
[rules.custom.prh]
rulePaths = ["dict/prh.yml"]
```

See the [YAML dictionary format](../rule-options.md#prh-dictionary-format) for supported fields and imports.

### `custom.pattern` {#textlint-rule-pattern}

Each `patterns` entry needs a `message` and a `pattern`. Add `replace` to fix matches. Omit it to report a finding.

```toml
[[rules.custom.pattern.patterns]]
message = "Use ISO dates"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
```

See the [full option reference](../rule-options.md#textlint-rule-pattern) for exclusions and supported node types.

### Regular expressions {#regex}

Write regular expressions in the form `/source/flags`. See [supported flags for each rule](../rule-options.md#regex).
