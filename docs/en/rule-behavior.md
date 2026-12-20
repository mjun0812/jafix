# How rules work and differ from textlint

The [rule list](./rules.md) shows the type and default state of each built-in rule. The [Japanese specification](../rule-behavior.md) covers rule applicability and differences from textlint in detail.

## Automatic fixes {#fixes}

`jafix fix` and the hooks apply fixes to the eligible parts of Markdown prose. See the [fix order and eligible ranges](../rule-behavior.md#fixes).

## Replacement order and conflicts {#application}

`jafix fix` and the hooks apply custom replacements once, then repeat built-in fixes until the document stops changing. When replacements overlap, jafix chooses the earlier start, then the longer match. If both are the same, it prefers `custom.prh`, then `custom.pattern`, then `english.terminology`.

Matches in headings and replacements that include a newline produce findings. A configured replacement can conflict with a built-in fix or dictionary. See the [full application rules](../rule-behavior.md#application) and the [rule options](./rule-options.md#custom-rules).

## Findings {#findings}

The unit a rule inspects can be as small as a word or as large as the whole document. See the [rule groups and reporting scope](../rule-behavior.md#findings).

When several report rules cover exactly the same range, jafix reports them as one finding. The rule IDs and the messages are listed in the order of `jafix rules`. Findings inside an image alt that are reported at the start of the image, and a range that holds two or more findings from the same rule, are left unmerged. textlint instead reports each rule separately. See [how findings are merged](../rule-behavior.md#report-merge).

## Differences from textlint {#textlint}

jafix uses Rust, its own Markdown processing, and Lindera with IPADIC for Japanese tokenization. See the [comparison by rule](../rule-behavior.md#textlint) before reusing a textlint configuration.
