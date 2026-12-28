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

## Fix output {#fix-output}

`jafix fix --list` lists changed files and `--show-diff` shows the changes. Use at most one of these options. `--summary` and `--timing` write summaries to standard error and can be combined with other options. See the [output and `--dry-run` behavior](../../reference/output.md#fix-output).

## JSON Schema {#schemas}

`jafix check --schema`, `jafix rules --schema`, and `jafix lang --schema` return the JSON Schema for their JSON output. See the [schema command behavior](../../reference/output.md#schemas).
