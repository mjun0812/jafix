import { Tab, Tabs } from '@rspress/core/theme';

# Quick start

If you have not installed jafix yet, see [Installation](./installation.md).

## Lint a file {#check}

Create `example.md` with this content.

```markdown filename="example.md"
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check` checks the prose against the enabled rules and prints one line per finding without changing the file.
The format is `path:line:column: [rule-id] message`. Messages are in Japanese. Findings from report rules that cover the same range appear on one line, with the rule IDs joined by `, ` and the messages by ` / `. [How findings are merged](../rules/behavior.md#findings)

```console
$ jafix check example.md
example.md:3:6: [typography.spacing] 日本語と英数字の間の空白を削除する
example.md:3:12: [typography.brackets] 全角括弧を半角にする
example.md:3:16: [typography.brackets] 全角括弧を半角にする
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

| Exit code | Meaning                                                   |
| --------- | --------------------------------------------------------- |
| 0         | No output                                                 |
| 1         | One or more lines were printed                            |
| 2         | The target selection, file read, configuration, or output failed |

Use `jafix check --output-format json example.md` to get machine-readable results, including the number of files checked, findings, and execution errors. [JSON format](../reference/output.md#json)

## Apply automatic fixes {#fix}

`jafix fix` applies the fix rules and rewrites the file. When you pass files, it is silent on success by default.

```console
$ jafix fix example.md
$ cat example.md
# メモ

jafixは全角括弧(かっこ)を半角にします。
結果をを確認します。
```

Use these options to see the results:

- `--list` prints only the paths of changed files.
- `--summary` prints the number of changed and unchanged files.
- `--timing` prints the processing time for each file in seconds.
- `--show-diff` saves the files and prints a unified diff of the changes.

Run `jafix fix --dry-run --show-diff example.md` to preview the diff without writing the file.

Report rules never rewrite the file.
Run `check` again to see what is left to fix by hand.

```console
$ jafix check example.md
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

You can pass several files.
`check` and `fix` detect UTF-8 or Shift_JIS (including CP932) for each file.
Each file is read as Markdown regardless of its extension.

`fix` saves the file in its original encoding. If automatic detection fails, specify `--encoding utf-8` or `--encoding shift-jis`.

Rules that analyze Japanese words and grammar run on paragraphs and headings that may contain Japanese. You can enable both Japanese and English rules for mixed-language text.

## Use with AI agents {#ai-agents}

You can use jafix with Claude Code or Codex through hooks, MCP, or the Agent Skill.

### PostToolUse hook {#hook}

Hooks automatically fix the lines an agent edits and return remaining findings to the agent.

<Tabs>
<Tab label="Claude Code">

Add this to `~/.claude/settings.json` or `.claude/settings.json`.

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

</Tab>
<Tab label="Codex">

Add this to `~/.codex/hooks.json`.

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

</Tab>
</Tabs>

:::tip
By default, jafix skips non-Japanese prose. Add `--all-languages` if you also want to proofread English paragraphs.
:::

### MCP {#mcp}

Proofread draft text before writing it to a file.

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

### Agent Skill {#agent-skill}

Have the agent run jafix after editing even when hooks are not configured.

```sh
npx skills add mjun0812/jafix
```

See [AI agent integration](../guides/agents.md) for output details, formatter ordering, and manual skill installation.

## Next steps {#next}

- [Configure rules](../guides/configuration.md)
- [Use with Git diff and standard input](../guides/diff-and-stdin.md)
- [Integrate with AI agents (hooks, MCP, Skill)](../guides/agents.md)
- [Browse all rules](../rules/index.md)
