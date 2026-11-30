---
outline: 2
---

<!-- このファイルは scripts/rule-examples.mjs が docs/rule-examples/examples.json から生成する。直接編集しない -->

# Rule examples

This page shows how each rule changes text, with one image per rule. Every image is generated from the output of the real `jafix` binary for the example text. See [Rules](./rules.md) for each rule's kind and default state.
The images follow the appearance selected on this site.

## How to read the images {#legend}

From top to bottom, an image shows the rule ID and kind, the example text, and what the rule does. Each example runs with only that rule enabled. When an example changes an option, the configuration follows the image.

- A `Fix` image has two rows, `Before` and `After`. A red background marks characters the fix removes, and a green background marks characters it inserts
- A `Report` image has the example text only. A red background marks the reported words
- An open box stands for a space, which would otherwise be invisible
- A frame such as `U+200B` stands for a character that is not displayed. It shows the code point of the character
- `↵` is a line break
- The bottom line describes the rule and gives the number of findings. `jafix check` itself prints its messages in Japanese

## jafix-specific fixes {#jafix}

### `fullwidth-paren` {#fullwidth-paren}

<p>
<img class="rule-example-light" src="./rule-examples/fullwidth-paren.svg" alt="Example of fullwidth-paren" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/fullwidth-paren.dark.svg" alt="Example of fullwidth-paren" width="720" height="204" loading="lazy">
</p>

### `space-between-ja-and-alnum` {#space-between-ja-and-alnum}

Spaces between English words stay.

<p>
<img class="rule-example-light" src="./rule-examples/space-between-ja-and-alnum.svg" alt="Example of space-between-ja-and-alnum" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/space-between-ja-and-alnum.dark.svg" alt="Example of space-between-ja-and-alnum" width="720" height="204" loading="lazy">
</p>

### `space-between-ja-and-paren` {#space-between-ja-and-paren}

<p>
<img class="rule-example-light" src="./rule-examples/space-between-ja-and-paren.svg" alt="Example of space-between-ja-and-paren" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/space-between-ja-and-paren.dark.svg" alt="Example of space-between-ja-and-paren" width="720" height="204" loading="lazy">
</p>

## Japanese technical writing {#technical-writing}

### `sentence-length` {#sentence-length}

<p>
<img class="rule-example-light" src="./rule-examples/sentence-length.svg" alt="Example of sentence-length" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/sentence-length.dark.svg" alt="Example of sentence-length" width="720" height="192" loading="lazy">
</p>

This example uses the following configuration.

```toml
[builtin]
sentence-length = { max = 30 }
```

### `max-comma` {#max-comma}

<p>
<img class="rule-example-light" src="./rule-examples/max-comma.svg" alt="Example of max-comma" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-comma.dark.svg" alt="Example of max-comma" width="720" height="156" loading="lazy">
</p>

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

<p>
<img class="rule-example-light" src="./rule-examples/max-kanji-continuous-len.svg" alt="Example of max-kanji-continuous-len" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-kanji-continuous-len.dark.svg" alt="Example of max-kanji-continuous-len" width="720" height="156" loading="lazy">
</p>

### `arabic-kanji-numbers` {#arabic-kanji-numbers}

<p>
<img class="rule-example-light" src="./rule-examples/arabic-kanji-numbers.svg" alt="Example of arabic-kanji-numbers" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/arabic-kanji-numbers.dark.svg" alt="Example of arabic-kanji-numbers" width="720" height="156" loading="lazy">
</p>

### `ja-no-mixed-period` {#ja-no-mixed-period}

List items are not reported even without a period.

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-mixed-period.svg" alt="Example of ja-no-mixed-period" width="720" height="248" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-mixed-period.dark.svg" alt="Example of ja-no-mixed-period" width="720" height="248" loading="lazy">
</p>

### `no-nfd` {#no-nfd}

<p>
<img class="rule-example-light" src="./rule-examples/no-nfd.svg" alt="Example of no-nfd" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-nfd.dark.svg" alt="Example of no-nfd" width="720" height="224" loading="lazy">
</p>

### `no-invalid-control-character` {#no-invalid-control-character}

<p>
<img class="rule-example-light" src="./rule-examples/no-invalid-control-character.svg" alt="Example of no-invalid-control-character" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-invalid-control-character.dark.svg" alt="Example of no-invalid-control-character" width="720" height="204" loading="lazy">
</p>

### `no-zero-width-spaces` {#no-zero-width-spaces}

<p>
<img class="rule-example-light" src="./rule-examples/no-zero-width-spaces.svg" alt="Example of no-zero-width-spaces" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-zero-width-spaces.dark.svg" alt="Example of no-zero-width-spaces" width="720" height="204" loading="lazy">
</p>

### `no-exclamation-question-mark` {#no-exclamation-question-mark}

