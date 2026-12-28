# Rule options

Set options under `[rules]`. Each rule links to its option reference in Japanese. [Configuration syntax](../guides/configuration.md#rules) · [Rule list](../rules/index.md) · [Rule examples](../rules/examples.mdx)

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

Dotted keys and section headers such as `[rules.characters.invisible.control]` define tables. Each table replaces the checks for that rule. Omitted checks from defaults, presets and global settings turn off. Include every check you want to keep. For example, under `[rules]`, use `characters.invisible = { control = { allow = [] }, zeroWidth = true }` to keep removing zero-width spaces.

Each category section below lists its individual setting keys and option details.

## Brackets, spacing and width {#spacing}

| Setting | Check | Enabled by |
| --- | --- | --- |
| [`typography.alphabet-width`](#alphabet-width) | Standardizes Latin letters to the configured half-width or full-width form | - |
| [`typography.brackets.adjacent`](#3.3) | Removes spaces inside and outside brackets. An option can require spaces outside half-width parentheses | - |
| `typography.brackets.angles` | Flags unmatched angle brackets within a paragraph, excluding arrows and operators such as `<=` | - |
| `typography.brackets.asciiQuotes` | Flags an odd number of ASCII double quotation marks in a paragraph | - |
| `typography.brackets.braces` | Flags unmatched braces within a paragraph | - |
| `typography.brackets.doubleQuotes` | Flags unmatched double corner brackets within a paragraph | - |
| `typography.brackets.outer` | Removes spaces between Japanese characters and parentheses | - |
| `typography.brackets.prefer = "全角"` | Flags half-width parentheses in Japanese prose | - |
| `typography.brackets.prefer = "半角"` | Converts full-width parentheses to half-width | - |
| `typography.brackets.quotes` | Flags unmatched Japanese corner brackets within a paragraph | - |
| `typography.brackets.sentence` | Flags unmatched brackets and quotation marks | `technical` |
| `typography.brackets.spacing` | Removes spaces inside and outside the brackets covered by the rule | - |
| `typography.brackets.square` | Flags half-width square brackets in Japanese prose | - |
| [`typography.inline-spacing.code`](#ja-inline-spacing-code) | Checks spaces before and after inline code next to Japanese characters, using separate settings for each side | - |
| [`typography.inline-spacing.emphasis`](#ja-inline-spacing-emphasis) | Checks spaces before and after emphasis next to Japanese characters, using separate settings for each side | - |
| [`typography.inline-spacing.link`](#ja-inline-spacing-link) | Checks spaces before and after links next to Japanese characters, using separate settings for each side | - |
| [`typography.inline-spacing.strong`](#ja-inline-spacing-strong) | Checks spaces before and after bold text next to Japanese characters, using separate settings for each side | - |
| `typography.katakana.longVowel` | Checks the use of a final long vowel mark in listed katakana words | - |
| `typography.katakana.middleDot` | Converts half-width middle dots to full-width | - |
| `typography.katakana.spacing` | Flags full-width spaces between katakana words | - |
| `typography.katakana.spelling` | Converts half-width kana to full-width and flags listed katakana spellings | - |
| `typography.katakana.width` | Converts half-width kana to full-width kana | `technical` |
| `typography.spacing.ascii` | Removes half-width spaces between Japanese characters and half-width letters or digits | - |
| [`typography.spacing.boundary`](#ja-spacing-boundary) | Removes spaces between full-width characters and half-width letters or digits, or reports missing spaces, depending on the setting | - |
| `typography.spacing.fullWidth` | Removes half-width spaces between full-width characters | - |
| `typography.spacing.outer` | Removes spaces between Japanese characters and half-width alphanumerics | - |
| `typography.spacing.slash` | Removes spaces around slashes | - |

### `typography.brackets.adjacent` {#3.3}

[Options and defaults](../../reference/rule-options.md#3.3)

### `typography.spacing.boundary` {#ja-spacing-boundary}

[Options and defaults](../../reference/rule-options.md#ja-spacing-boundary)

### `typography.inline-spacing.code` {#ja-inline-spacing-code}

[Options and defaults](../../reference/rule-options.md#ja-inline-spacing-code)

### `typography.inline-spacing.emphasis` {#ja-inline-spacing-emphasis}

[Options and defaults](../../reference/rule-options.md#ja-inline-spacing-emphasis)

### `typography.inline-spacing.link` {#ja-inline-spacing-link}

[Options and defaults](../../reference/rule-options.md#ja-inline-spacing-link)

### `typography.inline-spacing.strong` {#ja-inline-spacing-strong}

[Options and defaults](../../reference/rule-options.md#ja-inline-spacing-strong)

### `typography.alphabet-width` {#alphabet-width}

[Options and defaults](../../reference/rule-options.md#alphabet-width)

## Characters and numbers {#characters}

| Setting | Check | Enabled by |
| --- | --- | --- |
| [`characters.invisible.control`](#invisible-characters-control) | Removes disallowed control characters | `technical` |
| `characters.invisible.zeroWidth` | Removes zero-width spaces | `technical` |
| `characters.common-kanji` | Flags kanji outside the jōyō kanji list | - |
| [`characters.hiragana.adverb`](#ja-hiragana-adverb) | Flags kanji spellings of adverbs normally written in hiragana, such as `既に` | - |
| [`characters.hiragana.auxiliary`](#ja-hiragana-auxiliary) | Flags auxiliary verbs written in kanji, such as `致し` in `お願い致します` | - |
| `characters.hiragana.dictionary` | Flags kanji spellings such as `予め` where the dictionary calls for hiragana | - |
| [`characters.hiragana.noun`](#ja-hiragana-noun) | Flags formal nouns written in kanji, with options to exclude `ほう` and `うえ` | - |
| `characters.hiragana.pronoun` | Flags kanji spellings of pronouns normally written in hiragana, such as `何処` | - |
| [`characters.katakana-lookalikes`](#katakana-lookalikes) | Flags lookalike kanji in listed katakana words | - |
| `characters.number.counter` | Flags listed counter spellings, such as `ヶ月` after a number | - |
| `characters.number.decimal` | Flags commas used as decimal separators | - |
| `characters.number.notation` | Checks where to use Arabic numerals or kanji numerals. In `一つ返事で三つ`, it flags only `三つ` because `一つ返事` is an exception. | `technical` |
| `characters.number.range` | Flags half-width tildes in numeric ranges | - |
| [`characters.number-conversion`](#number-conversion) | Checks conversions for percentages and large numbers | - |
| [`characters.number-range-consistency`](#number-range-consistency) | Flags empty ranges and inconsistencies in notes about boundary values | - |
| `characters.number.width` | Converts full-width Arabic numerals to half-width | - |
| `characters.normalization` | Combines separate dakuten or handakuten marks with the preceding character and reports combinations it cannot compose | `technical` |
| [`characters.unnatural-alphabet`](#ja-unnatural-alphabet) | Flags a single Latin letter between Japanese characters | `technical` |

### `characters.katakana-lookalikes` {#katakana-lookalikes}

Set `characters.katakana-lookalikes = true` to enable this rule. The default is `false`.

For listed katakana words, the rule suggests `ロ`, `カ`, `エ`, `タ`, `ニ`, and `ー` for the similar-looking kanji `口`, `力`, `工`, `夕`, `二`, and `一`. For example, it flags `口` in `ダウン口ード` and `一` in `エラ一処理`. It accepts `口` in `窓口サービス` and the numeral `一` before recognized counters after `サーバ`, as in `サーバ一台` and `サーバ一か所`.

### `characters.hiragana.auxiliary` {#ja-hiragana-auxiliary}

[Options and defaults](../../reference/rule-options.md#ja-hiragana-auxiliary)

### `characters.hiragana.noun` {#ja-hiragana-noun}

[Options and defaults](../../reference/rule-options.md#ja-hiragana-noun)

### `characters.hiragana.adverb` {#ja-hiragana-adverb}

[Options and defaults](../../reference/rule-options.md#ja-hiragana-adverb)

### `characters.invisible.control` {#invisible-characters-control}

[Options and defaults](../../reference/rule-options.md#invisible-characters-control)

### `characters.unnatural-alphabet` {#ja-unnatural-alphabet}

[Options and defaults](../../reference/rule-options.md#ja-unnatural-alphabet)

### `characters.number-conversion` {#number-conversion}

Set `characters.number-conversion = true` under `[rules]`. The rule compares a value with its parenthesized conversion, such as `3割(3%)` or `3万人(3,000人)`. It compares 割, 分 and 厘 with percentages, including forms that omit 割, such as `1分5厘`. It compares numbers containing 万, 億 or 兆 with numerals in the same unit, including mixed notation such as `2千500万円`.

The rule skips breakdowns and explicit approximations, including those marked with 約 or ほぼ in bold. It compares values with up to 12 decimal places without rounding and reports the conversion without editing either number.

### `characters.number-range-consistency` {#number-range-consistency}

Set `characters.number-range-consistency = true` under `[rules]`. The rule flags notes that contradict whether a boundary is included, such as `10件未満(10件を含む)`, and bounds that leave no possible value, such as `100件以上50件以下`.

It compares the tightest adjacent or explicitly conjoined bounds in the same unit, even when a parenthesized boundary note intervenes. For 件 and 人, it checks whether the range contains an integer. It skips explicitly stated alternatives and conditions with intervening words that identify separate subjects.

## Punctuation and symbols {#punctuation}

| Setting | Check | Enabled by |
| --- | --- | --- |
| [`punctuation.comma-count.ascii`](#ja-comma-count-ascii) | Flags sentences with too many ASCII commas | `technical` |
| [`punctuation.comma-count.japanese`](#ja-comma-count-japanese) | Flags sentences with too many Japanese commas | `standard`, `technical` |
| `punctuation.dash.character` | Flags dashes from U+2012 through U+2015 in Japanese prose | - |
| `punctuation.dash.decoration` | Flags dashes such as `——` used for asides or a trailing effect | - |
| `punctuation.dash.hyphen` | Flags hyphens in Japanese prose | - |
| `punctuation.dash.insertion` | Flags asides set off between dashes, such as `今日——正確には昨日——` | - |
| `punctuation.dash.listEnding` | Flags sentences that end a list of nouns with a dash, such as `速さ、軽さ、静けさ──。` | - |
| `punctuation.period.beforeClosing` | Flags Japanese full stops just before closing brackets | - |
| `punctuation.period.heading` | Flags Japanese full stops at the end of headings | - |
| [`punctuation.period.paragraph`](#ja-period-paragraph) | Flags paragraph-ending punctuation, including missing Japanese full stops where required | `technical` |
| `punctuation.marks.colon` | Flags half-width colons in Japanese prose | - |
| `punctuation.marks.japanese` | Flags half-width commas and periods used as Japanese punctuation | - |
| `punctuation.marks.semicolon` | Flags semicolons in Japanese prose | - |
| `punctuation.marks.width` | Flags full-width commas and periods | - |
| `punctuation.sentence-marks.afterExclamation` | Flags a half-width space after a full-width exclamation mark when another sentence follows | - |
| `punctuation.sentence-marks.afterQuestion` | Flags a half-width space after a full-width question mark when another sentence follows | - |
| `punctuation.sentence-marks.exclamation` | Flags half-width exclamation marks in Japanese prose and half-width spaces after sentence-ending full-width exclamation marks | - |
| [`punctuation.sentence-marks.prohibit`](#ja-sentence-marks-prohibit) | Flags exclamation and question marks | `technical` |
| `punctuation.sentence-marks.question` | Flags half-width question marks in Japanese prose and half-width spaces after sentence-ending full-width question marks | - |

### `punctuation.period.paragraph` {#ja-period-paragraph}

[Options and defaults](../../reference/rule-options.md#ja-period-paragraph)

### `punctuation.comma-count.ascii` {#ja-comma-count-ascii}

[Options and defaults](../../reference/rule-options.md#ja-comma-count-ascii)

### `punctuation.comma-count.japanese` {#ja-comma-count-japanese}

[Options and defaults](../../reference/rule-options.md#ja-comma-count-japanese)

### `punctuation.short-topic-comma` {#no-short-topic-comma}

[Options and defaults](../../reference/rule-options.md#no-short-topic-comma)

### `punctuation.sentence-marks.prohibit` {#ja-sentence-marks-prohibit}

[Options and defaults](../../reference/rule-options.md#ja-sentence-marks-prohibit)

## Sentence structure and style {#technical-writing}

| Setting | Check | Enabled by |
| --- | --- | --- |
| `sentence.enumeration.commaNoun` | Flags sentences that put a comma between a modifier and a short final noun, such as `軽い、美しい仕様。` | - |
| `sentence.enumeration.fragments` | Flags runs of three or more very short sentences, such as `速い。軽い。安い。` | - |
| `sentence.enumeration.nouns` | Flags sentences that follow `〜のは、` with a list of nouns and no predicate | - |
| `sentence.enumeration.verbs` | Flags sentences that list verbs with commas and no subject or object, such as `書く、試す、直す。` | - |
| [`sentence.inflection.i`](#inflection-i) | Flags forms that drop `い`, such as `処理してます` | - |
| `sentence.inflection.ra` | Flags forms that drop `ら`, such as `見れる` | `technical` |
| `sentence.inflection.sa` | Flags an extra `さ`, as in `辛さそう`, or a missing `さ`, as in `良そう` | - |
| `sentence.repetition.conjunctions` | Flags repetition of the first conjunction in sentences that contain one within the same paragraph | `technical` |
| `sentence.repetition.endings` | Flags three or more consecutive sentences with the same ending (`です`, `ます`, `だ`, etc.) in a paragraph | - |
| `sentence.repetition.ga` | Flags sentences with two or more uses of the adversative particle `が` | `technical` |
| [`sentence.repetition.particles`](#ja-repetition-particles) | Flags repeated particles close together in a sentence | `technical` |
| `sentence.style.caption` | Flags a mixture of polite and plain styles in image alt text | - |
| [`sentence.style.consistency`](#ja-style-consistency) | Flags mixtures of polite and plain styles separately in headings, prose, and lists | `standard`, `technical` |
| `sentence.style.list` | Flags inconsistent use of final Japanese full stops or mixed writing styles across list items | - |
| [`sentence.length`](#sentence-length) | Flags sentences that exceed the length limit | `standard`, `technical` |
| [`sentence.kanji-run`](#max-kanji-continuous-len) | Flags runs of consecutive kanji that exceed the limit | `technical` |
| [`sentence.successive-word`](#ja-no-successive-word) | Flags repeated words and certain repeated marks, including brackets | `technical` |
| `sentence.double-negative` | Flags double negatives such as `ないこともない` | `technical` |
| [`sentence.particles.sequence`](#particles) | Flags consecutive case particles such as をに | - |
| [`sentence.particles.case`](#particles) | Suggests に for を directly before 依存する | - |
| [`sentence.negative-agreement`](#negative-agreement) | Flags missing negation with しか, 決して, or めったに | - |
| [`sentence.parallelism.forms`](#parallelism) | Flags noun–verb parallelism such as 取得と保存すること | - |
| [`sentence.parallelism.tari`](#parallelism) | Flags missing たり in the final verb, as in 開いたり、編集します | - |
| [`sentence.subject-predicate`](#subject-predicate) | Flags mismatches between 目的は and the final predicate | - |

### `sentence.particles` {#particles}

`sequence` flags consecutive, distinct case particles from が, を, に, へ, and で, as in をに or にを. Combinations such as には, からの, and としては are accepted.

`case` suggests に when を appears directly before 依存する, as in この機能を依存しています. It also checks for を separated from 依存する by a comma. The check skips causatives such as 依存させる and forms that modify a following noun.

### `sentence.negative-agreement` {#negative-agreement}

The rule looks for missing negation in clauses containing しか, 決して, or めったに. For 管理者しか実行できます, it suggests formulations such as 管理者しか実行できません and 管理者だけが実行できます. It also recognizes negation after a comma before the predicate, as in 管理者しか、この画面では削除できません, and within a sentence, as in めったに発生しない問題を調べます. Choose the wording that preserves the intended meaning.

Negation can also cover a reason or condition embedded in an explanation, as in 決して安いから選んだわけではありません and 決して安ければよいというわけではありません. The rule looks for a form such as わけではない or のではない after から, ので, or conditional ば, up to the next clause boundary.

### `sentence.parallelism` {#parallelism}

`forms` checks constructions such as データの取得と保存すること, where a verbal noun after の is coordinated with a verb formed with する. The second term must be a listed operation such as 保存 or 編集. The rule suggests matching forms such as 取得と保存をする.

`tari` checks sentences where a second verb follows たり or だり, optionally after a comma, as in ファイルを開いたり、編集します. The second verb can take a simple noun phrase marked by を, as in ファイルを開いたり、内容を確認します. The rule also checks sentences enclosed in Japanese quotation marks. It suggests a matching form such as 確認したりします. A single たり is valid when giving one example, as in 間違えたりしない.

### `sentence.subject-predicate` {#subject-predicate}

The rule checks sentences with the topic 目的は and a final object and selected action predicate, such as 処理時間を短縮します. It also checks polite past forms such as 短縮しました and sentences enclosed in Japanese quotation marks. It uses morphological patterns and skips predicates such as 目的は後ほど説明します and sentences with independent clauses. The finding identifies both 目的は and 短縮します and suggests a rewrite such as 目的は〜することです.

### `sentence.inflection.i` {#inflection-i}

Set `sentence.inflection.i = true` under `[rules]` to flag dropped `い` after the connective particles `て` and `で`. For example, the rule suggests `処理しています` for `処理してます` and `読んでいました` for `読んでました`.

The rule also checks expressions that are partly bold or italic. For example, it suggests `読んでいます` for `読んで**ます**`.

The rule checks `ます` and `ました` immediately after the particle and skips Markdown block quotes. It checks dialogue in Japanese quotation marks as prose. Use the [`comments` filter](../guides/filters.md#filters) to keep colloquial wording in specific passages.

### `sentence.length` {#sentence-length}

Set `checkRhythm = true` to flag unusually uniform sentence lengths in documents with at least ten sentences in body paragraphs. The default is `false`.

[Options and defaults](../../reference/rule-options.md#sentence-length)

### `sentence.kanji-run` {#max-kanji-continuous-len}

[Options and defaults](../../reference/rule-options.md#max-kanji-continuous-len)

### `sentence.style.consistency` {#ja-style-consistency}

[Options and defaults](../../reference/rule-options.md#ja-style-consistency)

### `sentence.repetition.particles` {#ja-repetition-particles}

Set `maxNoChain` to an integer of at least 2 to flag chains of `の` at or above that length. If a visible `sentence.genitive-chain` finding covers the whole chain, jafix omits the `maxNoChain` finding.

[Options and defaults](../../reference/rule-options.md#ja-repetition-particles)

### `sentence.successive-word` {#ja-no-successive-word}

[Options and defaults](../../reference/rule-options.md#ja-no-successive-word)

## Wording {#japanese-wording}

| Setting | Check | Enabled by |
| --- | --- | --- |
| `wording.hedging.ending` | Flags sentences ending in `と言えるでしょう` | - |
| `wording.hedging.weak` | Flags hedges such as `かも` and `思う` | `technical` |
| [`wording.synonyms`](#ja-synonyms) | Flags inconsistent forms for the same term in a document, such as `サーバ` and `サーバー` | - |
| `wording.verbal-noun` | Flags verb stems used as nouns after `の`, such as `結果の確かめ` | - |
| [`wording.technical-style`](#technical-style) | Flags patterns such as redundancy, passive voice, vague wording, and inconsistent spelling | - |
| [`wording.misuse`](#wording-misuse) | Flags listed usage errors and homophone mix-ups | `standard`, `technical` |
| [`wording.double-honorific`](#double-honorific) | Flags double honorific forms such as `ご覧になられる` | - |
| [`wording.okurigana`](#okurigana) | Flags doubled or missing okurigana in listed forms | - |
| [`wording.redundancy`](#ja-no-redundant-expression) | Flags redundant expressions such as `することができる` | `technical` |

### `wording.misuse` {#wording-misuse}

The rule uses surrounding words to flag certain homophone mix-ups. It suggests `確立` in `接続を確率する` and `確率` in `障害の発生確立`.

The rule also checks listed idioms. It suggests `歯に衣を着せず` for `歯に絹を着せず`.

### `wording.double-honorific` {#double-honorific}

Set `wording.double-honorific = true` under `[rules]` to flag forms that add the honorific `れる` to `ご覧になる` or `お読みになる`. The suggestion preserves tense and politeness, as in `ご覧になられました` → `ご覧になりました`.

The rule also checks expressions that are partly bold or italic. For example, it suggests `ご覧になりました` for `ご覧に**なられました**`.

The rule checks `られる`, `られた`, `られます`, and `られました`. It leaves expressions such as `お読みになっていらっしゃる` and the established form `お召し上がりになる` as written.

### `wording.okurigana` {#okurigana}

Set `wording.okurigana = true` to enable this rule. The default is `false`.

The rule flags doubled kana as in `行ななう` and missing `っ` as in `受け取た` and `受け取たいずれか`. Other verb endings such as `受け取たかった` are outside the missing-`っ` check. Both `行う` and `行なう` are accepted.

### `wording.redundancy` {#ja-no-redundant-expression}

`dictOptions.dict7` flags `あらかじめ事前に` and `予め事前に` and suggests dropping either of the redundant elements.

[Options and defaults](../../reference/rule-options.md#ja-no-redundant-expression)

### `wording.synonyms` {#ja-synonyms}

The dictionary includes selected spelling variants of common nouns and verbs from SudachiDict. For example, jafix flags both `見積り` and `見積もり` when they occur in the same document. The added entries exclude verbs with different kanji, such as `見る` and `観る`.

[Options and defaults](../../reference/rule-options.md#ja-synonyms)

### `wording.technical-style` {#technical-style}

[Options and defaults](../../reference/rule-options.md#technical-style)

## Readability {#readability}

Set `presets = ["readability"]` to enable the seven rules below with their default thresholds. To select a rule individually, set its ID to `true` or an options table under `[rules]`. An individual setting can override a preset's threshold or turn the rule off with `false`. All seven rules report findings without rewriting the prose.

```toml
presets = ["readability"]

[rules]
sentence.relative-clause = { max = 35 }
characters.script-ratio = false
```

Each option takes a positive integer. A `max` rule reports values strictly above its limit. The rules use the existing prose boundaries for sentences and paragraphs and skip blockquotes, headings and table cells. They include image alt text and skip the contents of inline code. Length thresholds for clauses and subject distance count Unicode code points, excluding whitespace.

| Rule ID | Option and default | Unit and criterion |
| --- | --- | --- |
| `sentence.genitive-chain` | `max = 2` | Counts the noun-linking particle `の` in each chain within a sentence. `私の本の表紙` contains two. Spaces and soft line breaks within the chain do not interrupt the count. Strict `sentence.repetition.particles` skips repeats within a chain only when the chain finding appears in the output. |
| `sentence.relative-clause` | `max = 30` | Measures a clause when a verb, adjective or auxiliary form that can modify a noun immediately precedes that noun. The span starts at the sentence beginning or after the last symbol, topic marker `は` or connective particle. It ends before the noun. `て` and `で` followed by a supporting verb stay inside the span across spaces and soft line breaks. Inline code cannot serve as the modified noun. |
| `sentence.subject-distance` | `max = 40` | Checks sentences starting with a noun phrase marked by the nominative particle `が` and ending with a single identifiable predicate. Counts from just after `が` to the start of the predicate. The predicate starts at the verbal noun in `確認する` and similar verbs. Adverbial nouns such as `昨日` before a noun predicate count toward the distance. It skips sentences with another `が`, `は` or a connective particle in between, omitted subjects, and topics marked only by `は`. |
| `sentence.predicate-count` | `max = 3` | Counts independent verbs, independent adjectives used as predicates, and the inflected forms of `だ` and `です` after nouns. Adjectives that only modify a noun or verb do not count. `読んでいます` counts as one predicate. |
| `characters.script-ratio` | `minCharacters = 30` | Counts kanji, hiragana and katakana within a paragraph and displays their percentages when their total reaches the minimum. It uses only these three scripts as the denominator. Half-width kana and the length marks `ー` and `ｰ` count as katakana. Percentages are rounded to one decimal place. The finding contains measurements only. |
| `wording.demonstratives` | `max = 2` | Counts `これ`, `それ`, `あれ`, `ここ`, `そこ`, `あそこ`, `こちら`, `そちら`, `あちら`, `この`, `その`, `あの` and `当該` across a paragraph and reports the last one when the count exceeds the limit. Words parsed as conjunctions, such as `そこで`, do not count. |
| `paragraph.repeated-opening` | `prefixLength = 8` | Compares adjacent top-level paragraphs. Takes up to the specified number of code points from the start of each paragraph, stopping before the first comma. Leading whitespace is ignored. Whitespace within the prefix counts toward its length and participates in the comparison. When the openings match, the later paragraph is reported. |

The clause, subject, predicate and demonstrative checks use morphological analysis. Clause and subject spans depend on parts of speech and word order. Script ratios and openings use prose and image alt text with character references decoded. The opening check requires Japanese characters in the prefix. Sentence separators, line breaks in the prose, `<br>` and inline code disqualify a prefix. Line breaks inside link destinations and titles have no effect. If a paragraph ends before the configured length, the prefix must contain a comma to qualify. Intervening blocks, such as headings or lists, break the sequence of paragraphs.

## AI vocabulary, boilerplate and drafts {#ai-writing}

| Setting | Check | Enabled by |
| --- | --- | --- |
| `expression.ai-vocabulary.attribution` | Flags vague appeals to authority without a cited source, such as `専門家は〜と指摘しています`. Links and footnote references in the same or an adjacent sentence in the same paragraph count as sources | - |
| `expression.ai-vocabulary.calques` | Flags English calques in Japanese prose, such as `ローカルの枝` and `背景実行` | - |
| `expression.ai-vocabulary.contrast` | Flags negative parallelism patterns such as `AではなくB` and `AでもBでもない。Cだ。` | - |
| `expression.ai-vocabulary.evaluation` | Flags vague evaluation sentences such as `操作性が高い` | - |
| [`expression.ai-vocabulary.hype`](#ai-vocabulary-hype) | Flags listed hype expressions such as `革命的な`, meaning “revolutionary” | `anti-ai-slop` |
| `expression.ai-vocabulary.loanwords` | Flags katakana loanwords that tend to lose meaning, such as `シナジー` and `ロードマップ` | - |
| `expression.ai-vocabulary.metaphorLabels` | Flags short figurative heading or opening labels not referenced in the body | - |
| `expression.ai-vocabulary.metaphorVerbs` | Flags figurative verbs common in AI writing, such as `静かに壊れる` and `時間を溶かす` | - |
| `expression.ai-vocabulary.metaphors` | Flags figurative words common in AI writing, such as `解像度`, `手触り`, and `羅針盤` | `anti-ai-slop` |
| `expression.ai-vocabulary.phrases` | Flags phrases common in AI writing, such as `多岐にわたる` and `が求められている` | `anti-ai-slop` |
| `expression.ai-vocabulary.translations` | Flags literal software translations such as `この版`, `版を上げる`, and `回帰が発生` | - |
| [`expression.ai-vocabulary.words`](#ai-vocabulary-words) | Flags words common in AI writing by matching their base form and part of speech | - |
| `expression.draft-residue.chat` | Flags stock chat replies left in prose, such as `ご質問ありがとうございます` | `anti-ai-slop` |
| `expression.draft-residue.instruction` | Flags writing instructions left in the prose and scope exclusions without a reference | `anti-ai-slop` |
| `expression.draft-residue.placeholder` | Flags placeholders and AI citation markers left in prose: `〇〇`, `XXX`, `[ここに…]`, `【要確認】`, `[cite: 12]`, and `【1†source】` | `anti-ai-slop` |
| `expression.draft-residue.todo` | Flags `TODO:` and unchecked task items | - |
| `expression.draft-residue.wrapped` | Flags documents wrapped as a whole in a code fence such as ```` ```markdown ````, after skipping YAML (`---`) or TOML (`+++`) front matter | - |
| `expression.boilerplate.count` | Flags count announcements such as `ポイントは3つです` | `anti-ai-slop` |
| `expression.boilerplate.filler` | Flags stock openers and closers left in prose, such as `重要なのは` and `いかがでしたでしょうか` | `anti-ai-slop` |
| `expression.boilerplate.intro` | Flags previews that start with `本記事では` | - |
| `expression.boilerplate.ofCourse` | Flags short sentences in which only a few words follow a leading `もちろん、` | - |
| `expression.boilerplate.summary` | Flags sentences that restate a point starting with `まとめると、` or `総じて、` | `anti-ai-slop` |

### `expression.ai-vocabulary.hype` {#ai-vocabulary-hype}

[Options and defaults](../../reference/rule-options.md#ai-vocabulary-hype)

### `expression.ai-vocabulary.words` {#ai-vocabulary-words}

[Options and defaults](../../reference/rule-options.md#ai-vocabulary-words)

## Markdown, dates and links {#general}

| Setting | Check | Enabled by |
| --- | --- | --- |
| [`markdown.colon`](#markdown-colon) | Flags paragraphs ending in a predicate and a colon before a code block, list, or similar block | - |
| [`markdown.date-consistency`](#date-consistency) | Flags invalid dates and mismatches between Gregorian and Japanese-era dates | - |
| [`markdown.list-count-mismatch`](#list-count-mismatch) | Compares an announced count with the list that follows | - |
| `markdown.emphasis.bold` | Fixes pairs of `**` that appear as literal text instead of rendering as bold, and flags the pairs it cannot fix | - |
| `markdown.emphasis.emoji` | Flags emoji in prose | - |
| [`markdown.emphasis.emphasis`](#markdown-emphasis-emphasis) | Flags patterns such as combining emoji with bold text or using bold text inside headings | - |
| [`markdown.emphasis.list`](#markdown-emphasis-list) | Flags patterns such as bold text followed by a colon at the start of a list item, and emoji in list items | `anti-ai-slop` |

### `markdown.emphasis.list` {#markdown-emphasis-list}

[Options and defaults](../../reference/rule-options.md#markdown-emphasis-list)

### `markdown.emphasis.emphasis` {#markdown-emphasis-emphasis}

[Options and defaults](../../reference/rule-options.md#markdown-emphasis-emphasis)

### `markdown.colon` {#markdown-colon}

[Options and defaults](../../reference/rule-options.md#markdown-colon)

### `markdown.date-weekday-mismatch` {#date-weekday-mismatch}

[Options and defaults](../../reference/rule-options.md#date-weekday-mismatch)

### `markdown.date-consistency` {#date-consistency}

Set `markdown.date-consistency = true` under `[rules]`. The rule flags invalid dates such as `2026年2月29日` and `2026-02-29`, and inconsistent Gregorian and Japanese-era dates written together, such as `2026年(令和7年)`. Gregorian dates in ISO format can also be paired with Japanese-era dates. Soft line breaks between the year, month and day are recognized within the same prose span. An unspecified year can be a leap year, so the rule accepts `2月29日`.

The rule checks Shōwa, Heisei and Reiwa. When an era changed during the given year, either era can appear in a year-only date. A full date is checked against the day the new era began. An invalid date is reported with the reason it is invalid. When this rule reports a date on a targeted line, `markdown.date-weekday-mismatch` skips a report about the same date.

### `markdown.list-count-mismatch` {#list-count-mismatch}

Set `markdown.list-count-mismatch = true` under `[rules]`. When a top-level paragraph ends with an announcement such as `次の3つです` or `以下の二点を確認します`, the rule compares the announced count with the list that immediately follows. It reads the last announcement in the paragraph, including counts or predicates set in bold or emphasis. It counts direct items in ordered and unordered lists, including when an item spans multiple lines or contains a child list.

Headings and other intervening blocks break the association. The report points to the announced count, or to the first targeted item marker that is not excluded by a filter when only the list item lines are in scope.

### `markdown.links` {#no-dead-link}

[Options and defaults](../../reference/rule-options.md#no-dead-link)

## English spelling and style {#english}

| Setting | Check | Enabled by |
| --- | --- | --- |
| [`english.spelling.common`](#spelling-common) | Shows listed misspellings and their correct forms | - |
| [`english.spelling.dictionary`](#spelling) | Flags words outside the US English Hunspell dictionary and provides suggestions when configured | - |

### `english.terminology` {#terminology}

Provide `terms` to replace project-specific terms. Matches in the built-in dictionary produce findings. See the [default options](../../reference/rule-options.md#terminology) and a [configuration example](../rules/examples.mdx#english.terminology).

### `english.spelling.dictionary` {#spelling}

If both checks flag the same word, the known correction takes precedence over the dictionary warning.

[Options and defaults](../../reference/rule-options.md#spelling)

### `english.spelling.common` {#spelling-common}

[Options and defaults](../../reference/rule-options.md#spelling-common)

### `english.write-good` {#write-good}

[Options and defaults](../../reference/rule-options.md#write-good)

## Dictionaries and patterns {#custom-rules}

See [Custom rules](../guides/custom-rules.md) for `custom.prh` and `custom.pattern` options and dictionary format, and [Configuration reference](./config.md#regex) for regular expression flags.
