# MCPサーバー

`jafix mcp`をMCPクライアントに登録すると、ファイルを保存する前にagentが下書きの文章を直接チェックし、自動修正した本文を受け取れます。

## 登録手順 {#setup}

MCPクライアントにstdioの起動コマンド`jafix mcp`を登録します。Claude CodeまたはCodexでは次のコマンドを使えます。

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

## 提供するツール {#tools}

`jafix mcp`はstdioで起動し、次の2つのツールを提供します。どちらもファイルを書き換えません。

| ツール | 入力 | 応答 |
| --- | --- | --- |
| `check_text` | `text` (Markdown本文) | `structuredContent.findings`に指摘を返す |
| `fix_text` | `text` (Markdown本文) | 自動修正後の本文を`text`に、その本文に残った指摘を`structuredContent.findings`に返す |

`findings`の各項目は、[JSON出力](../reference/output.md#json)の`findings`から`path`を省いた形です。`fix_text`の指摘位置は修正後の本文を基準にします。

## 設定の読み込み {#config}

サーバーは共通設定と、起動ディレクトリから探したプロジェクト設定を使います。別の場所から設定を探すには、`--project-dir`を起動コマンドに付けます。

```sh
jafix mcp --project-dir /path/to/repo
```

ファイルを入力とする設定の`exclude`と`report-exclude`、リンク先を調べる`markdown.links`はMCPの本文には適用しません。
