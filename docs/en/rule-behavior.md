# How rules work and differ from textlint

The [rule list](./rules.md) shows the type and default state of each built-in rule. The [Japanese specification](../rule-behavior.md) covers rule applicability and differences from textlint in detail.

## Automatic fixes {#fixes}

`jafix fix` and the hooks apply fixes to the eligible parts of Markdown prose. See the [fix order and eligible ranges](../rule-behavior.md#fixes).

## Findings {#findings}

The unit a rule inspects can be as small as a word or as large as the whole document. See the [rule groups and reporting scope](../rule-behavior.md#findings).

## Differences from textlint {#textlint}

jafix uses Rust, its own Markdown processing, and Lindera with IPADIC for Japanese tokenization. See the [comparison by rule](../rule-behavior.md#textlint) before reusing a textlint configuration.
