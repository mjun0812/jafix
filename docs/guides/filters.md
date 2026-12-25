# 除外とフィルター

ファイルを丸ごと除外する`exclude` / `report-exclude`と、文書内の一部範囲を除外する`[filters]`を説明します。基本の設定は[設定とプリセット](./configuration.md)を参照してください。

## ファイルを除外する {#exclude}

| キー | 修正 | 指摘 |
| --- | --- | --- |
| `exclude` | しない | 出さない |
| `report-exclude` | する | 出さない |

```toml filename=".jafix.toml"
exclude = ["generated/**"]
report-exclude = ["docs/bad-examples.md"]
```

- 見出し内の修正箇所(指摘に回る箇所)も`report-exclude`の対象です。
- 値はglobで、symlinkを解決した実体パスと比べます(`*`・`?`は`/`をまたがず、`**`は0個以上のディレクトリに一致)。
- プロジェクト設定では`.jafix.toml`からの相対パターンが使えます。共通設定では絶対パス(`C:/work/docs/**`を含む)、`~/`、または`**/`から始まるパターンを指定します。
- globの特殊文字(`*`・`?`・`[`・`{`)より前の部分にある`~/`とsymlinkは展開・解決して比較します。

## 文書内の範囲を除外する {#filters}

`[filters]`で文書内の特定範囲を修正と指摘の両方から外せます。どちらも初期状態では無効(`false`)です。`true`またはオプションの表で有効にします。

```toml filename=".jafix.toml"
[filters]
comments = true
allowlist = { allow = ["/TODO: 公開前に消す/"], allowlistConfigPaths = ["allow.yml"] }
```

範囲の始点と終点がどちらも除外範囲の内側か境界にある指摘・修正(利用者の置き換えを含む)を除きます。判定は文書全体に対して行い、修正が重なる優先順位の決定より前に除外します。

### HTMLコメントで除外する(`comments`) {#comments}

無効化コメント(既定`textlint-disable`)から有効化コメント(既定`textlint-enable`)までを対象から外します。有効化コメントを省くと文書末尾まで除外します。

```markdown
<!-- textlint-disable expression.draft-residue, sentence.length -- 公開前に消す -->

TODO: この段落の指摘は出ません

<!-- textlint-enable -->
```

- ルールIDをカンマ区切りで指定します(空なら全ルール対象)。`--`以降はメモとして無視されます。
- IDは`expression.draft-residue`のように「分野.ルール」の2階層で書きます(`.todo`のような3階層目や`textlint-disable-next-line`は一致しません)。
- `anti-ai-slop/expression.draft-residue`のようにプリセット名を付けると、そのプリセットに1項目でも含まれるルール全体を無効にします。
- 引用・リスト項目・表のセル・見出し内のコメントも有効です(コードブロックとインラインコード内は対象外)。
- `disablingComment` / `enablingComment`でコメント文字列を変更できます(大文字・小文字を区別)。

### パターンで除外する(`allowlist`) {#allowlist}

一致した範囲をすべてのルールから外します。元のMarkdownソース全体(コード・URL・HTML・front matterを含む)に対して当てます。

- `allow`: 除外する[パターン記法](../reference/config.md#patterns)の配列。
- `allowlistConfigPaths`: 文字列配列を書いた`.json` / `.yml` / `.yaml`ファイルパスの配列(相対パスは設定ファイル基準、`~/`展開対応)。`allow`の後に結合して適用します。