A question mark inside a URL is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/no-exclamation-question-mark.svg" alt="Example of no-exclamation-question-mark" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-exclamation-question-mark.dark.svg" alt="Example of no-exclamation-question-mark" width="720" height="192" loading="lazy">
</p>

### `no-hankaku-kana` {#no-hankaku-kana}

<p>
<img class="rule-example-light" src="./rule-examples/no-hankaku-kana.svg" alt="Example of no-hankaku-kana" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-hankaku-kana.dark.svg" alt="Example of no-hankaku-kana" width="720" height="204" loading="lazy">
</p>

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

<p>
<img class="rule-example-light" src="./rule-examples/ja-unnatural-alphabet.svg" alt="Example of ja-unnatural-alphabet" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-unnatural-alphabet.dark.svg" alt="Example of ja-unnatural-alphabet" width="720" height="156" loading="lazy">
</p>

### `no-unmatched-pair` {#no-unmatched-pair}

<p>
<img class="rule-example-light" src="./rule-examples/no-unmatched-pair.svg" alt="Example of no-unmatched-pair" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-unmatched-pair.dark.svg" alt="Example of no-unmatched-pair" width="720" height="156" loading="lazy">
</p>

### `max-ten` {#max-ten}

Commas that separate a list of nouns are not counted.

<p>
<img class="rule-example-light" src="./rule-examples/max-ten.svg" alt="Example of max-ten" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-ten.dark.svg" alt="Example of max-ten" width="720" height="192" loading="lazy">
</p>

### `no-doubled-joshi` {#no-doubled-joshi}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-joshi.svg" alt="Example of no-doubled-joshi" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-joshi.dark.svg" alt="Example of no-doubled-joshi" width="720" height="192" loading="lazy">
</p>

### `no-doubled-conjunctive-particle-ga` {#no-doubled-conjunctive-particle-ga}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-conjunctive-particle-ga.svg" alt="Example of no-doubled-conjunctive-particle-ga" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-conjunctive-particle-ga.dark.svg" alt="Example of no-doubled-conjunctive-particle-ga" width="720" height="156" loading="lazy">
</p>

### `no-doubled-conjunction` {#no-doubled-conjunction}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-conjunction.svg" alt="Example of no-doubled-conjunction" width="720" height="212" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-conjunction.dark.svg" alt="Example of no-doubled-conjunction" width="720" height="212" loading="lazy">
</p>

### `no-mix-dearu-desumasu` {#no-mix-dearu-desumasu}

<p>
<img class="rule-example-light" src="./rule-examples/no-mix-dearu-desumasu.svg" alt="Example of no-mix-dearu-desumasu" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-mix-dearu-desumasu.dark.svg" alt="Example of no-mix-dearu-desumasu" width="720" height="156" loading="lazy">
</p>

### `no-double-negative-ja` {#no-double-negative-ja}

<p>
<img class="rule-example-light" src="./rule-examples/no-double-negative-ja.svg" alt="Example of no-double-negative-ja" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-double-negative-ja.dark.svg" alt="Example of no-double-negative-ja" width="720" height="156" loading="lazy">
</p>

### `no-dropping-the-ra` {#no-dropping-the-ra}

<p>
<img class="rule-example-light" src="./rule-examples/no-dropping-the-ra.svg" alt="Example of no-dropping-the-ra" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-dropping-the-ra.dark.svg" alt="Example of no-dropping-the-ra" width="720" height="156" loading="lazy">
</p>

### `ja-no-weak-phrase` {#ja-no-weak-phrase}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-weak-phrase.svg" alt="Example of ja-no-weak-phrase" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-weak-phrase.dark.svg" alt="Example of ja-no-weak-phrase" width="720" height="156" loading="lazy">
</p>

### `ja-no-successive-word` {#ja-no-successive-word}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-successive-word.svg" alt="Example of ja-no-successive-word" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-successive-word.dark.svg" alt="Example of ja-no-successive-word" width="720" height="156" loading="lazy">
</p>

### `ja-no-abusage` {#ja-no-abusage}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-abusage.svg" alt="Example of ja-no-abusage" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-abusage.dark.svg" alt="Example of ja-no-abusage" width="720" height="156" loading="lazy">
</p>

### `ja-no-redundant-expression` {#ja-no-redundant-expression}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-redundant-expression.svg" alt="Example of ja-no-redundant-expression" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-redundant-expression.dark.svg" alt="Example of ja-no-redundant-expression" width="720" height="192" loading="lazy">
</p>

## Patterns common in AI writing {#ai-writing}

### `no-ai-list-formatting` {#no-ai-list-formatting}

A bold item with no colon after it is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-list-formatting.svg" alt="Example of no-ai-list-formatting" width="720" height="212" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-list-formatting.dark.svg" alt="Example of no-ai-list-formatting" width="720" height="212" loading="lazy">
</p>

