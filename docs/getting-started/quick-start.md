import { Tab, Tabs } from '@rspress/core/theme';

# クイックスタート

まだインストールしていない場合は、[インストール](./installation.md)を参照してください。

## 文章をチェックする {#check}

次の内容で `example.md` を作ります。

```markdown filename="example.md"
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check` は有効なルールを使って本文を調べ、該当箇所を1件1行で出力します。ファイルの内容はそのままです。
各行には `パス:行:列: [ルールID] 文面` の順で表示します。範囲が同じ指摘ルールの指摘は1行にまとめ、ルールIDと文面をそれぞれ `, ` と ` / ` でつなぎます。 [まとめ方](../rules/behavior.md#report-merge)

```console
$ jafix check example.md
example.md:3:6: [typography.spacing] 日本語と英数字の間の空白を削除する
example.md:3:12: [typography.brackets] 全角括弧を半角にする
example.md:3:16: [typography.brackets] 全角括弧を半角にする
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

| 終了コード | 意味                                   |
| ---------- | -------------------------------------- |
| 0          | 修正できる箇所も指摘も見つからなかった |
| 1          | 修正できる箇所または指摘が見つかった   |
| 2          | 対象の指定、ファイルの読み込み、設定、結果の出力のいずれかに問題がある |

機械で結果を処理するには `jafix check --output-format json example.md` を使います。JSONにはチェックしたファイル数、指摘、処理中に発生したエラーが入ります。[JSONの形式](../reference/output.md#json)

## 自動修正する {#fix}

`jafix fix` は修正ルールに当たる箇所を自動で直し、ファイルに保存します。ファイルを渡したときは、出力オプションを省くと成功時に何も表示しません。

```console
$ jafix fix example.md
$ cat example.md
# メモ

jafixは全角括弧(かっこ)を半角にします。
結果をを確認します。
```

保存した変更を確認するときは、目的に合うオプションを指定します。

- `--list` は修正したファイルのパスだけを表示します。
- `--summary` は修正したファイル数と変更のなかったファイル数を表示します。
- `--timing` はファイルごとの処理時間を秒単位で表示します。
- `--show-diff` はファイルを保存したあと、修正前後の差分を表示します。

ファイルを保存せずに差分を確認するには `jafix fix --dry-run --show-diff example.md` を実行します。

この例では `fix` で括弧と空白が直ります。もう一度 `check` を実行すると、残った指摘を確認できます。

```console
$ jafix check example.md
example.md:4:4: [sentence.successive-word] 「を」が2回続いている
```

`check` と `fix` にはファイルを複数指定できます。jafixはファイルごとに文字コードを判定し、拡張子を問わずMarkdownの構文に従って本文を調べます。対応する文字コードはUTF-8とShift_JIS (CP932を含む)です。

`fix` は元の文字コードで保存します。自動で判定できないときは、`--encoding utf-8` または `--encoding shift-jis` で文字コードを指定します。

形態素解析を使う日本語向けルールは日本語の可能性がある段落や見出しに適用します。日本語と英語が混在する本文にも、それぞれ有効にしたルールを使えます。

## AIエージェントで使う {#ai-agents}

Claude CodeやCodexでは、hook・MCP・Agent Skillの3通りでjafixを使えます。

### PostToolUse hook {#hook}

agentが編集した行を自動修正し、残った指摘をagentに返します。

<Tabs>
<Tab label="Claude Code">

`~/.claude/settings.json`または`.claude/settings.json`に書きます。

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

`~/.codex/hooks.json`に書きます。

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
既定で日本語以外の本文をスキップします。英語の段落も校正する場合は、`--all-languages`を付けます。
:::

### MCP {#mcp}

ファイルへ保存する前に、下書きの文章を校正できます。

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

### Agent Skill {#agent-skill}

hookを登録していない環境でも、agentが編集後にjafixで校正するようにできます。

```sh
npx skills add mjun0812/jafix
```

返る内容や他のformatterとの併用など、詳しい設定は[AIエージェント連携](../guides/agents.md)にあります。

## 次に読むページ {#next}

- [使うルールを設定する](../guides/configuration.md)
- [Git差分・標準入力を校正する](../guides/diff-and-stdin.md)
- [AIエージェントと連携する(hook・MCP・Skill)](../guides/agents.md)
- [ルール一覧を調べる](../rules/index.md)
