# AI agent integration



Registered as a PostToolUse hook, jafix runs each time the agent edits a Markdown file (`.md`).
It applies automatic fixes to lines the edit added or changed, then reports any remaining findings on those lines to the agent.
Hooks process UTF-8 files.

The hooks read the [same configuration files](./configuration.md) as `jafix check`.
`jafix hook claude` and `jafix hook codex` read the PostToolUse JSON from standard input and write findings to standard error.



## Claude Code {#claude-code}

Add this to `~/.claude/settings.json` or to `.claude/settings.json` in the project.
jafix uses the `+` lines in the diff returned by `Edit` or `Write`. For new files, jafix considers every line before [filtering by language](../reference/language.md#hooks-all-languages).

```json filename=".claude/settings.json"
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

```json filename="hooks.json"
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

:::tip
By default, `jafix hook` skips non-Japanese prose. Add `--all-languages` to include English paragraphs. See [Language detection](../reference/language.md#hooks-all-languages) for details.
:::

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



## Proofread drafts with MCP {#mcp}

Register `jafix mcp` as a stdio server in your MCP client. For Claude Code or Codex, run one of these commands.

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

Both `check_text` and `fix_text` accept Markdown in a `text` argument. `check_text` returns findings. `fix_text` returns the corrected text and any remaining findings. The tools do not write files.

The server uses global settings and looks for project settings from its working directory. To use a different directory, launch it with `jafix mcp --project-dir /path/to/repo`. File exclusions (`exclude` and `report-exclude`) and `markdown.links` do not apply to MCP text input.



## Install the Agent Skill {#agent-skill}

With the Agent Skill installed, Claude Code and Codex proofread the lines they changed and the files they created after editing Japanese documents. Even without hooks, the agent runs the automatic fixes, rewrites the remaining findings by hand, and rechecks until none remain.

```sh
npx skills add mjun0812/jafix
```

To install it manually, copy the [`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix) directory from the repository to one of these locations.

| Agent       | Location                 |
| ----------- | ------------------------ |
| Claude Code | `~/.claude/skills/jafix` |
| Codex       | `~/.agents/skills/jafix` |

The skill runs the `jafix` command, so install jafix first.
