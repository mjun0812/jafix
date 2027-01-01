# CLI commands

This page summarizes all jafix subcommands and main options. For exit codes, encoding, and JSON output formats, see [Output formats and exit codes](./output.md). For Git diffs, baselines, and standard input, see [Checking and fixing](../guides/usage.md).

## Subcommands {#subcommands}

| Command | Purpose | Details |
| --- | --- | --- |
| `jafix check` | Report findings without modifying files | [`check` and `fix`](#check-fix) |
| `jafix fix` | Apply fix rules and save files | [`check` and `fix`](#check-fix) |
| `jafix diff` | Show possible changes in meaning between drafts | [`diff`](#meaning-diff) |
| `jafix rules` | List built-in rules and enabled status | [`rules`](#rules) |
| `jafix lang` | Show detected language ranges for Markdown prose | [`lang`](#lang) |
| `jafix variants` | Count spelling variants and export selected replacements as a prh dictionary | [`variants`](#variants) |
| `jafix hook` | Run as a PostToolUse hook for Claude Code / Codex | [`hook`](#hook) |
| `jafix mcp` | Start the stdio MCP server | [`mcp`](#mcp) |
| `jafix --usage` | Output CLI command metadata as JSON | [`--usage`](#usage) |

## `check` and `fix` {#check-fix}

`jafix check` reports findings in file order as `path:line:column: [rule-id] message`. Columns count characters and start at 1. `jafix fix` applies automatic fixes and saves the files. Both commands accept multiple files. Use `check` for [supported source files](#source-files). `fix` skips those files. Both commands parse standard input and files with other extensions as Markdown.

For absolute paths under the working directory, `check` reports paths relative to that directory in both text and JSON. It preserves relative arguments. With `--diff` or `--staged`, paths are relative to the Git root.

Findings from report rules that cover exactly the same range become one line, with the rule IDs joined by `, ` and the messages by ` / `. See [how findings are merged](../concepts/behavior.md#findings).

### Main options {#check-fix-options}

| Option | Commands | Description |
| --- | --- | --- |
| `--diff[=<RANGE>]` / `--diff[=<BASE>]` | `check` / `fix` | Without a value, compare `HEAD` with the working tree. `check` also accepts a commit range; `fix` also accepts a base commit ([details](#git-diff-options)) |
| `--staged` | `check` | Proofread staged changes in the Git index ([details](../guides/usage.md#git-diff)) |
| `--write-baseline <FILE>` | `check` | Save current findings to a JSON baseline ([details](#baseline)) |
| `--baseline <FILE>` | `check` | Compare against a saved baseline and report only new findings ([details](#baseline)) |
| `--all-languages` | `check` / `fix` | Include non-Japanese prose ([details](../concepts/language.md#all-languages)) |
| `--encoding <utf-8\|shift-jis>` | `check` / `fix` | Set input encoding explicitly ([details](./output.md#encoding)) |
| `--output-format json` | `check` | Output findings as JSON ([details](./output.md#json)) |
| `--schema` | `check` | Output JSON Schema for JSON output ([details](./output.md#schemas)) |
| `--dry-run` | `fix` | Run without modifying files |
| `--list` / `--show-diff` / `--summary` / `--timing` | `fix` | Control fix output ([details](./output.md#fix-output)) |

### Choose the Git diff comparison {#git-diff-options}

Use `=` when passing a value to `--diff`. `jafix check --diff README.md` means `--diff` with no value followed by the `README.md` path.

```sh
# Check PR branch changes since their common ancestor
jafix check --diff=origin/main...HEAD

# Compare two commit tips directly
jafix check --diff=main..HEAD

# Fix working tree changes since origin/main
jafix fix --diff=origin/main
```

`check --diff=BASE..HEAD` compares two commits directly; `BASE` and `HEAD` can each name a branch or a commit. `check --diff=BASE...HEAD` compares their common ancestor with the destination commit. Use `origin/main...HEAD` to check committed changes on a PR branch even when the working tree is clean. Git must be able to resolve both refs for either form; the three-dot form also needs the common ancestor locally.

A commit-range check reads the full file from the destination commit, then reports findings that start on added or changed lines using line numbers from that commit. For Markdown files, it uses the full document structure. `fix --diff=BASE` compares the `BASE` commit with the working tree and reads the full working tree file. It fixes only added or changed lines and writes to the working tree. Run `git add` to include the fixes in a commit. `--diff` with no value compares `HEAD` with the working tree; `check --staged` compares `HEAD` with the index. Settings and local link resolution always use the working tree.

### Supported source files {#source-files}

`check` selects the source language by file extension, ignoring case.

| Language | Extensions | Prose checked |
| --- | --- | --- |
| Rust | `.rs` | Line, block, and doc comments, and ordinary and raw strings |
| JavaScript / JSX | `.js`, `.mjs`, `.cjs`, `.jsx` | Line and block comments, JSDoc, quoted strings, untagged template literals without substitutions, JSX child text, and selected attribute values |
| TypeScript / TSX | `.ts`, `.mts`, `.cts`, `.tsx` | Same as JavaScript, with JSX syntax in `.tsx` files |
| Python | `.py`, `.pyw` | `#` comments, module, class, and function docstrings, and ordinary, raw, and triple-quoted strings. Byte strings, f-strings, and t-strings are skipped. |
| Go | `.go` | Line, block, and doc comments, and interpreted and raw strings. Compiler directives, import paths, and struct tags are skipped. |
| HTML | `.html`, `.htm` | HTML comments, element text, and selected attribute values. The contents of `script` and `style` are skipped. |
| YAML | `.yaml`, `.yml` | `#` comments and string values, including plain, quoted, and block scalars |
| TOML | `.toml` | `#` comments and string values, including basic, literal, and multiline strings |

Supported HTML and JSX attributes are `alt`, `aria-description`, `aria-label`, `placeholder`, and `title`. HTML attribute matching ignores case. Static strings in JSX child expressions and within supported attributes can also be checked. The extractor skips JS and TS property names and static module specifiers, and YAML and TOML keys. Static module specifiers include quoted strings and template literals without substitutions used as the first argument to `import()`.

Each line of a comment or string is a separate prose fragment. The extractor removes comment markers, decorative asterisks, and quotes, and splits fragments at recognized escapes and HTML character references. Inside HTML `textarea` and `title` elements, comment-like text is treated as element text. It does not evaluate code or interpolation. Enabled rules run on the extracted prose wherever they apply. Rules that need Markdown structure, such as link destination checks, have no such structure to inspect.

By default, `check` skips fragments classified as non-Japanese. Use `--all-languages` to include comments and Python docstrings in other languages. Static strings and display text still need kana or kanji.

Text and JSON output both use the original file's line and character column, starting at 1. The column includes source characters before the finding, such as comment markers and quotes. Displayed line numbers count LF, CRLF, and lone CR as line breaks. `--diff` and `--staged` select lines using Git’s line numbers. JSON findings in source files always have `fixable: false`. `fix` skips supported source files before reading them and omits them from its summary.

### Baselines {#baseline}

`jafix check --write-baseline <FILE> <PATH>...` saves the findings a regular `check` would report, including findings from fix rules and report rules. It exits with 0 on a successful save, including when there are findings. If the destination is also a check input or checking fails, the command exits with 2 and leaves the destination file intact.

`jafix check --baseline <FILE> <PATH>...` writes only new findings to standard output. It exits with 0 if there are no new findings, 1 if there are new findings, or 2 if the check fails. On a successful comparison, text mode reports the new, resolved, and continuing counts to standard error. JSON mode includes the counts in the [`baseline` field](./output.md#json). The comparison matches and counts findings individually, including when the output groups them.

Both options require file paths. If multiple arguments refer to the same file, the command checks it once. Either option conflicts with `--diff`, `--staged`, and standard input (`-`). `--write-baseline` also conflicts with `--baseline` and `--output-format`.

The baseline file has `schema_version` 1 and a `findings` array whose entries contain `path`, `rule_id`, and `context_hash`. Paths resolve symlinks and are relative to the working directory for files within it. The hash is the lowercase, 64-digit hexadecimal SHA-256 of the UTF-8 starting line without a leading document BOM or an LF, CRLF, or CR line ending, followed by an LF and the finding message. Identical entries match one for one. An unsupported version or an invalid baseline causes exit code 2. [Baseline workflow](../guides/usage.md#baseline)

## `diff` {#meaning-diff}

`jafix diff <BEFORE> <AFTER>` compares the prose in two files. `jafix diff --git [PATH]...` compares `HEAD` with the working tree. The command parses inputs as Markdown and leaves the files intact.

| Option | Behavior |
| --- | --- |
| `--git` | Compare changed files between `HEAD` and the working tree. Pass file or directory paths to limit the scope |
| `--encoding <ENCODING>` | Read input as `auto`, `utf-8`, or `shift-jis`. The default is `auto` |
| `--output-format <FORMAT>` | Write `text` or `json`. The default is `text` |
| `--fail-on-change` | Exit with code 1 when the report contains any candidates |
| `--schema` | Print the JSON Schema for JSON output. Use this option on its own |

Git mode reads working tree contents, including staged and unstaged changes. It covers additions, deletions, and renames. With no paths, it searches the whole repository. A path can select either the old or new location of a renamed file. Run `git add` to include untracked files. It skips binaries and symlinks. Unchanged prose, including in a pure file rename, yields no candidates.

See [Review changes in meaning](../guides/usage.md#meaning-diff) for the workflow and [`diff` output and exit codes](./output.md#meaning-diff-output) for the report format.

## `rules` {#rules}

`jafix rules` lists each rule's ID, enabled state, and the presets that enable at least one of its checks. A file or directory selects its project configuration. `--output-format json` emits the same list as an object. See the [output examples](../../reference/cli.md#rules).

## `lang` {#lang}

`jafix lang` classifies each Markdown paragraph, heading, and table as `ja`, `other`, or `unknown` and shows consecutive ranges. Supports `--output-format json` and `--schema`. See [Language detection](../concepts/language.md#lang).

## `variants` {#variants}

`jafix variants <PATH>...` finds possible spelling variants in rendered Markdown prose and lists each spelling's count and source locations as `path:line:column`. Lines and character columns start at 1. The command recognizes LF, CRLF, and CR as line endings. The command leaves the input files intact.

You can pass files with any extension. The command searches directories recursively for `.md`, `.markdown`, and `.txt` files, ignoring extension case. The search skips dot-prefixed entries and symbolic links.

| Option | Behavior |
| --- | --- |
| `--encoding <ENCODING>` | Read input as `auto`, `utf-8`, or `shift-jis`. The default is `auto` |
| `--prefer <SPELLING>` | Write a prh YAML dictionary to stdout using this spelling |
| `--replace <SPELLING>` | Select a spelling to replace. Repeat the option for more than one spelling |

To export a dictionary, use `--prefer` and `--replace` together and choose spellings from the same group in the listing. See [Create a dictionary from spelling variants](../guides/custom-rules.md#variants) for the workflow.

| Exit code | Meaning |
| --- | --- |
| 0 | The report or dictionary was written, including reports with no candidates |
| 2 | Invalid arguments, invalid spelling selections, or an input or output error |

## `hook` {#hook}

`jafix hook claude` and `jafix hook codex` read PostToolUse JSON from standard input, fix edited lines, and report remaining findings to standard error. Pass `--all-languages` to include non-Japanese prose. See [PostToolUse hooks](../integrations/hooks.md).

## `mcp` {#mcp}

`jafix mcp` serves `check_text` and `fix_text` over stdio. Pass `--project-dir <DIR>` to choose where to look up `.jafix.toml`. See [MCP server](../integrations/mcp.md).

## Command metadata (`--usage`) {#usage}

`jafix --usage` returns the command hierarchy, arguments, examples, and exit codes as one JSON object. See the [field definitions](../../reference/cli.md#usage).