### `no-ai-hype-expressions` {#no-ai-hype-expressions}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-hype-expressions.svg" alt="Example of no-ai-hype-expressions" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-hype-expressions.dark.svg" alt="Example of no-ai-hype-expressions" width="720" height="156" loading="lazy">
</p>

### `no-ai-emphasis-patterns` {#no-ai-emphasis-patterns}

Bold text without an emoji is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-emphasis-patterns.svg" alt="Example of no-ai-emphasis-patterns" width="720" height="248" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-emphasis-patterns.dark.svg" alt="Example of no-ai-emphasis-patterns" width="720" height="248" loading="lazy">
</p>

### `no-ai-colon-continuation` {#no-ai-colon-continuation}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-colon-continuation.svg" alt="Example of no-ai-colon-continuation" width="720" height="320" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-colon-continuation.dark.svg" alt="Example of no-ai-colon-continuation" width="720" height="320" loading="lazy">
</p>

### `ai-tech-writing-guideline` {#ai-tech-writing-guideline}

<p>
<img class="rule-example-light" src="./rule-examples/ai-tech-writing-guideline.svg" alt="Example of ai-tech-writing-guideline" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ai-tech-writing-guideline.dark.svg" alt="Example of ai-tech-writing-guideline" width="720" height="176" loading="lazy">
</p>

### `no-ai-words` {#no-ai-words}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-words.svg" alt="Example of no-ai-words" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-words.dark.svg" alt="Example of no-ai-words" width="720" height="156" loading="lazy">
</p>

### `no-short-topic-comma` {#no-short-topic-comma}

A topic of six characters or more is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/no-short-topic-comma.svg" alt="Example of no-short-topic-comma" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-short-topic-comma.dark.svg" alt="Example of no-short-topic-comma" width="720" height="192" loading="lazy">
</p>

## Rules adapted from yomiyasu {#yomiyasu}

### `yomiyasu-bold-not-rendered` {#yomiyasu-bold-not-rendered}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-bold-not-rendered.svg" alt="Example of yomiyasu-bold-not-rendered" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-bold-not-rendered.dark.svg" alt="Example of yomiyasu-bold-not-rendered" width="720" height="224" loading="lazy">
</p>

### `yomiyasu-instruction-residue` {#yomiyasu-instruction-residue}

An exclusion followed by a link to where the topic is covered is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-instruction-residue.svg" alt="Example of yomiyasu-instruction-residue" width="720" height="248" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-instruction-residue.dark.svg" alt="Example of yomiyasu-instruction-residue" width="720" height="248" loading="lazy">
</p>

### `yomiyasu-chat-response` {#yomiyasu-chat-response}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-chat-response.svg" alt="Example of yomiyasu-chat-response" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-chat-response.dark.svg" alt="Example of yomiyasu-chat-response" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-meta-filler` {#yomiyasu-meta-filler}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-meta-filler.svg" alt="Example of yomiyasu-meta-filler" width="720" height="212" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-meta-filler.dark.svg" alt="Example of yomiyasu-meta-filler" width="720" height="212" loading="lazy">
</p>

### `yomiyasu-summary-restatement` {#yomiyasu-summary-restatement}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-summary-restatement.svg" alt="Example of yomiyasu-summary-restatement" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-summary-restatement.dark.svg" alt="Example of yomiyasu-summary-restatement" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-meta-intro` {#yomiyasu-meta-intro}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-meta-intro.svg" alt="Example of yomiyasu-meta-intro" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-meta-intro.dark.svg" alt="Example of yomiyasu-meta-intro" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-count-declaration` {#yomiyasu-count-declaration}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-count-declaration.svg" alt="Example of yomiyasu-count-declaration" width="720" height="300" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-count-declaration.dark.svg" alt="Example of yomiyasu-count-declaration" width="720" height="300" loading="lazy">
</p>

### `yomiyasu-ai-phrase` {#yomiyasu-ai-phrase}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-ai-phrase.svg" alt="Example of yomiyasu-ai-phrase" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-ai-phrase.dark.svg" alt="Example of yomiyasu-ai-phrase" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-placeholder-residue` {#yomiyasu-placeholder-residue}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-placeholder-residue.svg" alt="Example of yomiyasu-placeholder-residue" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-placeholder-residue.dark.svg" alt="Example of yomiyasu-placeholder-residue" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-short-mochiron` {#yomiyasu-short-mochiron}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-short-mochiron.svg" alt="Example of yomiyasu-short-mochiron" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-short-mochiron.dark.svg" alt="Example of yomiyasu-short-mochiron" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-say-hedge` {#yomiyasu-say-hedge}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-say-hedge.svg" alt="Example of yomiyasu-say-hedge" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-say-hedge.dark.svg" alt="Example of yomiyasu-say-hedge" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-fragment-run` {#yomiyasu-fragment-run}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-fragment-run.svg" alt="Example of yomiyasu-fragment-run" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-fragment-run.dark.svg" alt="Example of yomiyasu-fragment-run" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-cleft-list-ending` {#yomiyasu-cleft-list-ending}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-cleft-list-ending.svg" alt="Example of yomiyasu-cleft-list-ending" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-cleft-list-ending.dark.svg" alt="Example of yomiyasu-cleft-list-ending" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-copy-comma-noun` {#yomiyasu-copy-comma-noun}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-copy-comma-noun.svg" alt="Example of yomiyasu-copy-comma-noun" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-copy-comma-noun.dark.svg" alt="Example of yomiyasu-copy-comma-noun" width="720" height="176" loading="lazy">
</p>

