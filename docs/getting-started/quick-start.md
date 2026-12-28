# クイックスタート

まだインストールしていない場合は、[インストール](./installation.mdx)を参照してください。

## 文章をチェックする {#check}

次の内容で `example.md` を作ります。

```markdown filename="example.md"
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check`を実行すると、ファイルを書き換えずに該当箇所を1件1行で出力します。

```console
$ jafix check example.md
example.md:3:6: [typography.spacing] 日本語と英数字の間の空白を削除する
example.md:3:12: [typography.brackets] 全角括弧を半角にする
example.md:3:16: [typography.brackets] 全角括弧を半角にする
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

各行は`パス:行:列: [ルールID] 文面`の形式です。指摘が見つかったときの終了コードは`1`、問題がなければ`0`です。JSON出力や終了コードの詳細は[出力形式と終了コード](../reference/output.md)にあります。

## 自動修正する {#fix}

`jafix fix`を実行すると、修正ルールに当たる箇所を自動で直してファイルに保存します。

```console
$ jafix fix example.md
$ cat example.md
# メモ

jafixは全角括弧(かっこ)を半角にします。
結果をを確認します。
```

ファイルを保存せずに変更内容だけ確認したいときは、`--dry-run --show-diff`を付けます。

```sh
jafix fix --dry-run --show-diff example.md
```

もう一度`jafix check`を実行すると、自動修正されずに残った指摘を確認できます。

```console
$ jafix check example.md
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

## AIエージェントに組み込む {#ai-agents}

Claude CodeやCodexでは、目的に応じて3通りの連携方法を選べます。

- **[PostToolUse hook](../integrations/hooks.md)**: 編集直後に追加・変更した行を自動修正し、残った指摘をagentに返す
- **[MCPサーバー](../integrations/mcp.md)**: ファイルへ保存する前に、下書きの文章を校正する
- **[Agent Skill](../integrations/skills.md)**: hookを登録していない環境でも、agentに校正手順を実行させる

## 次に読むページ {#next}

- [チェックと自動修正(Git差分・標準入力)](../guides/usage.md)
- [設定とプリセット](../guides/configuration.md)
- [ルール一覧](../rules/index.md)
- [CLIコマンドリファレンス](../reference/cli.md)
