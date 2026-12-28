# Rules

jafix has 62 built-in rules.
Use `presets` or select individual rules under `[rules]` in the [configuration](../guides/configuration.md#rules).

| Column  | Meaning                                                                                                               |
| ------- | --------------------------------------------------------------------------------------------------------------------- |
| Action  | **Fix** rules are applied by `jafix fix` and the hooks. **Report** rules only flag findings. `jafix check` lists both |
| Default | **On** marks the 7 rules that run without configuration. **-** marks rules you add in the configuration              |

See [Rule options](../reference/rule-options.md) for options and defaults, and [Rule behavior](../concepts/behavior.md) for details on how jafix applies rules. [Rule examples](./examples.mdx) shows how each rule changes text, with one image per rule. Each rule ID in the tables links to its example.

Run `jafix rules` to see which rules your configuration enables.

```sh
jafix rules docs/guide.md
```

It prints one rule per line as three tab-separated fields. The first field is the rule ID. The second is `有効` (enabled) or `無効` (disabled) after applying the global and project settings. The third lists the presets that include the rule, or `-` if no preset does. This `-` differs from the `-` in the Default column above. When you pass a file or directory, jafix answers with the project settings found from that path. File exclusions (`exclude` and `report-exclude`) are not applied, so a rule enabled by the settings shows `有効` even for an excluded file.

A rule shows as enabled if any of its checks are enabled. See [individual settings](../reference/rule-options.md#groups) for details and defaults.

## Brackets, spacing and width {#spacing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`typography.brackets`](./examples.mdx#typography.brackets) | Fix and report | On | Bracket width, spacing and matching brackets and quotes |
| [`typography.spacing`](./examples.mdx#typography.spacing) | Fix and report | On | Spacing around alphanumerics, full-width characters and slashes |
| [`typography.inline-spacing`](./examples.mdx#typography.inline-spacing) | Fix and report | - | Checks spacing around code, emphasis, links and bold text |
| [`typography.alphabet-width`](./examples.mdx#typography.alphabet-width) | Fix and report | - | Standardizes the width of Latin letters |
| [`typography.katakana`](./examples.mdx#typography.katakana) | Fix and report | - | Katakana width, spelling, long vowels, middle dots and spacing |

## Characters and numbers {#characters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`characters.number`](./examples.mdx#characters.number) | Fix and report | - | Numerals, digit width, decimal marks, counters and ranges |
| [`characters.number-conversion`](./examples.mdx#characters.number-conversion) | Report | - | Flags inconsistent percentages and large-number conversions written in parentheses |
| [`characters.number-range-consistency`](./examples.mdx#characters.number-range-consistency) | Report | - | Flags contradictory notes about boundary values and ranges that contain no values |
| [`characters.common-kanji`](./examples.mdx#characters.common-kanji)                       | Report         | -       | Flags kanji outside the jōyō kanji list                                      |
| [`characters.hiragana`](./examples.mdx#characters.hiragana) | Report | - | Checks hiragana usage by part of speech or dictionary |
| [`characters.kangxi-radicals`](./examples.mdx#characters.kangxi-radicals)                                                           | Fix            | On      | Replaces Kangxi radical characters with their corresponding kanji                                                                  |
| [`characters.katakana-lookalikes`](./examples.mdx#characters.katakana-lookalikes) | Report | - | Flags lookalike kanji in listed katakana words |
| [`characters.normalization`](./examples.mdx#characters.normalization)                                                         | Fix and report | On      | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose |
| [`characters.invisible`](./examples.mdx#characters.invisible) | Fix | On | Removal of control characters and zero-width spaces |
| [`characters.unnatural-alphabet`](./examples.mdx#characters.unnatural-alphabet)                           | Report         | -       | Flags a single Latin letter between Japanese characters                                                               |
| [`characters.script-ratio`](./examples.mdx#characters.script-ratio) | Report | - | Proportions of kanji, hiragana and katakana in a paragraph |

## Punctuation and symbols {#punctuation}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`punctuation.period`](./examples.mdx#punctuation.period) | Report | - | Periods at paragraph ends, in headings and before closing brackets |
| [`punctuation.marks`](./examples.mdx#punctuation.marks) | Report | - | Japanese punctuation, commas, periods, colons and semicolons |
| [`punctuation.comma-count`](./examples.mdx#punctuation.comma-count) | Report | - | Limits commas and Japanese commas separately |
| [`punctuation.short-topic-comma`](./examples.mdx#punctuation.short-topic-comma)           | Report | -       | Flags a Japanese comma immediately after `は` when it marks a short topic                                 |
| [`punctuation.sentence-marks`](./examples.mdx#punctuation.sentence-marks) | Report | - | Checks use, width and spacing of exclamation and question marks |
| [`punctuation.dash`](./examples.mdx#punctuation.dash) | Report | - | Dash and hyphen forms and usage |

## Sentence structure and style {#technical-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`sentence.length`](./examples.mdx#sentence.length)                                       | Report         | -       | Flags sentences that exceed the length limit                                                                          |
| [`sentence.kanji-run`](./examples.mdx#sentence.kanji-run)                     | Report         | -       | Flags runs of consecutive kanji that exceed the limit                                                                 |
| [`sentence.style`](./examples.mdx#sentence.style) | Report | - | Checks prose style across headings, paragraphs, lists and captions |
| [`sentence.repetition`](./examples.mdx#sentence.repetition) | Report | - | Repeated particles, adversative が, conjunctions and sentence endings |
| [`sentence.successive-word`](./examples.mdx#sentence.successive-word)                           | Report         | On      | Flags repeated words and certain repeated marks, including brackets                                                   |
| [`sentence.double-negative`](./examples.mdx#sentence.double-negative)                           | Report         | -       | Flags double negatives such as `ないこともない`                                                                       |
| [`sentence.inflection`](./examples.mdx#sentence.inflection) | Report | - | Missing い or ら and extra or missing さ |
| [`sentence.enumeration`](./examples.mdx#sentence.enumeration) | Report | - | Runs of short sentences, noun and verb lists and noun endings |
| [`sentence.particles`](./examples.mdx#sentence.particles) | Report | - | Flags incompatible adjacent case particles and the wrong particle with 依存する |
| [`sentence.negative-agreement`](./examples.mdx#sentence.negative-agreement) | Report | - | Flags missing negation after しか, 決して, and めったに |
| [`sentence.parallelism`](./examples.mdx#sentence.parallelism) | Report | - | Flags mixed noun and verb forms and a missing final たり |
| [`sentence.subject-predicate`](./examples.mdx#sentence.subject-predicate) | Report | - | Flags topic–predicate mismatches such as 目的は、処理時間を短縮します |
| [`sentence.genitive-chain`](./examples.mdx#sentence.genitive-chain) | Report | - | Long chains of nouns joined by `の` |
| [`sentence.relative-clause`](./examples.mdx#sentence.relative-clause) | Report | - | Long clauses modifying a noun |
| [`sentence.subject-distance`](./examples.mdx#sentence.subject-distance) | Report | - | Distance from an explicit subject to its predicate |
| [`sentence.predicate-count`](./examples.mdx#sentence.predicate-count) | Report | - | Number of predicates in a sentence |

## Wording {#japanese-wording}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`wording.misuse`](./examples.mdx#wording.misuse) | Report | - | Flags listed usage errors and homophone mix-ups, such as `接続を確率する` |
| [`wording.double-honorific`](./examples.mdx#wording.double-honorific) | Report | - | Flags double honorific forms such as `ご覧になられる` |
| [`wording.okurigana`](./examples.mdx#wording.okurigana) | Report | - | Flags doubled or missing okurigana in listed forms |
| [`wording.redundancy`](./examples.mdx#wording.redundancy)                 | Report         | -       | Flags redundant expressions such as `することができる`                                                                |
| [`wording.hedging`](./examples.mdx#wording.hedging) | Report | - | Hedges and tentative endings |
| [`wording.verbal-noun`](./examples.mdx#wording.verbal-noun)                   | Report         | -       | Flags verb stems used as nouns after `の`, such as `結果の確かめ`                                               |
| [`wording.synonyms`](./examples.mdx#wording.synonyms)                     | Report | -       | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` |
| [`wording.technical-style`](./examples.mdx#wording.technical-style) | Report | -       | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling                |
| [`wording.demonstratives`](./examples.mdx#wording.demonstratives) | Report | - | Frequent demonstratives in a paragraph |

## Paragraphs {#paragraphs}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`paragraph.repeated-opening`](./examples.mdx#paragraph.repeated-opening) | Report | - | Identical openings in consecutive paragraphs |

## AI vocabulary, boilerplate and drafts {#ai-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`expression.ai-vocabulary`](./examples.mdx#expression.ai-vocabulary) | Report | - | Frequent AI vocabulary, phrases, metaphors, calques, thin evaluations, negative parallelism, vague attribution, loanwords and hype |
| [`expression.boilerplate`](./examples.mdx#expression.boilerplate) | Report | - | Stock openers, previews, restatements and count announcements |
| [`expression.draft-residue`](./examples.mdx#expression.draft-residue) | Report | - | Draft instructions, placeholders, chat replies, citation markers, wrapped fences and unfinished tasks |

## Markdown, dates and links {#general}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`markdown.emphasis`](./examples.mdx#markdown.emphasis) | Fix and report | - | Broken bold markup, list decoration, emphasis and emoji |
| [`markdown.colon`](./examples.mdx#markdown.colon)   | Report | -       | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block            |
| [`markdown.date-weekday-mismatch`](./examples.mdx#markdown.date-weekday-mismatch) | Report | On      | Flags dates followed by a weekday in parentheses that falls on a different day of the week                            |
| [`markdown.date-consistency`](./examples.mdx#markdown.date-consistency) | Report | - | Flags invalid dates and inconsistencies between Gregorian dates and Japanese eras |
| [`markdown.list-count-mismatch`](./examples.mdx#markdown.list-count-mismatch) | Report | - | Flags a mismatch between an announced item count and the following list |
| [`markdown.links`](./examples.mdx#skipped)                        | Report | -       | Flags missing local link targets, failed URL requests, and redirects. External URLs are checked only by `jafix check` |

## English spelling and style {#english}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`english.terminology`](./examples.mdx#english.terminology)                 | Fix and report | -       | Checks the spelling and capitalization of technical terms, brands, and abbreviations. Applies replacements from your `terms` setting and reports matches from the built-in dictionary |
| [`english.spelling`](./examples.mdx#english.spelling) | Report | - | English dictionary and common spelling errors |
| [`english.write-good`](./examples.mdx#english.write-good)                   | Report         | -       | Flags patterns such as vague words, passive voice, and redundant phrases                                                                                                              |

## Dictionaries and patterns {#custom-rules-and-filters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`custom.prh`](./examples.mdx#custom.prh)                                      | Fix and report | -       | Applies replacements from the prh dictionaries specified in `rulePaths`                            |
| [`custom.pattern`](./examples.mdx#custom.pattern) | Fix and report | -       | Applies the `replace` value to a match in `patterns` when provided and reports the match otherwise |

## Anti-AI-slop checks {#anti-ai-slop}

`presets = ["anti-ai-slop"]` checks draft residue, stock openers and summaries, AI vocabulary and list decoration. Within `expression.ai-vocabulary` it selects hype, metaphors and phrases.

## Japanese translation style guide {#jtf-style}

Select checks from the [JTF style guide](https://www.jtf.jp/tips/styleguide) individually in the [options table](../reference/rule-options.md#groups). To flag half-width parentheses in Japanese and keep spacing and matching checks, include all three settings in the [bracket example](../guides/configuration.md#rules).
