# Git diff and standard input



Proofread only changed lines in a Git repository or text piped from standard input.



## Lint and fix Git changes {#git-diff}

In a Git repository, `--diff` checks or fixes lines added or changed since `HEAD`. jafix reads each whole file for Markdown context.

```sh
jafix check --diff
jafix fix --diff
```

`fix --diff` writes to the working tree. Run `git add` to include the fixes in your commit.

Use `check --staged` to check the staged changes. It reads the text to check from the Git index.

```sh
jafix check --staged
```

Pass file paths to limit the scope of any of these commands. Run `git add` to include untracked files in the diff.



### Details {#git-diff-details}



`--diff` compares `HEAD` with the working tree. `check --staged` compares `HEAD` with the index and reads the staged file contents. Both use settings from the working tree. See the [target-line and scope rules](../../guides/diff-and-stdin.md#git-diff).



## Standard input {#stdin}

Pass `-` as the sole input to check or fix one document from standard input. Use `./-` for a file named `-`.

```sh
printf '%s\n' '本文（補足）です。' | jafix check -
printf '%s\n' '本文（補足）です。' | jafix fix -
```

### Findings and fixed text {#stdin-output}

`check -` uses `<stdin>` as the path for findings, including in JSON output. `fix -` writes the fixed text to standard output. `fix --dry-run -` suppresses the text. Add `--show-diff` to write a UTF-8 diff when there are changes. `--summary` and `--timing` write to standard error. [Stream behavior and exit codes](../../guides/diff-and-stdin.md#stdin-output)

### Encoding and PowerShell {#stdin-encoding}

When you pipe or redirect the result of `fix -`, jafix preserves the input encoding and line endings. PowerShell may convert text in pipelines and redirections. Pass a file name, as in `jafix fix notes.md`, to let jafix read and write the file directly. [Encoding details and PowerShell example](../../guides/diff-and-stdin.md#stdin-encoding)

### Configuration and arguments {#stdin-config}

jafix loads global settings and searches for project settings from the current directory. `exclude`, `report-exclude`, and `markdown.links` apply to file inputs only. With `-`, an additional input causes exit code 2. The same applies to `--diff`, `check --staged` and `fix --list`. `fix -` requires `--dry-run` when using `--show-diff`.