### `yomiyasu-bare-verb-chain` {#yomiyasu-bare-verb-chain}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-bare-verb-chain.svg" alt="Example of yomiyasu-bare-verb-chain" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-bare-verb-chain.dark.svg" alt="Example of yomiyasu-bare-verb-chain" width="720" height="176" loading="lazy">
</p>

### `yomiyasu-dash-decoration` {#yomiyasu-dash-decoration}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-decoration.svg" alt="Example of yomiyasu-dash-decoration" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-decoration.dark.svg" alt="Example of yomiyasu-dash-decoration" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-dash-insertion` {#yomiyasu-dash-insertion}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-insertion.svg" alt="Example of yomiyasu-dash-insertion" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-insertion.dark.svg" alt="Example of yomiyasu-dash-insertion" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-dash-list-ending` {#yomiyasu-dash-list-ending}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-list-ending.svg" alt="Example of yomiyasu-dash-list-ending" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-list-ending.dark.svg" alt="Example of yomiyasu-dash-list-ending" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-emoji-prohibited` {#yomiyasu-emoji-prohibited}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-emoji-prohibited.svg" alt="Example of yomiyasu-emoji-prohibited" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-emoji-prohibited.dark.svg" alt="Example of yomiyasu-emoji-prohibited" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-renyo-noun` {#yomiyasu-renyo-noun}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-renyo-noun.svg" alt="Example of yomiyasu-renyo-noun" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-renyo-noun.dark.svg" alt="Example of yomiyasu-renyo-noun" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-slop-vocabulary` {#yomiyasu-slop-vocabulary}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-slop-vocabulary.svg" alt="Example of yomiyasu-slop-vocabulary" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-slop-vocabulary.dark.svg" alt="Example of yomiyasu-slop-vocabulary" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-katakana-term` {#yomiyasu-katakana-term}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-katakana-term.svg" alt="Example of yomiyasu-katakana-term" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-katakana-term.dark.svg" alt="Example of yomiyasu-katakana-term" width="720" height="176" loading="lazy">
</p>

## Spacing and character forms {#spacing}

### `ja-nakaguro-or-halfwidth-space-between-katakana` {#ja-nakaguro-or-halfwidth-space-between-katakana}

<p>
<img class="rule-example-light" src="./rule-examples/ja-nakaguro-or-halfwidth-space-between-katakana.svg" alt="Example of ja-nakaguro-or-halfwidth-space-between-katakana" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-nakaguro-or-halfwidth-space-between-katakana.dark.svg" alt="Example of ja-nakaguro-or-halfwidth-space-between-katakana" width="720" height="156" loading="lazy">
</p>

### `ja-no-space-around-parentheses` {#ja-no-space-around-parentheses}

Half-width round brackets are not checked.

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-around-parentheses.svg" alt="Example of ja-no-space-around-parentheses" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-around-parentheses.dark.svg" alt="Example of ja-no-space-around-parentheses" width="720" height="204" loading="lazy">
</p>

### `ja-no-space-around-slash` {#ja-no-space-around-slash}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-around-slash.svg" alt="Example of ja-no-space-around-slash" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-around-slash.dark.svg" alt="Example of ja-no-space-around-slash" width="720" height="204" loading="lazy">
</p>

### `ja-no-space-between-full-width` {#ja-no-space-between-full-width}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-between-full-width.svg" alt="Example of ja-no-space-between-full-width" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-between-full-width.dark.svg" alt="Example of ja-no-space-between-full-width" width="720" height="204" loading="lazy">
</p>

### `ja-space-between-half-and-full-width` {#ja-space-between-half-and-full-width}

Spaces between English words stay.

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-between-half-and-full-width.svg" alt="Example of ja-space-between-half-and-full-width" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-between-half-and-full-width.dark.svg" alt="Example of ja-space-between-half-and-full-width" width="720" height="224" loading="lazy">
</p>

### `ja-space-after-exclamation` {#ja-space-after-exclamation}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-after-exclamation.svg" alt="Example of ja-space-after-exclamation" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-after-exclamation.dark.svg" alt="Example of ja-space-after-exclamation" width="720" height="176" loading="lazy">
</p>

### `ja-space-after-question` {#ja-space-after-question}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-after-question.svg" alt="Example of ja-space-after-question" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-after-question.dark.svg" alt="Example of ja-space-after-question" width="720" height="176" loading="lazy">
</p>

