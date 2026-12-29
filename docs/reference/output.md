# 出力形式と終了コード

## 文字コード {#encoding}

ファイルごとに自動判定します。UTF-8として読めない場合はShift_JIS(CP932含む)と推定し、再変換で元バイト列を再現できるときのみ読み込みます。

- 自動判定できない場合は`--encoding utf-8`または`--encoding shift-jis`で明示指定します(全引数に適用)。
- NUL(U+0000)を含むUTF-8ファイルは自動判定対象外のため`--encoding utf-8`を指定します。
- `jafix fix`は元の文字コードで保存します。Shift_JIS再変換が一致しない場合はファイルを変更せず終了コード2を返します。

## 終了コード {#exit-codes}

| 終了コード | `jafix check` | `jafix fix` | `jafix rules` |
| --- | --- | --- | --- |
| 0 | 指摘なし | 成功 | 一覧を出力 |
| 1 | 指摘あり | - | - |
| 2 | 読み書き失敗・設定不正・Git差分失敗・引数誤り | 読み書き失敗・設定不正・Git差分失敗・引数誤り | パス不在・設定不正・JSON出力失敗・引数誤り |

- `jafix lang`は[言語判定](../concepts/language.md#lang-exit-codes)、`jafix hook`は[PostToolUse hook](../integrations/hooks.md#output)を参照。
- `check --baseline`は新規指摘のみで0/1を判定します。`check --write-baseline`は保存成功で0、ベースライン不正・I/O失敗で2。
- ファイルを渡した`jafix fix`の`--show-diff`・`--list`は標準出力へ書き込めなくても保存成功なら0。
- `ulimit -f`超過時は通常`SIGXFSZ`で終了し、`SIGXFSZ`無視環境では書き込み失敗として2を返します。

## JSON出力 {#json}

`jafix check --output-format json`は1行JSONオブジェクトを標準出力へ書きます。

```json
{
  "schema_version": 2,
  "checked_files": 1,
  "findings": [
    {
      "path": "notes.md",
      "line": 1,
      "column": 4,
      "rule_ids": ["typography.spacing"],
      "message": "日本語と英数字の間の空白を削除する",
      "fixable": true
    }
  ],
  "errors": []
}
```

- `rule_ids`: ルールID配列(まとめた指摘は`jafix rules`順、`message`は` / `区切り)
- `checked_files`: 確認したファイル数(`exclude`・非日本語スキップは除く)
- `errors`: 読込失敗等の一覧(`path`と`message`。ファイル非依存時は`path: null`)。失敗があっても残りファイルを処理し、終了コード2を返します
- `--diff` / `--staged`で対象0件なら`checked_files: 0`、終了コード0
- `--baseline`指定時は`findings`に新規指摘のみ入り、比較成功時のみ`baseline`に件数(`new`・`resolved`・`continuing`)を出力します。ルール単位で数えるため、同範囲の新規指摘をまとめると`new`が`findings`件数を上回ります

## `diff`の出力と終了コード {#meaning-diff-output}

テキスト出力は候補の種類に続き、改稿前を`- パス:行: 抜粋`、改稿後を`+ パス:行: 抜粋`で表示します(候補なしは出力なし)。行番号は1始まりの文先頭行、Gitモードのパスはリポジトリルート基準の相対パスです。

`jafix diff --output-format json`は`schema_version: 1`の1行JSONを出力します(`findings`は文の組 × 候補種別ごとに1件、該当なしは`[]`)。

```json
{
  "schema_version": 1,
  "findings": [
    {
      "category": "number",
      "before": { "path": "before.md", "line": 3, "excerpt": "上限は10件です。" },
      "after": { "path": "after.md", "line": 4, "excerpt": "上限は12件です。" }
    }
  ]
}
```

`category`は`number`(数値・単位・期限・数量)、`negation`(否定)、`condition`(条件)、`obligation`(義務・禁止)、`request`(依頼)のいずれかです。対応文が片側にない場合、その側は`null`です。

| 終了コード | 意味 |
| --- | --- |
| 0 | 比較成功(`--fail-on-change`未指定なら候補があっても0) |
| 1 | `--fail-on-change`指定かつ候補が1件以上 |
| 2 | 引数不正、入力読込失敗、Git差分取得失敗、標準出力書込失敗(理由は標準エラー) |

## `fix`の結果表示オプション {#fix-output}

ファイルを渡した`jafix fix`は成功時に無出力です。`--list`と`--show-diff`は排他です(標準入力時の挙動は[チェックと自動修正](../guides/usage.md#stdin-output))。

| オプション | 出力先 | 内容 |
| --- | --- | --- |
| `--list` | 標準出力 | 修正したファイルパス(1行1件) |
| `--show-diff` | 標準出力 | UTF-8のunified diff |
| `--summary` | 標準エラー | 修正済み・変更なしファイル数 |
| `--timing` | 標準エラー | ファイルごとの処理時間(秒) |
| `--dry-run` | - | 保存せずに処理(上4オプションと併用可) |

## JSON Schemaの取得 {#schemas}

各コマンドのJSON Schema(draft 2020-12)を1行で標準出力へ取得できます(他引数併用は終了コード2)。

```sh
jafix check --schema
jafix diff --schema
jafix rules --schema
jafix lang --schema
```
