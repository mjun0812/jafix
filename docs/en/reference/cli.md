# CLI commands

This page summarizes all jafix subcommands and main options. For exit codes, encoding, and JSON output formats, see [Output formats and exit codes](./output.md). For Git diff and standard input, see [Checking and fixing](../guides/usage.md).

## Subcommands {#subcommands}

| Command | Purpose | Details |
| --- | --- | --- |
| `jafix check` | Report findings without modifying files | [`check` and `fix`](#check-fix) |
| `jafix fix` | Apply fix rules and save files | [`check` and `fix`](#check-fix) |
| `jafix rules` | List built-in rules and enabled status | [`rules`](#rules) |
| `jafix lang` | Show detected language ranges for Markdown prose | [`lang`](#lang) |
| `jafix hook` | Run as a PostToolUse hook for Claude Code / Codex | [`hook`](#hook) |
| `jafix mcp` | Start the stdio MCP server | [`mcp`](#mcp) |
| `jafix --usage` | Output CLI command metadata as JSON | [`--usage`](#usage) |

## `check` and `fix` {#check-fix}

`jafix check` reports findings in file order as `path:line:column: [rule-id] message`. Columns count characters and start at 1. `jafix fix` applies automatic fixes and saves the files. Both commands accept multiple files and use Markdown syntax regardless of the file extension.

Findings from report rules that cover exactly the same range become one line, with the rule IDs joined by `, ` and the messages by ` / `. See [how findings are merged](../concepts/behavior.md#findings).

### Main options {#check-fix-options}

| Option | Commands | Description |
| --- | --- | --- |
| `--diff` | `check` / `fix` | Proofread lines added or changed since `HEAD` ([details](../guides/usage.md#git-diff)) |
| `--staged` | `check` | Proofread staged changes in the Git index ([details](../guides/usage.md#git-diff)) |
| `--all-languages` | `check` / `fix` | Include non-Japanese prose ([details](../concepts/language.md#all-languages)) |
| `--encoding <utf-8\|shift-jis>` | `check` / `fix` | Set input encoding explicitly ([details](./output.md#encoding)) |
| `--output-format json` | `check` | Output findings as JSON ([details](./output.md#json)) |
| `--schema` | `check` | Output JSON Schema for JSON output ([details](./output.md#schemas)) |
| `--dry-run` | `fix` | Run without modifying files |
| `--list` / `--show-diff` / `--summary` / `--timing` | `fix` | Control fix output ([details](./output.md#fix-output)) |

## `rules` {#rules}

`jafix rules` lists each rule's ID, enabled state, and the presets that enable at least one of its checks. A file or directory selects its project configuration. `--output-format json` emits the same list as an object. See the [output examples](../../reference/cli.md#rules).

## `lang` {#lang}

`jafix lang` classifies each Markdown paragraph, heading, and table as `ja`, `other`, or `unknown` and shows consecutive ranges. Supports `--output-format json` and `--schema`. See [Language detection](../concepts/language.md#lang).

## `hook` {#hook}

`jafix hook claude` and `jafix hook codex` read PostToolUse JSON from standard input, fix edited lines, and report remaining findings to standard error. Pass `--all-languages` to include non-Japanese prose. See [PostToolUse hooks](../integrations/hooks.md).

## `mcp` {#mcp}

`jafix mcp` serves `check_text` and `fix_text` over stdio. Pass `--project-dir <DIR>` to choose where to look up `.jafix.toml`. See [MCP server](../integrations/mcp.md).

## Command metadata (`--usage`) {#usage}

`jafix --usage` returns the command hierarchy, arguments, examples, and exit codes as one JSON object. See the [field definitions](../../reference/cli.md#usage).