### `ja-space-around-code` {#ja-space-around-code}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-code.svg" alt="Example of ja-space-around-code" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-code.dark.svg" alt="Example of ja-space-around-code" width="720" height="224" loading="lazy">
</p>

### `ja-space-around-emphasis` {#ja-space-around-emphasis}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-emphasis.svg" alt="Example of ja-space-around-emphasis" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-emphasis.dark.svg" alt="Example of ja-space-around-emphasis" width="720" height="224" loading="lazy">
</p>

### `ja-space-around-link` {#ja-space-around-link}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-link.svg" alt="Example of ja-space-around-link" width="720" height="260" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-link.dark.svg" alt="Example of ja-space-around-link" width="720" height="260" loading="lazy">
</p>

### `ja-space-around-strong` {#ja-space-around-strong}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-strong.svg" alt="Example of ja-space-around-strong" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-strong.dark.svg" alt="Example of ja-space-around-strong" width="720" height="224" loading="lazy">
</p>

### `no-mixed-zenkaku-and-hankaku-alphabet` {#no-mixed-zenkaku-and-hankaku-alphabet}

<p>
<img class="rule-example-light" src="./rule-examples/no-mixed-zenkaku-and-hankaku-alphabet.svg" alt="Example of no-mixed-zenkaku-and-hankaku-alphabet" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-mixed-zenkaku-and-hankaku-alphabet.dark.svg" alt="Example of no-mixed-zenkaku-and-hankaku-alphabet" width="720" height="204" loading="lazy">
</p>

### `no-kangxi-radicals` {#no-kangxi-radicals}

The two characters look the same but have different code points.

<p>
<img class="rule-example-light" src="./rule-examples/no-kangxi-radicals.svg" alt="Example of no-kangxi-radicals" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-kangxi-radicals.dark.svg" alt="Example of no-kangxi-radicals" width="720" height="204" loading="lazy">
</p>

## Japanese translation style guide: prose style and punctuation {#jtf-prose}

### `1.1.1.本文` {#1.1.1}

The less common style is the one reported.

<p>
<img class="rule-example-light" src="./rule-examples/1.1.1.svg" alt="Example of 1.1.1.本文" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.1.dark.svg" alt="Example of 1.1.1.本文" width="720" height="176" loading="lazy">
</p>

### `1.1.2.見出し` {#1.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.2.svg" alt="Example of 1.1.2.見出し" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.2.dark.svg" alt="Example of 1.1.2.見出し" width="720" height="228" loading="lazy">
</p>

### `1.1.3.箇条書き` {#1.1.3}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.3.svg" alt="Example of 1.1.3.箇条書き" width="720" height="248" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.3.dark.svg" alt="Example of 1.1.3.箇条書き" width="720" height="248" loading="lazy">
</p>

### `1.1.5.図表のキャプション` {#1.1.5}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.5.svg" alt="Example of 1.1.5.図表のキャプション" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.5.dark.svg" alt="Example of 1.1.5.図表のキャプション" width="720" height="228" loading="lazy">
</p>

### `1.2.1.句点(。)と読点(、)` {#1.2.1}

<p>
<img class="rule-example-light" src="./rule-examples/1.2.1.svg" alt="Example of 1.2.1.句点(。)と読点(、)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.2.1.dark.svg" alt="Example of 1.2.1.句点(。)と読点(、)" width="720" height="156" loading="lazy">
</p>

### `1.2.2.ピリオド(.)とカンマ(,)` {#1.2.2}

<p>
<img class="rule-example-light" src="./rule-examples/1.2.2.svg" alt="Example of 1.2.2.ピリオド(.)とカンマ(,)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.2.2.dark.svg" alt="Example of 1.2.2.ピリオド(.)とカンマ(,)" width="720" height="156" loading="lazy">
</p>

## Japanese translation style guide: characters and terms {#jtf-characters}

### `2.1.2.漢字` {#2.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.2.svg" alt="Example of 2.1.2.漢字" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.2.dark.svg" alt="Example of 2.1.2.漢字" width="720" height="156" loading="lazy">
</p>

### `2.1.5.カタカナ` {#2.1.5}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.5.svg" alt="Example of 2.1.5.カタカナ" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.5.dark.svg" alt="Example of 2.1.5.カタカナ" width="720" height="204" loading="lazy">
</p>

### `2.1.6.カタカナの長音` {#2.1.6}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.6.svg" alt="Example of 2.1.6.カタカナの長音" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.6.dark.svg" alt="Example of 2.1.6.カタカナの長音" width="720" height="156" loading="lazy">
</p>

### `2.1.8.算用数字` {#2.1.8}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.8.svg" alt="Example of 2.1.8.算用数字" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.8.dark.svg" alt="Example of 2.1.8.算用数字" width="720" height="204" loading="lazy">
</p>

