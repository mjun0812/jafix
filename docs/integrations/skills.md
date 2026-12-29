# Agent Skill

Claude Code・Codexが日本語文書を編集した後に、追加・変更した行と新規ファイルを`jafix`で校正します。PostToolUse hook未設定の環境でも、自動修正と手修正で指摘がなくなるまで確認します。

前提: [`jafix`のインストール](../getting-started/installation.mdx)

## インストール {#install}

```sh
npx skills add mjun0812/jafix
```

## 手動配置 {#manual}

リポジトリの[`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix)を次のパスへコピーします。

| 対象 | 置き場所 |
| --- | --- |
| Claude Code | `~/.claude/skills/jafix` |
| Codex | `~/.agents/skills/jafix` |
