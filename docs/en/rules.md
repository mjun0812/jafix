# Rules

jafix has 44 built-in rules.
Switch them by rule ID or preset name under `[builtin]` in the [configuration](./configuration.md#rules).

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
| [`ja-brackets`](./rule-examples.mdx#ja-brackets) | Fix and report | On | Bracket width, spacing and matching brackets and quotes |
| [`ja-spacing`](./rule-examples.mdx#ja-spacing) | Fix and report | On | Spacing around alphanumerics, full-width characters and slashes |
| [`ja-inline-spacing`](./rule-examples.mdx#ja-inline-spacing) | Fix and report | - | Checks spacing around code, emphasis, links and bold text |
| [`alphabet-width`](./rule-examples.mdx#alphabet-width) | Fix and report | - | Standardizes the width of Latin letters |
| [`ja-katakana`](./rule-examples.mdx#ja-katakana) | Fix and report | - | Katakana width, spelling, long vowels, middle dots and spacing |

## Characters and numbers {#characters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`ja-number`](./rule-examples.mdx#ja-number) | Fix and report | - | Numerals, digit width, decimal marks, counters and ranges |
| [`ja-common-kanji`](./rule-examples.mdx#ja-common-kanji)                       | Report         | -       | Flags kanji outside the jōyō kanji list                                      |
| [`ja-hiragana`](./rule-examples.mdx#ja-hiragana) | Report | - | Checks hiragana usage by part of speech or dictionary |
| [`no-kangxi-radicals`](./rule-examples.mdx#no-kangxi-radicals)                                                           | Fix            | On      | Replaces Kangxi radical characters with their corresponding kanji                                                                  |
| [`no-nfd`](./rule-examples.mdx#no-nfd)                                                         | Fix and report | On      | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose |
| [`invisible-characters`](./rule-examples.mdx#invisible-characters) | Fix | On | Removal of control characters and zero-width spaces |
| [`ja-unnatural-alphabet`](./rule-examples.mdx#ja-unnatural-alphabet)                           | Report         | -       | Flags a single Latin letter between Japanese characters                                                               |

## Punctuation and symbols {#punctuation}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`ja-period`](./rule-examples.mdx#ja-period) | Report | - | Periods at paragraph ends, in headings and before closing brackets |
| [`ja-punctuation`](./rule-examples.mdx#ja-punctuation) | Report | - | Japanese punctuation, commas, periods, colons and semicolons |
| [`ja-comma-count`](./rule-examples.mdx#ja-comma-count) | Report | - | Limits commas and Japanese commas separately |
| [`no-short-topic-comma`](./rule-examples.mdx#no-short-topic-comma)           | Report | -       | Flags a Japanese comma immediately after `は` when it marks a short topic                                 |
| [`ja-sentence-marks`](./rule-examples.mdx#ja-sentence-marks) | Report | - | Checks use, width and spacing of exclamation and question marks |
| [`ja-dash`](./rule-examples.mdx#ja-dash) | Report | - | Dash and hyphen forms and usage |

## Sentence structure and style {#technical-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`sentence-length`](./rule-examples.mdx#sentence-length)                                       | Report         | -       | Flags sentences that exceed the length limit                                                                          |
| [`max-kanji-continuous-len`](./rule-examples.mdx#max-kanji-continuous-len)                     | Report         | -       | Flags runs of consecutive kanji that exceed the limit                                                                 |
| [`ja-style`](./rule-examples.mdx#ja-style) | Report | - | Checks prose style across headings, paragraphs, lists and captions |
| [`ja-repetition`](./rule-examples.mdx#ja-repetition) | Report | - | Repeated particles, adversative が and conjunctions |
| [`ja-no-successive-word`](./rule-examples.mdx#ja-no-successive-word)                           | Report         | On      | Flags repeated words and certain repeated marks, including brackets                                                   |
| [`no-double-negative-ja`](./rule-examples.mdx#no-double-negative-ja)                           | Report         | -       | Flags double negatives such as `ないこともない`                                                                       |
| [`ja-inflection`](./rule-examples.mdx#ja-inflection) | Report | - | Missing ら and extra or missing さ |
| [`ja-enumeration`](./rule-examples.mdx#ja-enumeration) | Report | - | Runs of short sentences, noun and verb lists and noun endings |

## Wording {#japanese-wording}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`ja-no-abusage`](./rule-examples.mdx#ja-no-abusage)                                           | Report         | -       | Flags listed usage errors, such as `値を返却する`                                                                     |
| [`ja-no-redundant-expression`](./rule-examples.mdx#ja-no-redundant-expression)                 | Report         | -       | Flags redundant expressions such as `することができる`                                                                |
| [`ja-hedging`](./rule-examples.mdx#ja-hedging) | Report | - | Hedges and tentative endings |
| [`ja-verbal-noun`](./rule-examples.mdx#ja-verbal-noun)                   | Report         | -       | Flags verb stems used as nouns after `の`, such as `結果の確かめ`                                               |
| [`ja-synonyms`](./rule-examples.mdx#ja-synonyms)                     | Report | -       | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` |
| [`technical-style`](./rule-examples.mdx#technical-style) | Report | -       | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling                |

## AI vocabulary, boilerplate and drafts {#ai-writing}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`ai-vocabulary`](./rule-examples.mdx#ai-vocabulary) | Report | - | Frequent AI vocabulary, phrases, metaphors, loanwords and hype |
| [`ja-boilerplate`](./rule-examples.mdx#ja-boilerplate) | Report | - | Stock openers, previews, restatements and count announcements |
| [`draft-residue`](./rule-examples.mdx#draft-residue) | Report | - | Draft instructions, placeholders, chat replies and unfinished tasks |

## Markdown, dates and links {#general}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`markdown-emphasis`](./rule-examples.mdx#markdown-emphasis) | Fix and report | - | Broken bold markup, list decoration, emphasis and emoji |
| [`markdown-colon`](./rule-examples.mdx#markdown-colon)   | Report | -       | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block            |
| [`date-weekday-mismatch`](./rule-examples.mdx#date-weekday-mismatch) | Report | On      | Flags dates followed by a weekday in parentheses that falls on a different day of the week                            |
| [`no-dead-link`](./rule-examples.mdx#skipped)                        | Report | -       | Flags missing local link targets, failed URL requests, and redirects. External URLs are checked only by `jafix check` |

## English spelling and style {#english}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`terminology`](./rule-examples.mdx#terminology)                 | Fix and report | -       | Checks the spelling and capitalization of technical terms, brands, and abbreviations. Applies replacements from your `terms` setting and reports matches from the built-in dictionary |
| [`spelling`](./rule-examples.mdx#spelling) | Report | - | English dictionary and common spelling errors |
| [`write-good`](./rule-examples.mdx#write-good)                   | Report         | -       | Flags patterns such as vague words, passive voice, and redundant phrases                                                                                                              |

## Dictionaries and patterns {#custom-rules-and-filters}

| Rule ID | Kind | Default | Description |
| --- | --- | --- | --- |
| [`prh`](./rule-examples.mdx#prh)                                      | Fix and report | -       | Applies replacements from the prh dictionaries specified in `rulePaths`                            |
| [`@textlint-rule/pattern`](./rule-examples.mdx#textlint-rule-pattern) | Fix and report | -       | Applies the `replace` value to a match in `patterns` when provided and reports the match otherwise |

## Anti-AI-slop checks {#anti-ai-slop}

`preset-anti-ai-slop = true` checks draft residue, stock openers and summaries, AI vocabulary and list decoration. Within `ai-vocabulary` it selects hype, metaphors and phrases.

## Japanese translation style guide {#jtf-style}

Use `preset-jtf-style = true` to follow the [JTF style guide](https://www.jtf.jp/tips/styleguide). This flags half-width parentheses in Japanese and stops default conversion to half-width. See [individual settings](./rule-options.md#groups) for the other checks.