### `2.1.9.アルファベット` {#2.1.9}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.9.svg" alt="Example of 2.1.9.アルファベット" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.9.dark.svg" alt="Example of 2.1.9.アルファベット" width="720" height="204" loading="lazy">
</p>

### `2.1.10.算用数字の位取りの表記` {#2.1.10}

A comma that separates thousands is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/2.1.10.svg" alt="Example of 2.1.10.算用数字の位取りの表記" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.10.dark.svg" alt="Example of 2.1.10.算用数字の位取りの表記" width="720" height="156" loading="lazy">
</p>

### `2.2.1.ひらがなと漢字の使い分け` {#2.2.1}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.1.svg" alt="Example of 2.2.1.ひらがなと漢字の使い分け" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.1.dark.svg" alt="Example of 2.2.1.ひらがなと漢字の使い分け" width="720" height="156" loading="lazy">
</p>

### `2.2.2.算用数字と漢数字の使い分け` {#2.2.2}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.2.svg" alt="Example of 2.2.2.算用数字と漢数字の使い分け" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.2.dark.svg" alt="Example of 2.2.2.算用数字と漢数字の使い分け" width="720" height="156" loading="lazy">
</p>

### `2.2.3.一部の助数詞の表記` {#2.2.3}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.3.svg" alt="Example of 2.2.3.一部の助数詞の表記" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.3.dark.svg" alt="Example of 2.2.3.一部の助数詞の表記" width="720" height="156" loading="lazy">
</p>

## Japanese translation style guide: spacing {#jtf-spacing}

### `3.1.1.全角文字と半角文字の間` {#3.1.1}

Spaces between English words stay.

<p>
<img class="rule-example-light" src="./rule-examples/3.1.1.svg" alt="Example of 3.1.1.全角文字と半角文字の間" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.1.1.dark.svg" alt="Example of 3.1.1.全角文字と半角文字の間" width="720" height="224" loading="lazy">
</p>

### `3.1.2.全角文字どうし` {#3.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/3.1.2.svg" alt="Example of 3.1.2.全角文字どうし" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.1.2.dark.svg" alt="Example of 3.1.2.全角文字どうし" width="720" height="204" loading="lazy">
</p>

### `3.2.カタカナ語間のスペースの有無` {#3.2}

<p>
<img class="rule-example-light" src="./rule-examples/3.2.svg" alt="Example of 3.2.カタカナ語間のスペースの有無" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.2.dark.svg" alt="Example of 3.2.カタカナ語間のスペースの有無" width="720" height="156" loading="lazy">
</p>

### `3.3.かっこ類と隣接する文字の間のスペースの有無` {#3.3}

Unless the setting is changed, spaces outside half-width round brackets stay.

<p>
<img class="rule-example-light" src="./rule-examples/3.3.svg" alt="Example of 3.3.かっこ類と隣接する文字の間のスペースの有無" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.3.dark.svg" alt="Example of 3.3.かっこ類と隣接する文字の間のスペースの有無" width="720" height="224" loading="lazy">
</p>

## Japanese translation style guide: symbols and brackets {#jtf-punctuation}

### `4.1.1.句点(。)` {#4.1.1}

A period outside the brackets is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.1.1.svg" alt="Example of 4.1.1.句点(。)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.1.1.dark.svg" alt="Example of 4.1.1.句点(。)" width="720" height="156" loading="lazy">
</p>

### `4.1.3.ピリオド(.)、カンマ(,)` {#4.1.3}

<p>
<img class="rule-example-light" src="./rule-examples/4.1.3.svg" alt="Example of 4.1.3.ピリオド(.)、カンマ(,)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.1.3.dark.svg" alt="Example of 4.1.3.ピリオド(.)、カンマ(,)" width="720" height="156" loading="lazy">
</p>

### `4.2.1.感嘆符(！)` {#4.2.1}

An exclamation mark right after English is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.2.1.svg" alt="Example of 4.2.1.感嘆符(！)" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.1.dark.svg" alt="Example of 4.2.1.感嘆符(！)" width="720" height="176" loading="lazy">
</p>

### `4.2.2.疑問符(？)` {#4.2.2}

A question mark right after English is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.2.2.svg" alt="Example of 4.2.2.疑問符(？)" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.2.dark.svg" alt="Example of 4.2.2.疑問符(？)" width="720" height="176" loading="lazy">
</p>

### `4.2.4.中黒(・)` {#4.2.4}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.4.svg" alt="Example of 4.2.4.中黒(・)" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.4.dark.svg" alt="Example of 4.2.4.中黒(・)" width="720" height="204" loading="lazy">
</p>

### `4.2.5.波線(〜)` {#4.2.5}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.5.svg" alt="Example of 4.2.5.波線(〜)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.5.dark.svg" alt="Example of 4.2.5.波線(〜)" width="720" height="156" loading="lazy">
</p>

### `4.2.6.ハイフン(-)` {#4.2.6}

