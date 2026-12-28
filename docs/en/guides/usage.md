# Checking and fixing

This page covers how to use `jafix check` and `jafix fix`, proofread Git changes, review a rewrite, compare against a baseline, and process standard input.

## `check` and `fix` {#check-and-fix}

`jafix check` prints findings without modifying files. `jafix fix` applies automatic fixes and saves the updated files.

```sh
jafix check example.md
jafix fix example.md
```

Both commands accept multiple files. You can check Markdown prose and text in supported source files together.

### Preview changes before writing {#dry-run}

When given file paths, `jafix fix` is silent on success. Use display options to inspect changes:

```sh
# Preview unified diff without modifying files
jafix fix --dry-run --show-diff example.md

# Save fixes and print changed file paths and counts
jafix fix --list --summary example.md
```

See [Output formats and exit codes](../reference/output.md#fix-output) for all display options.

## Check text in source code {#source-prose}

Pass source files to `jafix check` before reviewing or committing code. It checks comments, doc comments, and static strings containing Japanese, including display text in JSX and HTML.

```sh
jafix check src/main.rs src/App.tsx
jafix check --staged -- src/main.rs src/App.tsx
```

Use the line and column in each finding to locate and edit the source in your editor. `fix` skips supported source files. [Supported languages and extraction rules](../reference/cli.md#source-files)

## Lint and fix Git changes {#git-diff}

In a Git repository, `--diff` checks or fixes lines added or changed since `HEAD`. jafix reads each whole file and reports findings that start on changed lines.

```sh
jafix check --diff
jafix fix --diff
```

`fix --diff` writes to the working tree. Run `git add` to include the fixes in your commit.

Use `check --staged` to check staged changes. It reads the text to check from the Git index.

```sh
jafix check --staged
```

Pass file paths to limit the scope of any of these commands. Run `git add` to include untracked files in the diff.

### Details {#git-diff-details}

`--diff` compares `HEAD` with the working tree. `check --staged` compares `HEAD` with the index and reads the staged file contents. Both use settings from the working tree. See the [target-line and scope rules](../../guides/usage.md#git-diff) in Japanese.

## Review changes in meaning {#meaning-diff}

Use `jafix diff` after a rewrite to look for changes in meaning. If `上限は10件です。` becomes `上限は12件です。`, the report shows the original and revised sentence with their line numbers. It also flags changes such as an instruction to submit a form becoming an instruction to avoid submitting it.

```sh
# Compare a saved original with the revised file.
jafix diff before.md after.md

# Compare HEAD with the working tree for documents in Git.
jafix diff --git docs/

# Produce JSON and exit with code 1 if there are candidates.
jafix diff --git --output-format json --fail-on-change docs/
```

`check --diff` proofreads lines added or edited in Git. `diff` compares the prose in both versions for changes in numbers, units, deadlines, negation and its scope, conditions, obligations, and requests, including changes in the subject of an obligation or the action or item requested.

The comparison uses prose in paragraphs, lists, headings, and block quotes, as well as table cells. It excludes code and link destinations. It splits sentences after rendering the prose, so changing only bold formatting or making existing prose a link yields no candidate.

The comparison anchors on identical sentences and pairs similar sentences one to one within changed regions. Moving an unchanged sentence yields no candidate. Unmatched additions and deletions can produce candidates for numbers, conditions, or other signals in that sentence. Splitting or joining sentences can leave parts reported as additions or deletions.

The comparison pairs table rows and compares the cells in each column. Moving an unchanged row yields no candidate.

Treat the results as candidates for review. Extensive paraphrasing can yield false positives or missed changes. See [`diff` output and exit codes](../reference/output.md#meaning-diff-output) for the report format.

## Detect new findings with a baseline {#baseline}

When introducing new rules to existing documents, enable the rules and save the current findings as a baseline. In CI, check the same collection of documents against that baseline. New findings cause exit code 1.

```sh
# Record current findings and commit baseline.json to the repository.
jafix check --write-baseline baseline.json docs/*.md

# Compare the latest findings in CI.
jafix check --baseline baseline.json docs/*.md
```

Run both commands from the same directory within the project, using the same path conventions and proofreading settings. Relative paths let you compare across checkouts. A finding still matches after a line number shift if its file, starting line text, rule IDs, and message match. Editing the starting line or renaming a file counts the new occurrence as new and the old occurrence as resolved. Findings in files left out of the comparison also count as resolved.

Use the Git diff options to check edited lines. A baseline comparison checks the selected files in full, so it can also catch findings on untouched lines after a change to the rules. See the [CLI reference](../reference/cli.md#baseline) for output and argument details.

## Standard input {#stdin}

Pass `-` as the sole input to check or fix one document from standard input. Use `./-` for a file named `-`.

```sh
printf '%s\n' '本文（補足）です。' | jafix check -
printf '%s\n' '本文（補足）です。' | jafix fix -
```

### Findings and fixed text {#stdin-output}

`check -` uses `<stdin>` as the path for findings, including in JSON output. `fix -` writes the fixed text to standard output. `fix --dry-run -` suppresses the text. Add `--show-diff` to write a UTF-8 diff when there are changes. `--summary` and `--timing` write to standard error. [Stream behavior and exit codes](../../guides/usage.md#stdin-output)

### Encoding and PowerShell {#stdin-encoding}

When you pipe or redirect the result of `fix -`, jafix preserves the input encoding and line endings. PowerShell may convert text in pipelines and redirections. Pass a file name, as in `jafix fix notes.md`, to let jafix read and write the file directly. [Encoding details and PowerShell example](../../guides/usage.md#stdin-encoding)

### Configuration and arguments {#stdin-config}

jafix loads global settings and searches for project settings from the current directory. `exclude`, `report-exclude`, and `markdown.links` apply to file inputs only. With `-`, an additional input causes exit code 2. The same applies to `--diff`, `check --staged`, and `fix --list`. `fix -` requires `--dry-run` when using `--show-diff`.
