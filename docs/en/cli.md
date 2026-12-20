# CLI reference

The [quick start](./quick-start.md) covers installation and common commands. This page describes the command-line interfaces. The [Japanese reference](../cli.md) contains the full output formats and edge cases.

## `check` and `fix` {#check-fix}

`jafix check` reports findings in file order as `path:line:column: [rule-id] message`. Columns count characters and start at 1. `jafix fix` applies automatic fixes and saves the files. Both commands accept multiple files and use Markdown syntax regardless of the file extension.

Findings from report rules that cover exactly the same range become one line, with the rule IDs joined by `, ` and the messages by ` / `. See [how findings are merged](../rule-behavior.md#report-merge).

## Encoding {#encoding}

jafix detects UTF-8 or Shift_JIS (including CP932) for each file. `--encoding utf-8` or `--encoding shift-jis` applies to every input file. `fix` preserves the encoding and checks that the result can round-trip before saving. For UTF-8 files containing NUL, specify UTF-8 explicitly.

## Exit codes {#exit-codes}

`check` exits with 0 for no findings and 1 when it finds any. `fix`, `rules`, and `lang` exit with 0 on success. The commands use exit code 2 for invalid arguments or execution errors. See the [complete exit conditions](../cli.md#exit-codes) for I/O and pipe behavior.

## JSON output {#json}

`jafix check --output-format json` writes one JSON object with `schema_version`, `checked_files`, `findings`, and `errors`. Each finding has `rule_ids`, an array of rule IDs. It returns results for the readable files even if another file fails to load. See the [example and field definitions](../cli.md#json).

## Fix output {#fix-output}

`jafix fix --list` lists changed files and `--show-diff` shows the changes. Use at most one of these options. `--summary` and `--timing` write summaries to standard error and can be combined with other options. See the [output and `--dry-run` behavior](../cli.md#fix-output).

## Git changes {#git-diff}

`--diff` compares `HEAD` with the working tree. `check --staged` compares `HEAD` with the index and reads the staged file contents. Both use settings from the working tree. See the [target-line and scope rules](../cli.md#git-diff).

## Standard input {#stdin}

Pass `-` as the sole input to check or fix one document from standard input. Use `./-` for a file named `-`.

```sh
printf '%s\n' '本文（補足）です。' | jafix check -
printf '%s\n' '本文（補足）です。' | jafix fix -
```

### Findings and fixed text {#stdin-output}

`check -` uses `<stdin>` as the path for findings, including in JSON output. `fix -` writes the fixed text to standard output. `fix --dry-run -` suppresses the text. Add `--show-diff` to write a UTF-8 diff when there are changes. `--summary` and `--timing` write to standard error. [Stream behavior and exit codes](../cli.md#stdin-output)

### Encoding and PowerShell {#stdin-encoding}

When you pipe or redirect the result of `fix -`, jafix preserves the input encoding and line endings. PowerShell may convert text in pipelines and redirections. Pass a file name, as in `jafix fix notes.md`, to let jafix read and write the file directly. [Encoding details and PowerShell example](../cli.md#stdin-encoding)

### Configuration and arguments {#stdin-config}

jafix loads global settings and searches for project settings from the current directory. `exclude`, `report-exclude`, and `markdown.links` apply to file inputs only. With `-`, an additional input causes exit code 2. The same applies to `--diff`, `check --staged` and `fix --list`. `fix -` requires `--dry-run` when using `--show-diff`.

## Skip text that is not Japanese {#skip-non-japanese}

With `--skip-non-japanese`, `check` and `fix` neither fix nor report prose detected as not Japanese. jafix's rules assume Japanese prose, so without the option they rewrite the English paragraph `See 日本語 and 英語 docs.` as `See日本語and英語docs.`.

```console
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix -
See日本語and英語docs.
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix --skip-non-japanese -
See 日本語 and 英語 docs.
```

jafix detects the language by the same rules as [language detection](#lang) and removes target lines by the same rules as [the hook's `--skip-non-japanese`](./hooks.md#skip-non-japanese).

- If the whole document is `other`, jafix skips the input entirely.
- Otherwise, jafix removes the lines of paragraphs, headings, and tables detected as `other` from the target lines.
- jafix fixes and reports the lines of `ja` and `unknown` blocks exactly as it does without the option. It does the same for lines outside the prose, such as code blocks and blank lines.

The detection uses the text to proofread, before any fixes: the working tree for files and `--diff`, the index for `check --staged`, and the text read for standard input. With `--diff` and `--staged`, only the changed lines outside `other` blocks are targeted.

Like files removed by `exclude`, a skipped input appears in no output. `check` reports nothing for it and does not count it in `checked_files`. `fix` does not rewrite it, leaves it out of `--list` and `--show-diff`, and includes it in neither the `--summary` counts nor the `--timing` output. The same holds for standard input: `check -` reports `checked_files` as 0, and `fix -` writes the input text unchanged. Exit codes are decided as before, and removed lines and skipped inputs never count as findings.

## Rules {#rules}

`jafix rules` lists each rule's ID, enabled state, and the presets that enable at least one of its checks. The `light` preset only disables checks, so it never appears in this column. A file or directory selects its project configuration. `--output-format json` emits the same list as an object. See the [output examples](../cli.md#rules).

## Language detection {#lang}

`jafix lang` classifies each Markdown paragraph, heading, and table as `ja` (Japanese), `other` (not Japanese), or `unknown`, and shows consecutive blocks of the same language as ranges. It is a diagnostic command, and running it does not change what `check` and `fix` target. It accepts files, `-` for standard input, and `--encoding`, but not `--diff` or `--staged`. To skip text that is not Japanese in `check` and `fix`, add [`--skip-non-japanese`](#skip-non-japanese). Blocks that the characters alone cannot classify inherit the language of their section. Such blocks include English headings of three or fewer whitespace-separated words that use only ASCII letters and do not end with a sentence mark (`.`, `?`, `!`, `？`, or `！`). Only runs that contain letters count as words, so the `3` in `Python 3 Quick Start` does not. Headings without kana or kanji that contain fullwidth or accented letters are classified as `other` from their characters, however short. Headings that also contain kana or kanji, such as `ＣＬＩの設定` or `Caféで使う`, are classified by their kana and kanji. A paragraph without kana, such as an English paragraph citing Japanese words like `See 日本語 and 英語 docs.`, is classified as `other` when it has three or more words of letters, separated by whitespace or kanji, and at least twice as many letters as kanji. Paragraphs with two or fewer such words, such as `Use 設定 here.`, inherit the language of their section. When the section has no classified block, they use the nearest classified block before them, even in an earlier section. Without one, such English headings stay `other`, even inside blockquotes and footnote definitions, and other blocks take the language of the body. Blockquotes and footnote definitions are classified separately from the body, so the language of the body is computed without them and can differ from `files[].language`, which includes them. Other blocks inside blockquotes and footnote definitions that have nothing to inherit from take `files[].language`.

The default output marks each line of a range with a colored bar, or with `J`, `O`, or `?` when `NO_COLOR` is set to a non-empty value. A range spans from its first block to its last, so code blocks and blank lines between them are marked too. Only the lines of classified paragraphs, headings, and tables get a background color. It covers every line of the block, even a line of a paragraph that holds only inline code, and `NO_COLOR` removes it. `--output-format json` emits the language of each file and the line and byte positions of each range. Its `errors` also lists invalid input arguments, such as no input or `-` with other files, with a `null` `path`. Byte positions refer to the original file, including Shift_JIS input. `jafix lang` exits with 2 when an input cannot be read or standard output cannot be written. When the reader closes the pipe early, the default output stops reading the remaining inputs and still exits with 0 unless an input could not be read, while JSON output exits with 2. The default output is written per input and stops reading at the first write failure, while JSON output is written after all inputs are read. See the [output examples and fields](../cli.md#lang).

## Command metadata {#usage}

`jafix --usage` returns the command hierarchy, arguments, examples, and exit codes as one JSON object. See the [field definitions](../cli.md#usage).

## JSON Schema {#schemas}

`jafix check --schema`, `jafix rules --schema`, and `jafix lang --schema` return the JSON Schema for their JSON output. See the [schema command behavior](../cli.md#schemas).

## MCP {#mcp}

`jafix mcp` serves `check_text` and `fix_text` over stdio. Both accept Markdown in `text` and return findings in `structuredContent.findings`. Those findings have the same fields as CLI findings except for `path`. `fix_text` also returns the corrected text in `structuredContent.text` and locates findings in the corrected text. See [MCP setup](./quick-start.md#mcp).
