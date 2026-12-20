# AIエージェント連携



jafixをPostToolUse hookに登録すると、agentがUTF-8の `.md` ファイルを編集したあとに動きます。
編集で追加・変更した行を自動修正し、対象行から始まる指摘を標準エラー出力でagentに返します。

校正には `jafix check` と同じ[設定ファイル](./configuration.md)を使います。
`jafix hook claude` と `jafix hook codex` はPostToolUseの入力JSONを標準入力から読みます。



## Claude Code {#claude-code}

`~/.claude/settings.json` またはプロジェクトの `.claude/settings.json` に書きます。
EditとWriteの結果にある差分の `+` 行が対象です。
新規作成したファイルでは、全行から[言語の判定](../reference/language.md#hooks-all-languages)に従って対象行を絞ります。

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

`~/.codex/hooks.json` に書きます。
matcherは `apply_patch` だけにします。
jafixはパッチの `+` 行に対応する位置を編集後のファイルで探し、対象行を決めます。
`tool_name` が `apply_patch` の入力を処理します。`Bash` のコマンドにパッチが含まれていても対象外です。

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
`jafix hook`は日本語以外の本文を自動でスキップします。英語の段落も対象にする場合は`--all-languages`を付けてください。詳しくは[言語判定](../reference/language.md#hooks-all-languages)を参照してください。
:::

## agentに返る内容 {#output}

指摘があると、hookは標準エラーにメッセージを書いて終了コード2を返し、Claude CodeとCodexはそのメッセージをagentに届けます。Codexでは元のツール出力が置き換わるため、メッセージの1行目で編集が適用済みであることと指摘への対応を伝えます。

2行目からは `jafix check` と同じ書式で指摘を1件ずつ並べます。範囲が同じ指摘ルールの指摘は、`jafix check` と同じく1件にまとめます。同じ実行で対象行の判定やファイルの読み書きに失敗した場合は、指摘の後に理由を表示します。

```text
jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい
/path/to/t.md:2:1: [custom.pattern] 「照合」: AIが多用する語
```

同じ行をもう一度編集すると、その行が再び指摘の対象になります。終了コード1の場合は、Claude CodeとCodexのどちらでも利用者に失敗を表示し、agentは作業を続けます。

| 終了コード | 意味                                                                                                                                     |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| 0          | 指摘が無く、直したか、直すものが無かった                                                                                                 |
| 1          | 指摘が無く、入力JSONを読めない、設定ファイルが不正、対象行を決められない、ファイルを読み書きできない、のどれかに当たる(理由は標準エラー) |
| 2          | 対象行に指摘が1件以上ある(指摘と、あれば対象行を決められない理由などを標準エラーに書く)                                                  |

対象行を決められないのは、Claude Codeの入力に差分が無いときと、編集後のファイルでCodexのpatchのchunkの位置を1か所に決められないときです。そのファイルは変えずに、他のファイルは直します。



## 他のformatterと併用する {#formatters}

:::warning
jafixは編集直後のファイルを読み、校正の対象行を決めます。
oxfmtなどが同じファイルを先に書き換えると、対象行の位置を誤って判定することがあります。
別のformatterと併用する場合は、1つのスクリプトでjafixを先に実行します。
:::

```sh
#!/bin/sh
input=$(cat)
printf '%s' "$input" | jafix hook claude
# この後に他のformatterを呼ぶ
```



## 下書きをMCPで校正する {#mcp}

MCPクライアントにstdioの起動コマンド `jafix mcp` を登録します。Claude CodeまたはCodexでは次のコマンドを使えます。

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

`check_text` と `fix_text` は `text` 引数にMarkdownの本文を受け取ります。`check_text` は指摘を返します。`fix_text` は自動修正後の本文と、その本文に残った指摘を返します。どちらもファイルを書き換えません。

サーバーは共通設定と、起動ディレクトリから探したプロジェクト設定を使います。別の場所から設定を探すには `jafix mcp --project-dir /path/to/repo` を起動コマンドにします。ファイルを入力とする設定の `exclude` と `report-exclude`、リンク先を調べる `markdown.links` はMCPの本文には適用しません。



## Agent Skillを導入する {#agent-skill}

Agent Skillを導入すると、Claude CodeやCodexが日本語の文書を編集した後に、今回追加・変更した行と新規ファイルをjafixで校正します。hookを登録していない環境でも、agentが自動修正と手修正を使い分け、指摘が無くなるまで確かめます。

```sh
npx skills add mjun0812/jafix
```

手で導入する場合は、リポジトリの[`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix)ディレクトリを次の場所にコピーします。

| 対象        | 置き場所                 |
| ----------- | ------------------------ |
| Claude Code | `~/.claude/skills/jafix` |
| Codex       | `~/.agents/skills/jafix` |

skillは `jafix` コマンドを使うので、先にjafixをインストールします。
