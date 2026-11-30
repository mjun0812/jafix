# CLI reference

The [quick start](./quick-start.md) covers installation and common commands. This page describes the command-line interfaces. The [Japanese reference](../cli.md) contains the full output formats and edge cases.

## `check` and `fix` {#check-fix}

`jafix check` reports findings in file order as `path:line:column: [rule-id] message`. Columns count characters and start at 1. `jafix fix` applies automatic fixes and saves the files. Both commands accept multiple files and use Markdown syntax regardless of the file extension.

## Encoding {#encoding}

jafix detects UTF-8 or Shift_JIS (including CP932) for each file. `--encoding utf-8` or `--encoding shift-jis` applies to every input file. `fix` preserves the encoding and checks that the result can round-trip before saving. For UTF-8 files containing NUL, specify UTF-8 explicitly.

## Exit codes {#exit-codes}

`check` exits with 0 for no findings and 1 when it finds any. `fix` and `rules` exit with 0 on success. The commands use exit code 2 for invalid arguments or execution errors. See the [complete exit conditions](../cli.md#exit-codes) for I/O and pipe behavior.

## JSON output {#json}

`jafix check --output-format json` writes one JSON object with `checked_files`, `findings`, and `errors`. It returns results for the readable files even if another file fails to load. See the [example and field definitions](../cli.md#json).

## Fix output {#fix-output}

`jafix fix --list` lists changed files and `--show-diff` shows the changes. Use at most one of these options. `--summary` and `--timing` write summaries to standard error and can be combined with other options. See the [output and `--dry-run` behavior](../cli.md#fix-output).

## Git changes {#git-diff}

`--diff` compares `HEAD` with the working tree. `check --staged` compares `HEAD` with the index and reads the staged file contents. Both use settings from the working tree. See the [target-line and scope rules](../cli.md#git-diff).

## Standard input {#stdin}

Pass `-` as the sole input. `check` uses `<stdin>` as the path and `fix` writes the result to standard output. Settings are resolved from the current directory. See the [PowerShell example and stream behavior](../cli.md#stdin).

## Rules {#rules}

`jafix rules` lists each built-in rule's ID, enabled state, and presets. A file or directory selects its project configuration. `--output-format json` emits the same list as an object. See the [output examples](../cli.md#rules).

## Command metadata {#usage}

`jafix --usage` returns the command hierarchy, arguments, examples, and exit codes as one JSON object. See the [field definitions](../cli.md#usage).

## JSON Schema {#schemas}

`jafix check --schema` and `jafix rules --schema` return the JSON Schema for their JSON output. See the [schema command behavior](../cli.md#schemas).

## MCP {#mcp}

`jafix mcp` serves `check_text` and `fix_text` over stdio. Both accept Markdown in `text` and return findings in `structuredContent.findings`. Those findings have the same fields as CLI findings except for `path`. `fix_text` also returns the corrected text in `structuredContent.text` and locates findings in the corrected text. See [MCP setup](./quick-start.md#mcp).
