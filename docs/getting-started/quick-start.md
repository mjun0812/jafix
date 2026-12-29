# クイックスタート

前提: [インストール](./installation.mdx)

## 文章をチェックする {#check}

```markdown filename="example.md"
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check`はファイルを変更せず、指摘を1件1行で出力します。

```console
$ jafix check example.md
example.md:3:6: [typography.spacing] 日本語と英数字の間の空白を削除する
example.md:3:12: [typography.brackets] 全角括弧を半角にする
example.md:3:16: [typography.brackets] 全角括弧を半角にする
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

書式は`パス:行:列: [ルールID] 文面`です。終了コードは指摘なしで`0`、指摘ありで`1`です。JSON出力やその他の終了コードは[出力形式と終了コード](../reference/output.md)にあります。

## 自動修正する {#fix}

`jafix fix`は修正ルールを適用して上書き保存します。

```console
$ jafix fix example.md
$ cat example.md
# メモ

jafixは全角括弧(かっこ)を半角にします。
結果をを確認します。
```

保存前に差分だけ確認するには`--dry-run --show-diff`を付けます。

```sh
jafix fix --dry-run --show-diff example.md
```

再実行すると、自動修正対象外の指摘だけが残ります。

```console
$ jafix check example.md
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

## AIエージェント連携 {#ai-agents}

Claude Code・Codexとの連携方法:

- **[PostToolUse hook](../integrations/hooks.md)**: 編集直後に追加・変更した行を自動修正し、残った指摘をagentに返す
- **[MCPサーバー](../integrations/mcp.md)**: ファイル保存前に下書きを校正する
- **[Agent Skill](../integrations/skills.md)**: hook未設定の環境でもagentに校正手順を実行させる

## 関連ページ {#next}

- [チェックと自動修正(Git差分・標準入力)](../guides/usage.md)
- [設定とプリセット](../guides/configuration.md)
- [ルール一覧](../rules/index.md)
- [CLIコマンド](../reference/cli.md)