A hyphen that joins alphanumeric characters is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.2.6.svg" alt="Example of 4.2.6.ハイフン(-)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.6.dark.svg" alt="Example of 4.2.6.ハイフン(-)" width="720" height="156" loading="lazy">
</p>

### `4.2.7.コロン(：)` {#4.2.7}

A colon inside a URL is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.2.7.svg" alt="Example of 4.2.7.コロン(：)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.7.dark.svg" alt="Example of 4.2.7.コロン(：)" width="720" height="156" loading="lazy">
</p>

### `4.2.8.セミコロン(;)` {#4.2.8}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.8.svg" alt="Example of 4.2.8.セミコロン(;)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.8.dark.svg" alt="Example of 4.2.8.セミコロン(;)" width="720" height="156" loading="lazy">
</p>

### `4.2.9.ダッシュ(-)` {#4.2.9}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.9.svg" alt="Example of 4.2.9.ダッシュ(-)" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.9.dark.svg" alt="Example of 4.2.9.ダッシュ(-)" width="720" height="156" loading="lazy">
</p>

### `4.3.1.丸かっこ（）` {#4.3.1}

<p>
<img class="rule-example-light" src="./rule-examples/4.3.1.svg" alt="Example of 4.3.1.丸かっこ（）" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.1.dark.svg" alt="Example of 4.3.1.丸かっこ（）" width="720" height="156" loading="lazy">
</p>

### `4.3.2.大かっこ［］` {#4.3.2}

<p>
<img class="rule-example-light" src="./rule-examples/4.3.2.svg" alt="Example of 4.3.2.大かっこ［］" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.2.dark.svg" alt="Example of 4.3.2.大かっこ［］" width="720" height="156" loading="lazy">
</p>

### `4.3.3.かぎかっこ「」` {#4.3.3}

Paired brackets are not reported, only the opening bracket that is never closed.

<p>
<img class="rule-example-light" src="./rule-examples/4.3.3.svg" alt="Example of 4.3.3.かぎかっこ「」" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.3.dark.svg" alt="Example of 4.3.3.かぎかっこ「」" width="720" height="156" loading="lazy">
</p>

### `4.3.4.二重かぎかっこ『』` {#4.3.4}

Paired brackets are not reported, only the opening bracket that is never closed.

<p>
<img class="rule-example-light" src="./rule-examples/4.3.4.svg" alt="Example of 4.3.4.二重かぎかっこ『』" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.4.dark.svg" alt="Example of 4.3.4.二重かぎかっこ『』" width="720" height="156" loading="lazy">
</p>

### `4.3.5.二重引用符` {#4.3.5}

Only when the number of quotation marks is odd, the unpaired one is reported.

<p>
<img class="rule-example-light" src="./rule-examples/4.3.5.svg" alt="Example of 4.3.5.二重引用符" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.5.dark.svg" alt="Example of 4.3.5.二重引用符" width="720" height="156" loading="lazy">
</p>

### `4.3.6.中かっこ{ }` {#4.3.6}

Paired braces are not reported, only the opening brace that is never closed.

<p>
<img class="rule-example-light" src="./rule-examples/4.3.6.svg" alt="Example of 4.3.6.中かっこ{ }" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.6.dark.svg" alt="Example of 4.3.6.中かっこ{ }" width="720" height="156" loading="lazy">
</p>

### `4.3.7.山かっこ<>` {#4.3.7}

Arrows and comparison operators are not counted as angle brackets.

<p>
<img class="rule-example-light" src="./rule-examples/4.3.7.svg" alt="Example of 4.3.7.山かっこ&lt;&gt;" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.7.dark.svg" alt="Example of 4.3.7.山かっこ&lt;&gt;" width="720" height="176" loading="lazy">
</p>

## Hiragana, forms with `さ`, and synonyms {#japanese-wording}

### `ja-hiragana-hojodoushi` {#ja-hiragana-hojodoushi}

A main verb such as `頂きました` is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-hojodoushi.svg" alt="Example of ja-hiragana-hojodoushi" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-hojodoushi.dark.svg" alt="Example of ja-hiragana-hojodoushi" width="720" height="156" loading="lazy">
</p>

### `ja-hiragana-keishikimeishi` {#ja-hiragana-keishikimeishi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-keishikimeishi.svg" alt="Example of ja-hiragana-keishikimeishi" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-keishikimeishi.dark.svg" alt="Example of ja-hiragana-keishikimeishi" width="720" height="156" loading="lazy">
</p>

### `ja-keishikimeishi` {#ja-keishikimeishi}

The report for `うえ` is turned off by the setting, so `上` is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/ja-keishikimeishi.svg" alt="Example of ja-keishikimeishi" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-keishikimeishi.dark.svg" alt="Example of ja-keishikimeishi" width="720" height="156" loading="lazy">
</p>

This example uses the following configuration.

