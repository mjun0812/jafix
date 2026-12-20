# Rules

jafix has 83 built-in rules.
Switch them by rule ID or preset name under `[builtin]` in the [configuration](./configuration.md#rules).

| Column  | Meaning                                                                                                               |
| ------- | --------------------------------------------------------------------------------------------------------------------- |
| Action  | **Fix** rules are applied by `jafix fix` and the hooks. **Report** rules only flag findings. `jafix check` lists both |
| Default | **On** marks the 10 rules that run without configuration. **-** marks rules you add in the configuration              |

See [Rule options](./rule-options.md) for options and defaults, and [Rule behavior](./rule-behavior.md) for details on how jafix applies rules. [Rule examples](./rule-examples.mdx) shows how each rule changes text, with one image per rule. Each rule ID in the tables links to its example.

Run `jafix rules` to see which rules your configuration enables.

```sh
jafix rules docs/guide.md
```

It prints one rule per line as three tab-separated fields. The first field is the rule ID. The second is `有効` (enabled) or `無効` (disabled) after applying the global and project settings. The third lists the presets that include the rule, or `-` if no preset does. This `-` differs from the `-` in the Default column above. When you pass a file or directory, jafix answers with the project settings found from that path. File exclusions (`exclude` and `report-exclude`) are not applied, so a rule enabled by the settings shows `有効` even for an excluded file.

## jafix-specific fixes {#jafix}

| Rule ID                                                                       | Action | Default | What it does                                                            |
| ----------------------------------------------------------------------------- | ------ | ------- | ----------------------------------------------------------------------- |
| [`fullwidth-paren`](./rule-examples.mdx#fullwidth-paren)                       | Fix    | On      | Converts full-width parentheses to half-width                           |
| [`ja-alnum-spacing`](./rule-examples.mdx#ja-alnum-spacing) | Fix and report | On | Checks spacing between Japanese and alphanumerics or across character widths |
| [`ja-paren-spacing`](./rule-examples.mdx#ja-paren-spacing) | Fix and report | On | Checks spacing around parentheses and brackets |

## Japanese technical writing {#technical-writing}

Set `preset-ja-technical-writing = true` to enable all 22 rules below.
Set `sentence-length = true` to add the sentence-length check to the default rules.

| Rule ID                                                                                       | Action         | Default | What it does                                                                                                          |
| --------------------------------------------------------------------------------------------- | -------------- | ------- | --------------------------------------------------------------------------------------------------------------------- |
| [`sentence-length`](./rule-examples.mdx#sentence-length)                                       | Report         | -       | Flags sentences that exceed the length limit                                                                          |
| [`ja-comma-count`](./rule-examples.mdx#ja-comma-count) | Report | - | Limits commas and Japanese commas separately |
| [`max-kanji-continuous-len`](./rule-examples.mdx#max-kanji-continuous-len)                     | Report         | -       | Flags runs of consecutive kanji that exceed the limit                                                                 |
| [`arabic-kanji-numbers`](./rule-examples.mdx#arabic-kanji-numbers)                             | Report         | -       | Checks where to use Arabic numerals or kanji numerals                                                                 |
| [`ja-no-mixed-period`](./rule-examples.mdx#ja-no-mixed-period)                                 | Report         | -       | Flags paragraph-ending punctuation, including missing Japanese full stops where required                              |
| [`no-nfd`](./rule-examples.mdx#no-nfd)                                                         | Fix and report | On      | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose |
| [`no-invalid-control-character`](./rule-examples.mdx#no-invalid-control-character)             | Fix            | On      | Removes disallowed control characters                                                                                 |
| [`no-zero-width-spaces`](./rule-examples.mdx#no-zero-width-spaces)                             | Fix            | On      | Removes zero-width spaces                                                                                             |
| [`ja-sentence-marks`](./rule-examples.mdx#ja-sentence-marks) | Report | - | Checks use, width and spacing of exclamation and question marks |
| [`ja-katakana`](./rule-examples.mdx#ja-katakana) | Fix and report | - | Checks katakana width, spelling and middle dots |
| [`ja-unnatural-alphabet`](./rule-examples.mdx#ja-unnatural-alphabet)                           | Report         | -       | Flags a single Latin letter between Japanese characters                                                               |
| [`ja-pairs`](./rule-examples.mdx#ja-pairs) | Report | On | Checks matching brackets and quotation marks |
| [`no-doubled-joshi`](./rule-examples.mdx#no-doubled-joshi)                                     | Report         | -       | Flags repeated particles close together in a sentence                                                                 |
| [`no-doubled-conjunctive-particle-ga`](./rule-examples.mdx#no-doubled-conjunctive-particle-ga) | Report         | -       | Flags sentences with two or more uses of the adversative particle `が`                                                |
| [`no-doubled-conjunction`](./rule-examples.mdx#no-doubled-conjunction)                         | Report         | -       | Flags repetition of the first conjunction in sentences that contain one within the same paragraph                     |
| [`ja-style`](./rule-examples.mdx#ja-style) | Report | - | Checks prose style across headings, paragraphs, lists and captions |
| [`no-double-negative-ja`](./rule-examples.mdx#no-double-negative-ja)                           | Report         | -       | Flags double negatives such as `ないこともない`                                                                       |
| [`no-dropping-the-ra`](./rule-examples.mdx#no-dropping-the-ra)                                 | Report         | -       | Flags forms that drop `ら`, such as `見れる`                                                                          |
| [`ja-no-weak-phrase`](./rule-examples.mdx#ja-no-weak-phrase)                                   | Report         | -       | Flags hedges such as `かも` and `思う`                                                                                |
| [`ja-no-successive-word`](./rule-examples.mdx#ja-no-successive-word)                           | Report         | On      | Flags repeated words and certain repeated marks, including brackets                                                   |
| [`ja-no-abusage`](./rule-examples.mdx#ja-no-abusage)                                           | Report         | -       | Flags listed usage errors, such as `値を返却する`                                                                     |
| [`ja-no-redundant-expression`](./rule-examples.mdx#ja-no-redundant-expression)                 | Report         | -       | Flags redundant expressions such as `することができる`                                                                |

## Patterns common in AI writing {#ai-writing}

Set `"@textlint-ja/preset-ai-writing" = true` to enable five rules covering list formatting and wording in technical prose.
The `preset-ai-words-ja = true` setting enables `no-ai-words`.
Set `no-short-topic-comma = true` separately to check commas after short topics.

| Rule ID                                                                     | Action | Default | What it does                                                                                              |
| --------------------------------------------------------------------------- | ------ | ------- | --------------------------------------------------------------------------------------------------------- |
| [`no-ai-list-formatting`](./rule-examples.mdx#no-ai-list-formatting)         | Report | -       | Flags patterns such as bold text followed by a colon at the start of a list item, and emoji in list items |
| [`no-ai-hype-expressions`](./rule-examples.mdx#no-ai-hype-expressions)       | Report | -       | Flags listed hype expressions such as `革命的な`, meaning “revolutionary”                                 |
| [`no-ai-emphasis-patterns`](./rule-examples.mdx#no-ai-emphasis-patterns)     | Report | -       | Flags patterns such as combining emoji with bold text or using bold text inside headings                  |
| [`no-ai-colon-continuation`](./rule-examples.mdx#no-ai-colon-continuation)   | Report | -       | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block            |
| [`ai-tech-writing-guideline`](./rule-examples.mdx#ai-tech-writing-guideline) | Report | -       | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling                |
| [`no-ai-words`](./rule-examples.mdx#no-ai-words)                             | Report | -       | Flags words common in AI writing by matching their base form and part of speech                           |
| [`no-short-topic-comma`](./rule-examples.mdx#no-short-topic-comma)           | Report | -       | Flags a Japanese comma immediately after `は` when it marks a short topic                                 |

### Anti-AI-slop checks {#anti-ai-slop}

The jafix preset `preset-anti-ai-slop = true` enables the following eight report rules.
It works with any [proofreading level](./configuration.md#levels).
Individual rule IDs in the same `[builtin]` table take precedence.

- Draft residue: [`draft-residue`](./rule-examples.mdx#draft-residue).
- Stock openers and restatements: [`yomiyasu-meta-filler`](./rule-examples.mdx#yomiyasu-meta-filler), [`yomiyasu-summary-restatement`](./rule-examples.mdx#yomiyasu-summary-restatement), and [`yomiyasu-count-declaration`](./rule-examples.mdx#yomiyasu-count-declaration).
- Words and phrases common in AI writing: [`yomiyasu-ai-phrase`](./rule-examples.mdx#yomiyasu-ai-phrase) and [`yomiyasu-slop-vocabulary`](./rule-examples.mdx#yomiyasu-slop-vocabulary).
- [`no-ai-hype-expressions`](./rule-examples.mdx#no-ai-hype-expressions) flags exaggerated wording, and [`no-ai-list-formatting`](./rule-examples.mdx#no-ai-list-formatting) flags list formatting patterns.

### Rules adapted from yomiyasu {#yomiyasu}

Enable these rules individually. The anti-AI-slop preset includes six of them. All 18 are off by default. `yomiyasu-bold-not-rendered` fixes the pairs it can confirm a repair for and flags the rest. The other 17 rules only report.

| Rule ID                                                                           | Action         | Default | What it does                                                                                                    |
| --------------------------------------------------------------------------------- | -------------- | ------- | --------------------------------------------------------------------------------------------------------------- |
| [`yomiyasu-bold-not-rendered`](./rule-examples.mdx#yomiyasu-bold-not-rendered)     | Fix and report | -       | Fixes pairs of `**` that appear as literal text instead of rendering as bold, and flags the pairs it cannot fix |
| [`draft-residue`](./rule-examples.mdx#draft-residue) | Report | - | Flags drafting instructions, placeholders and chat replies |
| [`yomiyasu-meta-filler`](./rule-examples.mdx#yomiyasu-meta-filler)                 | Report         | -       | Flags stock openers and closers left in prose, such as `重要なのは` and `いかがでしたでしょうか`                |
| [`yomiyasu-summary-restatement`](./rule-examples.mdx#yomiyasu-summary-restatement) | Report         | -       | Flags sentences that restate a point starting with `まとめると、` or `総じて、`                                 |
| [`yomiyasu-meta-intro`](./rule-examples.mdx#yomiyasu-meta-intro)                   | Report         | -       | Flags previews that start with `本記事では`                                                                     |
| [`yomiyasu-count-declaration`](./rule-examples.mdx#yomiyasu-count-declaration)     | Report         | -       | Flags count announcements such as `ポイントは3つです`                                                           |
| [`yomiyasu-ai-phrase`](./rule-examples.mdx#yomiyasu-ai-phrase)                     | Report         | -       | Flags phrases common in AI writing, such as `多岐にわたる` and `が求められている`                               |
| [`yomiyasu-short-mochiron`](./rule-examples.mdx#yomiyasu-short-mochiron)           | Report         | -       | Flags short sentences in which only a few words follow a leading `もちろん、`                                   |
| [`yomiyasu-say-hedge`](./rule-examples.mdx#yomiyasu-say-hedge)                     | Report         | -       | Flags sentences ending in `と言えるでしょう`                                                                    |
| [`yomiyasu-fragment-run`](./rule-examples.mdx#yomiyasu-fragment-run)               | Report         | -       | Flags runs of three or more very short sentences, such as `速い。軽い。安い。`                                  |
| [`yomiyasu-cleft-list-ending`](./rule-examples.mdx#yomiyasu-cleft-list-ending)     | Report         | -       | Flags sentences that follow `〜のは、` with a list of nouns and no predicate                                    |
| [`yomiyasu-copy-comma-noun`](./rule-examples.mdx#yomiyasu-copy-comma-noun)         | Report         | -       | Flags sentences that put a comma between a modifier and a short final noun, such as `軽い、美しい仕様。`        |
| [`yomiyasu-bare-verb-chain`](./rule-examples.mdx#yomiyasu-bare-verb-chain)         | Report         | -       | Flags sentences that list verbs with commas and no subject or object, such as `書く、試す、直す。`              |
| [`ja-dash`](./rule-examples.mdx#ja-dash) | Report | - | Checks dash forms and usage |
| [`yomiyasu-emoji-prohibited`](./rule-examples.mdx#yomiyasu-emoji-prohibited)       | Report         | -       | Flags emoji in prose                                                                                            |
| [`yomiyasu-renyo-noun`](./rule-examples.mdx#yomiyasu-renyo-noun)                   | Report         | -       | Flags verb stems used as nouns after `の`, such as `結果の確かめ`                                               |
| [`yomiyasu-slop-vocabulary`](./rule-examples.mdx#yomiyasu-slop-vocabulary)         | Report         | -       | Flags figurative words common in AI writing, such as `解像度`, `手触り`, and `羅針盤`                           |
| [`yomiyasu-katakana-term`](./rule-examples.mdx#yomiyasu-katakana-term)             | Report         | -       | Flags katakana loanwords that tend to lose meaning, such as `シナジー` and `ロードマップ`                       |

## Spacing and character forms {#spacing}

Set `preset-ja-spacing = true` to enable seven rules.
The preset enables code and link checks under `ja-inline-spacing`. Select emphasis and bold explicitly.
The two character-form rules are outside this preset. Of those two, `no-kangxi-radicals` is enabled by default.

| Rule ID                                                                                                                 | Action         | Default | What it does                                                                                                                       |
| ----------------------------------------------------------------------------------------------------------------------- | -------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| [`ja-nakaguro-or-halfwidth-space-between-katakana`](./rule-examples.mdx#ja-nakaguro-or-halfwidth-space-between-katakana) | Report         | -       | Flags full-width spaces between katakana words                                                                                     |
| [`ja-no-space-around-slash`](./rule-examples.mdx#ja-no-space-around-slash)                                               | Fix            | -       | Removes spaces around slashes                                                                                                      |
| [`ja-no-space-between-full-width`](./rule-examples.mdx#ja-no-space-between-full-width)                                   | Fix            | -       | Removes half-width spaces between full-width characters                                                                            |
| [`ja-inline-spacing`](./rule-examples.mdx#ja-inline-spacing) | Fix and report | - | Checks spacing around code, emphasis, links and bold text |
| [`alphabet-width`](./rule-examples.mdx#alphabet-width) | Fix and report | - | Standardizes the width of Latin letters |
| [`no-kangxi-radicals`](./rule-examples.mdx#no-kangxi-radicals)                                                           | Fix            | On      | Replaces Kangxi radical characters with their corresponding kanji                                                                  |

## Japanese translation style guide {#jtf-style}

The Japan Translation Federation (JTF) publishes a [style guide for translators working into Japanese](https://www.jtf.jp/tips/styleguide) to help them use consistent spelling and punctuation.

The JTF preset enables 24 rules, including rules listed above. See the [settings table](./rule-options.md#groups) for individual checks.
Quote JTF rule IDs when using them as TOML keys.

The JTF parentheses rule calls for full-width parentheses. jafix's `fullwidth-paren` rule, enabled by default, converts them to half-width.
When enabling the preset, disable one of these rules according to the style you want.
This example selects full-width parentheses for Japanese prose.

```toml
[builtin]
preset-jtf-style = true
fullwidth-paren = false
```

### Prose style and punctuation {#jtf-prose}

| Rule ID                                                    | Action | Default | What it does                                                                                  |
| ---------------------------------------------------------- | ------ | ------- | --------------------------------------------------------------------------------------------- |
| [`1.1.2.見出し`](./rule-examples.mdx#1.1.2)                 | Report | -       | Flags Japanese full stops at the end of headings                                              |
| [`1.2.1.句点(。)と読点(、)`](./rule-examples.mdx#1.2.1)     | Report | -       | Flags half-width commas and periods used as Japanese punctuation                              |
| [`1.2.2.ピリオド(.)とカンマ(,)`](./rule-examples.mdx#1.2.2) | Report | -       | Flags full-width commas and periods                                                           |

### Characters and terms {#jtf-characters}

| Rule ID                                                        | Action         | Default | What it does                                                                 |
| -------------------------------------------------------------- | -------------- | ------- | ---------------------------------------------------------------------------- |
| [`2.1.2.漢字`](./rule-examples.mdx#2.1.2)                       | Report         | -       | Flags kanji outside the jōyō kanji list                                      |
| [`2.1.6.カタカナの長音`](./rule-examples.mdx#2.1.6)             | Report         | -       | Checks the use of a final long vowel mark in listed katakana words           |
| [`2.1.8.算用数字`](./rule-examples.mdx#2.1.8)                   | Fix            | -       | Converts full-width Arabic numerals to half-width                            |
| [`2.1.10.算用数字の位取りの表記`](./rule-examples.mdx#2.1.10)   | Report         | -       | Flags commas used as decimal separators                                      |
| [`2.2.3.一部の助数詞の表記`](./rule-examples.mdx#2.2.3)         | Report         | -       | Flags listed counter spellings, such as `ヶ月` after a number                |

### Symbols and brackets {#jtf-punctuation}

| Rule ID                                                    | Action | Default | What it does                                                                                                                  |
| ---------------------------------------------------------- | ------ | ------- | ----------------------------------------------------------------------------------------------------------------------------- |
| [`4.1.1.句点(。)`](./rule-examples.mdx#4.1.1)               | Report | -       | Flags Japanese full stops just before closing brackets                                                                        |
| [`4.2.5.波線(〜)`](./rule-examples.mdx#4.2.5)               | Report | -       | Flags half-width tildes in numeric ranges                                                                                     |
| [`4.2.6.ハイフン(-)`](./rule-examples.mdx#4.2.6)            | Report | -       | Flags hyphens in Japanese prose                                                                                               |
| [`4.2.7.コロン(：)`](./rule-examples.mdx#4.2.7)             | Report | -       | Flags half-width colons in Japanese prose                                                                                     |
| [`4.2.8.セミコロン(;)`](./rule-examples.mdx#4.2.8)          | Report | -       | Flags semicolons in Japanese prose                                                                                            |
| [`4.3.1.丸かっこ（）`](./rule-examples.mdx#4.3.1)           | Report | -       | Flags half-width parentheses in Japanese prose                                                                                |
| [`4.3.2.大かっこ［］`](./rule-examples.mdx#4.3.2)           | Report | -       | Flags half-width square brackets in Japanese prose                                                                            |

## Hiragana, forms with さ, and synonyms {#japanese-wording}

Enable each of these three rules by its ID.
The hiragana checks use part of speech and nearby words to check how a word is used.

| Rule ID                                                                                      | Action | Default | What it does                                                                              |
| -------------------------------------------------------------------------------------------- | ------ | ------- | ----------------------------------------------------------------------------------------- |
| [`ja-hiragana`](./rule-examples.mdx#ja-hiragana) | Report | - | Checks hiragana usage by part of speech or dictionary |
| [`@textlint-ja/no-insert-dropping-sa`](./rule-examples.mdx#textlint-ja-no-insert-dropping-sa) | Report | -       | Flags an extra `さ`, as in `辛さそう`, or a missing `さ`, as in `良そう`                  |
| [`@textlint-ja/no-synonyms`](./rule-examples.mdx#textlint-ja-no-synonyms)                     | Report | -       | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` |

## Language-independent checks {#general}

| Rule ID                                                             | Action | Default | What it does                                                                                                          |
| ------------------------------------------------------------------- | ------ | ------- | --------------------------------------------------------------------------------------------------------------------- |
| [`no-todo`](./rule-examples.mdx#no-todo)                             | Report | -       | Flags `TODO:` and unchecked task items                                                                                |
| [`date-weekday-mismatch`](./rule-examples.mdx#date-weekday-mismatch) | Report | On      | Flags dates followed by a weekday in parentheses that falls on a different day of the week                            |
| [`no-dead-link`](./rule-examples.mdx#skipped)                        | Report | -       | Flags missing local link targets, failed URL requests, and redirects. External URLs are checked only by `jafix check` |

## English spelling and style {#english}

Enable `common-misspellings` on its own to check for frequently misspelled words.
If you already use `spelling`, set it to `false` to limit the check to the list.
When using the dictionary-based `spelling` rule, use `skipPatterns` for names and technical terms used in your project.

| Rule ID                                                         | Action         | Default | What it does                                                                                                                                                                          |
| --------------------------------------------------------------- | -------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`terminology`](./rule-examples.mdx#terminology)                 | Fix and report | -       | Checks the spelling and capitalization of technical terms, brands, and abbreviations. Applies replacements from your `terms` setting and reports matches from the built-in dictionary |
| [`spelling`](./rule-examples.mdx#spelling)                       | Report         | -       | Flags words outside the US English Hunspell dictionary and provides suggestions when configured                                                                                       |
| [`common-misspellings`](./rule-examples.mdx#common-misspellings) | Report         | -       | Shows listed misspellings and their correct forms                                                                                                                                     |
| [`write-good`](./rule-examples.mdx#write-good)                   | Report         | -       | Flags patterns such as vague words, passive voice, and redundant phrases                                                                                                              |

## Custom replacements and filters {#custom-rules-and-filters}

Use dictionaries and patterns under `[builtin]` to specify project terminology or expressions to flag.

| Rule ID                                                              | Action         | Default | What it does                                                                                       |
| -------------------------------------------------------------------- | -------------- | ------- | -------------------------------------------------------------------------------------------------- |
| [`prh`](./rule-examples.mdx#prh)                                      | Fix and report | -       | Applies replacements from the prh dictionaries specified in `rulePaths`                            |
| [`@textlint-rule/pattern`](./rule-examples.mdx#textlint-rule-pattern) | Fix and report | -       | Applies the `replace` value to a match in `patterns` when provided and reports the match otherwise |

Under `[filters]`, `comments` excludes ranges marked by HTML comments, and `allowlist` excludes ranges that match specified patterns. These exclusions apply to fixes and findings.
