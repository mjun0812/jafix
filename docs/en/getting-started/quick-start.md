# Quick start

If you have not installed jafix yet, see [Installation](./installation.mdx).

## Lint a file {#check}

Create `example.md` with this content:

```markdown filename="example.md"
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check` checks the prose against enabled rules and prints one line per finding without changing the file:

```console
$ jafix check example.md
example.md:3:6: [typography.spacing] 日本語と英数字の間の空白を削除する
example.md:3:12: [typography.brackets] 全角括弧を半角にする
example.md:3:16: [typography.brackets] 全角括弧を半角にする
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

Each line uses `path:line:column: [rule-id] message`. Exit code `1` means findings were reported, and `0` means none were found. See [Output formats and exit codes](../reference/output.md) for JSON output and exit codes.

## Apply automatic fixes {#fix}

`jafix fix` applies fix rules and saves the file:

```console
$ jafix fix example.md
$ cat example.md
# メモ

jafixは全角括弧(かっこ)を半角にします。
結果をを確認します。
```

To preview changes without modifying the file, pass `--dry-run --show-diff`:

```sh
jafix fix --dry-run --show-diff example.md
```

Run `jafix check` again to inspect remaining findings that need manual edits:

```console
$ jafix check example.md
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

## Use with AI agents {#ai-agents}

You can integrate jafix with Claude Code or Codex in three ways:

- **[PostToolUse hooks](../integrations/hooks.md)**: automatically fix edited lines and return remaining findings after each edit
- **[MCP server](../integrations/mcp.md)**: proofread draft text before writing to a file
- **[Agent Skill](../integrations/skills.md)**: have the agent run jafix after editing even without hooks

## Next steps {#next}

- [Checking and fixing (Git diff and standard input)](../guides/usage.md)
- [Configuration and presets](../guides/configuration.md)
- [Browse all rules](../rules/index.md)
- [CLI commands reference](../reference/cli.md)
