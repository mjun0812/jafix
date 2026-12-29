# 除外とフィルター

基本設定は[設定とプリセット](./configuration.md)にあります。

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
- 値はglobで、symlink解決後の実体パスと比べます(`*`・`?`は`/`をまたがず、`**`は0個以上のディレクトリに一致)。
- プロジェクト設定では`.jafix.toml`基準の相対パターンが使えます。共通設定では絶対パス(`C:/work/docs/**`を含む)、`~/`、`**/`始まりのみ指定できます。
- glob特殊文字(`*`・`?`・`[`・`{`)より前の`~/`とsymlinkは展開・解決して比べます。

## 文書内の範囲を除外する {#filters}

`[filters]`で文書内の特定範囲を修正・指摘の両方から外せます。初期状態ではどちらも無効(`false`)です。`true`またはオプションの表で有効にします。

```toml filename=".jafix.toml"
[filters]
comments = true
allowlist = { allow = ["/TODO: 公開前に消す/"], allowlistConfigPaths = ["allow.yml"] }
```

始点・終点ともに除外範囲の内側または境界にある指摘・修正(利用者の置き換えを含む)を除きます。判定は文書全体に対して行い、修正重複の優先順位決定より前に適用します。

### HTMLコメントで除外する(`comments`) {#comments}

無効化コメント(既定`textlint-disable`)から有効化コメント(既定`textlint-enable`)までを除外します。有効化コメントを省くと文書末尾まで除外します。

```markdown
<!-- textlint-disable expression.draft-residue, sentence.length -- 公開前に消す -->

TODO: この段落の指摘は出ません

<!-- textlint-enable -->
```

- ルールIDをカンマ区切りで指定します(空なら全ルール対象)。`--`以降はメモとして無視します。
- IDは`expression.draft-residue`のように2階層で書きます(`.todo`などの3階層目や`textlint-disable-next-line`は一致しません)。
- `anti-ai-slop/expression.draft-residue`のようにプリセット名を付けると、そのプリセットに1項目でも含まれるルール全体を無効にします。
- 引用・リスト項目・表のセル・見出し内のコメントも有効です(コードブロックとインラインコード内は対象外)。
- `disablingComment` / `enablingComment`でコメント文字列を変更できます(大文字・小文字を区別)。

### パターンで除外する(`allowlist`) {#allowlist}

一致範囲を全ルールから除外します。元のMarkdownソース全体(コード・URL・HTML・front matterを含む)に対して当てます。

- `allow`: 除外する[パターン記法](../reference/config.md#patterns)の配列
- `allowlistConfigPaths`: 文字列配列を書いた`.json` / `.yml` / `.yaml`パスの配列(相対パスは設定ファイル基準、`~/`展開対応)。`allow`の後に結合して適用します
