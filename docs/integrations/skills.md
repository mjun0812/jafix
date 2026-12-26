# Agent Skill

Agent Skillを導入すると、Claude CodeやCodexが日本語の文書を編集した後に、今回追加・変更した行と新規ファイルをjafixで校正します。
PostToolUse hookを登録していない環境でも、agentが自動修正と手修正を使い分け、指摘が無くなるまで確かめます。

skillは`jafix`コマンドを使うため、先に[インストール](../getting-started/installation.mdx)を済ませておきます。

## インストール {#install}

```sh
npx skills add mjun0812/jafix
```

## 手動で配置する {#manual}

手で導入する場合は、リポジトリの[`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix)ディレクトリを次の場所にコピーします。

| 対象 | 置き場所 |
| --- | --- |
| Claude Code | `~/.claude/skills/jafix` |
| Codex | `~/.agents/skills/jafix` |
