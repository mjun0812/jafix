# Rule options

Set options under `[builtin]`. Each rule links to its option reference in Japanese. [Configuration syntax](./configuration.md#rules) · [Rule list](./rules.md) · [Rule examples](./rule-examples.mdx)

## Technical writing {#technical-writing}

### `sentence-length` {#sentence-length}

[Options and defaults](../rule-options.md#sentence-length)

### `max-comma` {#max-comma}

[Options and defaults](../rule-options.md#max-comma)

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

[Options and defaults](../rule-options.md#max-kanji-continuous-len)

### `ja-no-mixed-period` {#ja-no-mixed-period}

[Options and defaults](../rule-options.md#ja-no-mixed-period)

### `no-invalid-control-character` {#no-invalid-control-character}

[Options and defaults](../rule-options.md#no-invalid-control-character)

### `no-exclamation-question-mark` {#no-exclamation-question-mark}

[Options and defaults](../rule-options.md#no-exclamation-question-mark)

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

[Options and defaults](../rule-options.md#ja-unnatural-alphabet)

### `max-ten` {#max-ten}

[Options and defaults](../rule-options.md#max-ten)

### `no-doubled-joshi` {#no-doubled-joshi}

[Options and defaults](../rule-options.md#no-doubled-joshi)

### `no-mix-dearu-desumasu` {#no-mix-dearu-desumasu}

[Options and defaults](../rule-options.md#no-mix-dearu-desumasu)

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

### `ja-space-between-half-and-full-width` {#ja-space-between-half-and-full-width}

[Options and defaults](../rule-options.md#ja-space-between-half-and-full-width)

### `ja-space-around-code` {#ja-space-around-code}

[Options and defaults](../rule-options.md#ja-space-around-code)

### `ja-space-around-emphasis` {#ja-space-around-emphasis}

[Options and defaults](../rule-options.md#ja-space-around-emphasis)

### `ja-space-around-link` {#ja-space-around-link}

[Options and defaults](../rule-options.md#ja-space-around-link)

### `ja-space-around-strong` {#ja-space-around-strong}

[Options and defaults](../rule-options.md#ja-space-around-strong)

### `no-mixed-zenkaku-and-hankaku-alphabet` {#no-mixed-zenkaku-and-hankaku-alphabet}

[Options and defaults](../rule-options.md#no-mixed-zenkaku-and-hankaku-alphabet)

## JTF style guide {#jtf-style}

### `3.3.かっこ類と隣接する文字の間のスペースの有無` {#3.3}

[Options and defaults](../rule-options.md#3.3)

## Hiragana and synonyms {#japanese-wording}

### `ja-hiragana-hojodoushi` {#ja-hiragana-hojodoushi}

[Options and defaults](../rule-options.md#ja-hiragana-hojodoushi)

### `ja-keishikimeishi` {#ja-keishikimeishi}

[Options and defaults](../rule-options.md#ja-keishikimeishi)

### `ja-hiragana-fukushi` {#ja-hiragana-fukushi}

[Options and defaults](../rule-options.md#ja-hiragana-fukushi)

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
