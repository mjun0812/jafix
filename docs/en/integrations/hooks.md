# Agent hooks

With a hook registered, jafix runs each time an agent edits a Markdown file (`.md`).
It applies automatic fixes to lines the edit added or changed, then reports any remaining findings on those lines to the agent.
Hooks process UTF-8 files.

The hooks read the [same configuration files](../guides/configuration.md) as `jafix check`.
`jafix hook claude` and `jafix hook codex` read the PostToolUse JSON from standard input and write findings to standard error.

## Claude Code {#claude-code}

Add this to `~/.claude/settings.json` or to `.claude/settings.json` in the project.
jafix uses the `+` lines in the diff returned by `Edit` or `Write`. For new files, jafix considers every line before [filtering by language](../concepts/language.md#hooks-all-languages).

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
jafix locates the `+` lines of the patch in the edited file. It processes inputs with `tool_name` set to `apply_patch`, including shell commands that Codex intercepts and applies itself. It ignores events labeled `Bash`.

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

## OpenCode {#opencode}

In an [OpenCode v2 server plugin](https://opencode.ai/docs/build/plugins/server/), pass the session directory and the completed tool result to `jafix hook opencode`. The hook uses added lines in `result.metadata.files[].patch` for local edits. Without the diff, it leaves the file unchanged.

```ts
import { Plugin } from "@opencode/plugin";
import { spawnSync } from "node:child_process";

export default Plugin.define({
  id: "jafix",
  async setup(ctx) {
    await ctx.tool.hook("execute.after", async (event) => {
      const { tool, status } = event;
      if (status !== "completed" || !["edit", "write", "patch"].includes(tool)) return;
      const { directory: cwd } = (await ctx.session.get({ sessionID: event.sessionID })).location;
      const result = { metadata: event.result.metadata };
      const run = spawnSync("jafix", ["hook", "opencode"], {
        input: JSON.stringify({ cwd, tool, status, result }),
        encoding: "utf8",
      });
      if (run.status !== 2) return;
      const content = event.result.content;
      const text = "\n" + run.stderr;
      event.result = {
        ...event.result,
        content: typeof content === "string"
          ? content + text
          : [...(content ?? []), { type: "text", text }],
      };
    });
  },
});
```

## Antigravity {#antigravity}

Register both events in [Antigravity hooks](https://antigravity.google/docs/hooks/). Use a version that supports `overwriteResult` (CLI 1.5.22 or later). Before the edit, jafix saves a hash of each line in a temporary file keyed by conversation, tool call and path. After the edit it removes that file and compares the lines. A missing snapshot leaves the document untouched. If the tool is cancelled without a post event, the hashes may remain in the temporary directory.

Antigravity receives JSON on standard output with exit code 0. When there are findings, `overwriteResult` appends them to the original tool result.

```json filename="hooks.json"
{
  "jafix": {
    "PreToolUse": [{
      "matcher": "edit_file|write_file",
      "hooks": [{ "type": "command", "command": "jafix hook antigravity" }]
    }],
    "PostToolUse": [{
      "matcher": "edit_file|write_file",
      "hooks": [{ "type": "command", "command": "jafix hook antigravity" }]
    }]
  }
}
```

:::tip
Use `--exclude-dir NAME` to skip a directory by name only in hooks. By default, `jafix hook` skips non-Japanese prose. Add `--all-languages` to include English paragraphs. See [Language detection](../concepts/language.md#hooks-all-languages) for details.
:::

## What the agent receives {#output}

For Claude Code, Codex and OpenCode, jafix writes findings to standard error and exits with code 2. Antigravity uses the JSON response described above.
From the second line on, the format matches `jafix check`, including one merged line for report rules that cover the same range.
Findings show paths relative to the `cwd` in the hook input for files under that directory and absolute paths for other files.

```text
jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい
docs/notes.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

The first line tells the agent that the edit has been applied, and that it should fix the findings or move on if they are false positives.

| Exit code | Meaning |
| --- | --- |
| 0 | No findings, or a successful JSON response to Antigravity |
| 1 | No findings, but the input or configuration was invalid, or file I/O failed |
| 2 | Findings on the edited lines for Claude Code, Codex or OpenCode |

Exit code 1 does not stop the agent.
If Claude Code supplies no diff, or a Codex patch chunk has no unique position in the edited file, jafix skips that file and proceeds with the other files. When findings and errors occur together, jafix reports the errors after the findings.

## Use with other formatters {#formatters}

:::warning
jafix locates the lines in the file as the agent just wrote it.
If another formatter rewrites the same file first, line positions may no longer match.
Call jafix first within one script.
:::

```sh
#!/bin/sh
input=$(cat)
printf '%s' "$input" | jafix hook claude
# call other formatters after this
```