```toml
[builtin]
ja-keishikimeishi = { detection_ue = false }
```

### `ja-hiragana-fukushi` {#ja-hiragana-fukushi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-fukushi.svg" alt="Example of ja-hiragana-fukushi" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-fukushi.dark.svg" alt="Example of ja-hiragana-fukushi" width="720" height="156" loading="lazy">
</p>

### `ja-hiragana-daimeishi` {#ja-hiragana-daimeishi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-daimeishi.svg" alt="Example of ja-hiragana-daimeishi" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-daimeishi.dark.svg" alt="Example of ja-hiragana-daimeishi" width="720" height="156" loading="lazy">
</p>

### `@textlint-ja/no-insert-dropping-sa` {#textlint-ja-no-insert-dropping-sa}

<p>
<img class="rule-example-light" src="./rule-examples/textlint-ja-no-insert-dropping-sa.svg" alt="Example of @textlint-ja/no-insert-dropping-sa" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-ja-no-insert-dropping-sa.dark.svg" alt="Example of @textlint-ja/no-insert-dropping-sa" width="720" height="156" loading="lazy">
</p>

### `@textlint-ja/no-synonyms` {#textlint-ja-no-synonyms}

<p>
<img class="rule-example-light" src="./rule-examples/textlint-ja-no-synonyms.svg" alt="Example of @textlint-ja/no-synonyms" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-ja-no-synonyms.dark.svg" alt="Example of @textlint-ja/no-synonyms" width="720" height="156" loading="lazy">
</p>

## Language-independent checks {#general}

### `no-todo` {#no-todo}

A completed task is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/no-todo.svg" alt="Example of no-todo" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-todo.dark.svg" alt="Example of no-todo" width="720" height="228" loading="lazy">
</p>

### `date-weekday-mismatch` {#date-weekday-mismatch}

A date whose weekday is correct is not reported.

<p>
<img class="rule-example-light" src="./rule-examples/date-weekday-mismatch.svg" alt="Example of date-weekday-mismatch" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/date-weekday-mismatch.dark.svg" alt="Example of date-weekday-mismatch" width="720" height="176" loading="lazy">
</p>

## English spelling and style {#english}

### `terminology` {#terminology}

A word that only the built-in dictionary matches is reported and left as it is.

<p>
<img class="rule-example-light" src="./rule-examples/terminology.svg" alt="Example of terminology" width="720" height="244" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/terminology.dark.svg" alt="Example of terminology" width="720" height="244" loading="lazy">
</p>

This example uses the following configuration.

```toml
[builtin]
terminology = { terms = [['front[- ]end(\w*)', 'frontend$1']] }
```

### `spelling` {#spelling}

<p>
<img class="rule-example-light" src="./rule-examples/spelling.svg" alt="Example of spelling" width="720" height="176" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/spelling.dark.svg" alt="Example of spelling" width="720" height="176" loading="lazy">
</p>

### `common-misspellings` {#common-misspellings}

<p>
<img class="rule-example-light" src="./rule-examples/common-misspellings.svg" alt="Example of common-misspellings" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/common-misspellings.dark.svg" alt="Example of common-misspellings" width="720" height="156" loading="lazy">
</p>

### `write-good` {#write-good}

<p>
<img class="rule-example-light" src="./rule-examples/write-good.svg" alt="Example of write-good" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/write-good.dark.svg" alt="Example of write-good" width="720" height="156" loading="lazy">
</p>

## Custom replacements and filters {#custom-rules-and-filters}

### `prh` {#prh}

<p>
<img class="rule-example-light" src="./rule-examples/prh.svg" alt="Example of prh" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/prh.dark.svg" alt="Example of prh" width="720" height="204" loading="lazy">
</p>

This example uses the following configuration.

```toml
[builtin]
prh = { ruleContents = ['''
rules:
  - expected: 利用者
    pattern: /ユーザー?/
'''] }
```

### `@textlint-rule/pattern` {#textlint-rule-pattern}

A date without a year does not match the pattern, so it stays.

<p>
<img class="rule-example-light" src="./rule-examples/textlint-rule-pattern.svg" alt="Example of @textlint-rule/pattern" width="720" height="224" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-rule-pattern.dark.svg" alt="Example of @textlint-rule/pattern" width="720" height="224" loading="lazy">
</p>

This example uses the following configuration.

```toml
[builtin]
"@textlint-rule/pattern" = { patterns = [{ message = "日付はYYYY-MM-DDで書く", pattern = '/(\d{4})/(\d{2})/(\d{2})/', replace = "$1-$2-$3" }] }
```

## Rules without an example {#skipped}

The following rules have no image because a single example text cannot show them.

- `4.3.8.一重引用符`: This rule only exists so that the preset key can be written in a configuration, and it reports nothing for any text.
- `no-dead-link`: The rule that checks link targets does not apply to text from standard input, and the example text is passed through standard input, so it can report nothing.
