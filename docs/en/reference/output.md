# Output formats and exit codes



This page documents character encoding, exit codes, JSON output, `fix` output options, and JSON Schema commands.

## Encoding {#encoding}

jafix detects UTF-8 or Shift_JIS (including CP932) for each file. `--encoding utf-8` or `--encoding shift-jis` applies to every input file. `fix` preserves the encoding and checks that the result can round-trip before saving. For UTF-8 files containing NUL, specify UTF-8 explicitly.

## Exit codes {#exit-codes}

`check` exits with 0 for no findings and 1 when it finds any. `fix`, `rules`, and `lang` exit with 0 on success. The commands use exit code 2 for invalid arguments or execution errors. See the [complete exit conditions](../../reference/output.md#exit-codes) for I/O and pipe behavior.

With `check --baseline`, only new findings count toward exit code 1. `check --write-baseline` exits with 0 on a successful save. An invalid or inaccessible baseline results in exit code 2.

## JSON output {#json}

`jafix check --output-format json` writes one JSON object with `schema_version`, `checked_files`, `findings`, and `errors`. Each finding has `rule_ids`, an array of rule IDs. It returns results for the readable files even if another file fails to load. See the [example and field definitions](../../reference/output.md#json).

With `--baseline`, `findings` contains only new findings. A successful comparison also includes a `baseline` object with the `new`, `resolved`, and `continuing` counts. The counts use individual rule findings, so `new` can exceed the number of entries in `findings` when several new findings share a range.

## `diff` output and exit codes {#meaning-diff-output}

Text output prints the category of each candidate, followed by `- path:line: excerpt` for the original and `+ path:line: excerpt` for the revision. The line number starts at 1 and identifies the first line of the sentence. Git mode shows paths relative to the repository root. If there are no candidates, text output is empty.

`jafix diff --output-format json` writes one JSON object on a single line with `schema_version` set to 1 and one entry per sentence pair and category in `findings`. The `findings` array is empty when there are no candidates. The category is one of `number`, `negation`, `condition`, `obligation`, or `request`. The `before` and `after` fields contain `path`, `line`, and `excerpt`, or `null` when there is no corresponding sentence on that side. See the [JSON example](../../reference/output.md#meaning-diff-output).

| Exit code | Meaning |
| --- | --- |
| 0 | Comparison succeeded. Without `--fail-on-change`, this includes reports with candidates |
| 1 | `--fail-on-change` was set and the report contains at least one candidate |
| 2 | Invalid arguments, a file could not be read, Git failed, or output could not be written |

Comparison errors are reported on standard error.

## Fix output {#fix-output}

`jafix fix --list` lists changed files and `--show-diff` shows the changes. Use at most one of these options. `--summary` and `--timing` write summaries to standard error and can be combined with other options. See the [output and `--dry-run` behavior](../../reference/output.md#fix-output).

## JSON Schema {#schemas}

`jafix check --schema`, `jafix diff --schema`, `jafix rules --schema`, and `jafix lang --schema` return the JSON Schema for their JSON output. See the [schema command behavior](../../reference/output.md#schemas).
