# Rule behavior

This page explains how jafix extracts Markdown prose, applies fixes and custom replacements, and merges findings. For detailed differences from textlint and yomiyasu, see [Differences from textlint](../reference/differences.md).

## Target prose {#fixes}

`jafix fix` and hooks operate on Markdown prose (paragraphs, lists, headings, table cells, emphasis, links, blockquotes, and footnotes) while skipping code blocks, inline code, URLs, front matter, and HTML blocks.

- **Reference links**: Shorthand (`[Settings API]`) and collapsed (`[Settings API][]`) reference links with matching definitions are skipped to preserve link targets. Full links (`[Settings API][api]`) are processed as prose.
- **Headings**: Fixes that would change a heading anchor (such as removing spaces or normalizing characters) are reported instead of rewritten automatically.

## Replacement order and conflicts {#application}

`jafix fix` and hooks apply custom replacements (`custom.prh`, `custom.pattern`, `english.terminology`) once, then repeat built-in fixes until the document stops changing.

When replacements overlap, jafix selects the earlier start, then the longer match. For identical ranges, custom replacements prioritize `custom.prh`, then `custom.pattern`, then `english.terminology`, while built-in rules follow the order of `jafix rules`.

- Matches already in their replacement form are skipped.
- Custom replacements inside headings or containing newlines are reported instead of rewritten.
- Replacements that conflict with active built-in fix rules or dictionary rules are rejected when loading configuration. See [Configuration reference](../reference/config.md#errors).

## Findings and merging {#findings}

Report rules inspect prose by text span, paragraph/sentence, heading/list, or whole document depending on the rule. Hooks analyze the full scope before filtering findings to target lines.

### Merging findings on the same range {#report-merge}

When multiple report rules cover the exact same range after filters are applied, jafix merges them into one finding. Rule IDs are joined by `, ` and messages by ` / ` in `jafix rules` order. Partial overlaps, fix rules, image alt findings anchored at the image start, and multiple entries from the same rule are not merged.
