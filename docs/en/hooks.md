# Hooks

Registered as a PostToolUse hook, jafix runs each time the agent edits a Markdown file (`.md`).
It applies automatic fixes to lines the edit added or changed, then reports any remaining findings on those lines to the agent.
Hooks process UTF-8 files.

The hooks read the [same configuration files](./configuration.md) as `jafix check`.
`jafix hook claude` and `jafix hook codex` read the PostToolUse JSON from standard input and write findings to standard error.

## Claude Code {#claude-code}

Add this to `~/.claude/settings.json` or to `.claude/settings.json` in the project.
jafix uses the `+` lines in the diff returned by `Edit` or `Write`. For new files, jafix considers every line before [filtering by language](#include-non-japanese).

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude" }]
      }
    ]
  }
}
```

## Codex {#codex}

Add this to `~/.codex/hooks.json`.
Set the matcher to `apply_patch` only.
jafix locates the `+` lines of the patch in the edited file. It processes inputs with `tool_name` set to `apply_patch`, so patches passed through `Bash` are outside the hook's scope.

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "apply_patch",
        "hooks": [{ "type": "command", "command": "jafix hook codex" }]
      }
    ]
  }
}
```

## Include non-Japanese prose {#include-non-japanese}

By default, both `jafix hook claude` and `jafix hook codex` skip fixes and findings for non-Japanese prose. This preserves the spaces in English paragraphs such as `The word 日本語 means Japanese.` The hooks use the same [language detection](./cli.md#lang) as `jafix lang` on the edited file.

- If the whole document is `other` (not Japanese), jafix skips the file entirely.
- Otherwise, jafix removes the lines of paragraphs, headings, and tables detected as `other` from the target lines.
- jafix fixes and reports the lines of `ja` blocks and of `unknown` blocks (whose language cannot be decided). It does the same for lines outside the prose, such as code blocks and blank lines.
- Skipped files and lines produce no output. If no other line has findings, the exit code is 0 and nothing is written to standard error, so editing an English document adds nothing to what the agent receives.

Enabling English rules does not change which lines the hooks target. To include non-Japanese prose, add `--include-non-japanese`. For Codex, use `jafix hook codex --include-non-japanese`. For Claude Code, use the following configuration.

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude --include-non-japanese" }]
      }
    ]
  }
}
```

## What the agent receives {#output}

When there are findings, jafix writes them to standard error in this form and exits with code 2.
From the second line on, the format matches `jafix check`, including one merged line for report rules that cover the same range.

```text
jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい
/path/to/notes.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

The first line tells the agent that the edit has been applied, and that it should fix the findings or move on if they are false positives.

| Exit code | Meaning                                                                     |
| --------- | --------------------------------------------------------------------------- |
| 0         | No findings                                                                 |
| 1         | No findings, but the input or configuration was invalid, or file I/O failed |
| 2         | Findings on the edited lines                                                |

Exit code 1 does not stop the agent.
If Claude Code supplies no diff, or a Codex patch chunk has no unique position in the edited file, jafix skips that file and proceeds with the other files. When findings and errors occur together, jafix reports the errors after the findings.

## Use with other formatters {#formatters}

jafix locates the lines in the file as the agent just wrote it.
If another formatter rewrites the same file, call jafix first within one script.

```sh
#!/bin/sh
input=$(cat)
printf '%s' "$input" | jafix hook claude
# call other formatters after this
```
