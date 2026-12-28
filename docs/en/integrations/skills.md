# Agent Skill

With the Agent Skill installed, Claude Code and Codex proofread the lines they changed and the files they created after editing Japanese documents. Even without hooks, the agent runs automatic fixes, rewrites remaining findings by hand, and rechecks until none remain.

The skill runs the `jafix` command, so [install jafix](../getting-started/installation.mdx) first.

## Install {#install}

```sh
npx skills add mjun0812/jafix
```

## Manual installation {#manual}

Copy the [`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix) directory from the repository to one of these locations:

| Agent | Location |
| --- | --- |
| Claude Code | `~/.claude/skills/jafix` |
| Codex | `~/.agents/skills/jafix` |
