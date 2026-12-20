# Rules

jafix has 44 built-in rules.
Use `presets` or select individual rules under `[rules]` in the [configuration](./configuration.md#rules).

| Column  | Meaning                                                                                                               |
| ------- | --------------------------------------------------------------------------------------------------------------------- |
| Action  | **Fix** rules are applied by `jafix fix` and the hooks. **Report** rules only flag findings. `jafix check` lists both |
| Default | **On** marks the 7 rules that run without configuration. **-** marks rules you add in the configuration              |

See [Rule options](./rule-options.md) for options and defaults, and [Rule behavior](./rule-behavior.md) for details on how jafix applies rules. [Rule examples](./rule-examples.mdx) shows how each rule changes text, with one image per rule. Each rule ID in the tables links to its example.

Run `jafix rules` to see which rules your configuration enables.

```sh
jafix rules docs/guide.md
```

It prints one rule per line as three tab-separated fields. The first field is the rule ID. The second is `有効` (enabled) or `無効` (disabled) after applying the global and project settings. The third lists the presets that include the rule, or `-` if no preset does. This `-` differs from the `-` in the Default column above. When you pass a file or directory, jafix answers with the project settings found from that path. File exclusions (`exclude` and `report-exclude`) are not applied, so a rule enabled by the settings shows `有効` even for an excluded file.

A rule shows as enabled if any of its checks are enabled. See [individual settings](./rule-options.md#groups) for details and defaults.

## Brackets, spacing and width {#spacing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`typography.brackets`](./rule-examples.mdx#typography.brackets) | Fix and report | On | Bracket width, spacing and matching brackets and quotes |
| [`typography.spacing`](./rule-examples.mdx#typography.spacing) | Fix and report | On | Spacing around alphanumerics, full-width characters and slashes |
| [`typography.inline-spacing`](./rule-examples.mdx#typography.inline-spacing) | Fix and report | - | Checks spacing around code, emphasis, links and bold text |
| [`typography.alphabet-width`](./rule-examples.mdx#typography.alphabet-width) | Fix and report | - | Standardizes the width of Latin letters |
| [`typography.katakana`](./rule-examples.mdx#typography.katakana) | Fix and report | - | Katakana width, spelling, long vowels, middle dots and spacing |

## Characters and numbers {#characters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`characters.number`](./rule-examples.mdx#characters.number) | Fix and report | - | Numerals, digit width, decimal marks, counters and ranges |
| [`characters.common-kanji`](./rule-examples.mdx#characters.common-kanji)                       | Report         | -       | Flags kanji outside the jōyō kanji list                                      |
| [`characters.hiragana`](./rule-examples.mdx#characters.hiragana) | Report | - | Checks hiragana usage by part of speech or dictionary |
| [`characters.kangxi-radicals`](./rule-examples.mdx#characters.kangxi-radicals)                                                           | Fix            | On      | Replaces Kangxi radical characters with their corresponding kanji                                                                  |
| [`characters.normalization`](./rule-examples.mdx#characters.normalization)                                                         | Fix and report | On      | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose |
| [`characters.invisible`](./rule-examples.mdx#characters.invisible) | Fix | On | Removal of control characters and zero-width spaces |
| [`characters.unnatural-alphabet`](./rule-examples.mdx#characters.unnatural-alphabet)                           | Report         | -       | Flags a single Latin letter between Japanese characters                                                               |

## Punctuation and symbols {#punctuation}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`punctuation.period`](./rule-examples.mdx#punctuation.period) | Report | - | Periods at paragraph ends, in headings and before closing brackets |
| [`punctuation.marks`](./rule-examples.mdx#punctuation.marks) | Report | - | Japanese punctuation, commas, periods, colons and semicolons |
| [`punctuation.comma-count`](./rule-examples.mdx#punctuation.comma-count) | Report | - | Limits commas and Japanese commas separately |
| [`punctuation.short-topic-comma`](./rule-examples.mdx#punctuation.short-topic-comma)           | Report | -       | Flags a Japanese comma immediately after `は` when it marks a short topic                                 |
| [`punctuation.sentence-marks`](./rule-examples.mdx#punctuation.sentence-marks) | Report | - | Checks use, width and spacing of exclamation and question marks |
| [`punctuation.dash`](./rule-examples.mdx#punctuation.dash) | Report | - | Dash and hyphen forms and usage |

## Sentence structure and style {#technical-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`sentence.length`](./rule-examples.mdx#sentence.length)                                       | Report         | -       | Flags sentences that exceed the length limit                                                                          |
| [`sentence.kanji-run`](./rule-examples.mdx#sentence.kanji-run)                     | Report         | -       | Flags runs of consecutive kanji that exceed the limit                                                                 |
| [`sentence.style`](./rule-examples.mdx#sentence.style) | Report | - | Checks prose style across headings, paragraphs, lists and captions |
| [`sentence.repetition`](./rule-examples.mdx#sentence.repetition) | Report | - | Repeated particles, adversative が and conjunctions |
| [`sentence.successive-word`](./rule-examples.mdx#sentence.successive-word)                           | Report         | On      | Flags repeated words and certain repeated marks, including brackets                                                   |
| [`sentence.double-negative`](./rule-examples.mdx#sentence.double-negative)                           | Report         | -       | Flags double negatives such as `ないこともない`                                                                       |
| [`sentence.inflection`](./rule-examples.mdx#sentence.inflection) | Report | - | Missing ら and extra or missing さ |
| [`sentence.enumeration`](./rule-examples.mdx#sentence.enumeration) | Report | - | Runs of short sentences, noun and verb lists and noun endings |

## Wording {#japanese-wording}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`wording.misuse`](./rule-examples.mdx#wording.misuse)                                           | Report         | -       | Flags listed usage errors, such as `値を返却する`                                                                     |
| [`wording.redundancy`](./rule-examples.mdx#wording.redundancy)                 | Report         | -       | Flags redundant expressions such as `することができる`                                                                |
| [`wording.hedging`](./rule-examples.mdx#wording.hedging) | Report | - | Hedges and tentative endings |
| [`wording.verbal-noun`](./rule-examples.mdx#wording.verbal-noun)                   | Report         | -       | Flags verb stems used as nouns after `の`, such as `結果の確かめ`                                               |
| [`wording.synonyms`](./rule-examples.mdx#wording.synonyms)                     | Report | -       | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` |
| [`wording.technical-style`](./rule-examples.mdx#wording.technical-style) | Report | -       | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling                |

## AI vocabulary, boilerplate and drafts {#ai-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`expression.ai-vocabulary`](./rule-examples.mdx#expression.ai-vocabulary) | Report | - | Frequent AI vocabulary, phrases, metaphors, loanwords and hype |
| [`expression.boilerplate`](./rule-examples.mdx#expression.boilerplate) | Report | - | Stock openers, previews, restatements and count announcements |
| [`expression.draft-residue`](./rule-examples.mdx#expression.draft-residue) | Report | - | Draft instructions, placeholders, chat replies and unfinished tasks |

## Markdown, dates and links {#general}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`markdown.emphasis`](./rule-examples.mdx#markdown.emphasis) | Fix and report | - | Broken bold markup, list decoration, emphasis and emoji |
| [`markdown.colon`](./rule-examples.mdx#markdown.colon)   | Report | -       | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block            |
| [`markdown.date-weekday-mismatch`](./rule-examples.mdx#markdown.date-weekday-mismatch) | Report | On      | Flags dates followed by a weekday in parentheses that falls on a different day of the week                            |
| [`markdown.links`](./rule-examples.mdx#skipped)                        | Report | -       | Flags missing local link targets, failed URL requests, and redirects. External URLs are checked only by `jafix check` |

## English spelling and style {#english}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`english.terminology`](./rule-examples.mdx#english.terminology)                 | Fix and report | -       | Checks the spelling and capitalization of technical terms, brands, and abbreviations. Applies replacements from your `terms` setting and reports matches from the built-in dictionary |
| [`english.spelling`](./rule-examples.mdx#english.spelling) | Report | - | English dictionary and common spelling errors |
| [`english.write-good`](./rule-examples.mdx#english.write-good)                   | Report         | -       | Flags patterns such as vague words, passive voice, and redundant phrases                                                                                                              |

## Dictionaries and patterns {#custom-rules-and-filters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`custom.prh`](./rule-examples.mdx#custom.prh)                                      | Fix and report | -       | Applies replacements from the prh dictionaries specified in `rulePaths`                            |
| [`custom.pattern`](./rule-examples.mdx#custom.pattern) | Fix and report | -       | Applies the `replace` value to a match in `patterns` when provided and reports the match otherwise |

## Anti-AI-slop checks {#anti-ai-slop}

`presets = ["anti-ai-slop"]` checks draft residue, stock openers and summaries, AI vocabulary and list decoration. Within `expression.ai-vocabulary` it selects hype, metaphors and phrases.

## Japanese translation style guide {#jtf-style}

Select checks from the [JTF style guide](https://www.jtf.jp/tips/styleguide) individually in the [options table](./rule-options.md#groups). To flag half-width parentheses in Japanese and keep spacing and matching checks, include all three settings in the [bracket example](./configuration.md#rules).
