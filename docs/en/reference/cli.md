# CLI commands



For basic usage, see [Quick start](../../getting-started/quick-start.md). For exit codes, encoding, and JSON output formats, see [Output and exit codes](./output.md). For Git diff and standard input, see [Git diff and standard input](../guides/diff-and-stdin.md).

## `check` and `fix` {#check-fix}

`jafix check` reports findings in file order as `path:line:column: [rule-id] message`. Columns count characters and start at 1. `jafix fix` applies automatic fixes and saves the files. Both commands accept multiple files and use Markdown syntax regardless of the file extension.

Findings from report rules that cover exactly the same range become one line, with the rule IDs joined by `, ` and the messages by ` / `. See [how findings are merged](../../rules/behavior.md#report-merge).

## Rules {#rules}

`jafix rules` lists each rule's ID, enabled state, and the presets that enable at least one of its checks. A file or directory selects its project configuration. `--output-format json` emits the same list as an object. See the [output examples](../../reference/cli.md#rules).

## Command metadata {#usage}

`jafix --usage` returns the command hierarchy, arguments, examples, and exit codes as one JSON object. See the [field definitions](../../reference/cli.md#usage).

## MCP {#mcp}

`jafix mcp` serves `check_text` and `fix_text` over stdio. Both accept Markdown in `text` and return findings in `structuredContent.findings`. Those findings have the same fields as CLI findings except for `path`. `fix_text` also returns the corrected text in `structuredContent.text` and locates findings in the corrected text. See [MCP setup](../guides/agents.md#mcp).
