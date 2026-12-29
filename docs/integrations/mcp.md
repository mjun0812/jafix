# MCPサーバー

`jafix mcp`をstdio MCPサーバーとして登録すると、ファイル保存前に下書き本文をチェック・自動修正できます。

## 登録手順 {#setup}

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

## 提供するツール {#tools}

どちらもファイルは変更しません。

| ツール | 入力 | 応答 |
| --- | --- | --- |
| `check_text` | `text` (Markdown本文) | `structuredContent.findings`に指摘を返す |
| `fix_text` | `text` (Markdown本文) | 自動修正後の本文を`text`、残った指摘を`structuredContent.findings`に返す |

`findings`の各要素は[JSON出力](../reference/output.md#json)から`path`を除いた形式です。`fix_text`の指摘位置は修正後の本文基準です。

## 設定の読み込み {#config}

共通設定と起動ディレクトリから探したプロジェクト設定を使います。探索起点を変えるには`--project-dir`を指定します。

```sh
jafix mcp --project-dir /path/to/repo
```

ファイル対象の`exclude`・`report-exclude`・`markdown.links`は適用しません。
