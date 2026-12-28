# 出力形式と終了コード

文字コード、終了コード、JSON出力、`jafix fix`の表示オプション、JSON Schemaの取得方法をまとめます。

## 文字コード {#encoding}

ファイルごとに文字コードを自動判定します。UTF-8として読めない場合、Shift_JIS(CP932を含む)と推定し、再変換で元のバイト列を再現できるときだけ読み込みます。

- 自動判定できない場合は`--encoding utf-8`または`--encoding shift-jis`で明示指定できます(全引数に適用)。
- NUL(U+0000)を含むUTF-8ファイルは自動判定の対象外のため、`--encoding utf-8`を指定します。
- `jafix fix`は元の文字コードで保存します。Shift_JISで再変換が一致しない場合はファイルを変更せず終了コード2を返します。

## 終了コード {#exit-codes}

| 終了コード | `jafix check` | `jafix fix` | `jafix rules` |
| --- | --- | --- | --- |
| 0 | 指摘なし | 成功 | 一覧を出力 |
| 1 | 指摘が1件以上ある | - | - |
| 2 | 読み書き失敗・設定不正・Git差分取得失敗・引数誤り | 読み書き失敗・設定不正・Git差分取得失敗・引数誤り | パス不在・設定不正・JSON出力失敗・引数誤り |

- `jafix lang`の終了コードは[言語判定](../concepts/language.md#lang-exit-codes)、`jafix hook`は[PostToolUse hook](../integrations/hooks.md#output)を参照してください。
- `check --baseline`は新規の指摘だけで終了コード0と1を判定します。`check --write-baseline`は保存に成功すれば0を返します。ベースラインが不正か読み書きできない場合は2を返します。
- ファイルを渡した`jafix fix`の`--show-diff`・`--list`は標準出力に書き込めなくても保存に成功していれば終了コード0を返します。
- ファイルサイズ上限(`ulimit -f`)超過時は通常OSの`SIGXFSZ`で終了します。`SIGXFSZ`が無視されている環境では書き込み失敗として終了コード2を返します。

## JSON出力 {#json}

`jafix check --output-format json`は結果を1行のJSONオブジェクトで標準出力に書きます。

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

- `rule_ids`: ルールIDの配列(まとめた指摘では`jafix rules`順に並び、`message`は` / `区切り)。
- `checked_files`: 読み込んで確認したファイル数(`exclude`や非日本語スキップの入力は数えません)。
- `errors`: 読み込み失敗などの一覧(`path`と`message`。ファイルに紐付かない場合は`path`が`null`)。失敗があっても残りのファイルの結果を返し、終了コードは2になります。
- `--diff` / `--staged`で対象ファイルが0件だった場合は`checked_files`が0、終了コードは0です。
- `--baseline`を指定すると、`findings`には新規の指摘だけが入ります。比較に成功したときだけ`baseline`に件数を出力します。キーは`new`(新規)、`resolved`(解消)、`continuing`(継続)です。件数はルールごとに数えるため、同じ範囲の新規の指摘をまとめた場合は`new`が`findings`の要素数を上回ります。

## `diff`の出力と終了コード {#meaning-diff-output}

テキスト出力では、候補の種類に続けて、改稿前の行を`- パス:行: 抜粋`、改稿後の行を`+ パス:行: 抜粋`で表示します。候補がなければ何も表示しません。行番号は1から始まり、各文の先頭行を指します。Gitモードのパスはリポジトリのルートからの相対パスです。

`jafix diff --output-format json`は`schema_version`が1のJSONオブジェクトを1行で標準出力に書きます。`findings`には文の組と候補の種類ごとに1件が入ります。候補がなければ空配列です。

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

`category`は`number`(数値・単位・期限・数量)、`negation`(否定)、`condition`(条件)、`obligation`(義務・禁止)、`request`(依頼)のいずれかです。対応する文が片側にない場合、その側は`null`です。

| 終了コード | 意味 |
| --- | --- |
| 0 | 比較に成功した。`--fail-on-change`を指定していなければ候補があっても0 |
| 1 | `--fail-on-change`を指定し、候補が1件以上ある |
| 2 | 引数が不正、入力を読めない、Git差分を取得できない、標準出力に書き込めない |

比較に失敗した場合は標準エラーに理由を表示します。

## `fix`の結果表示オプション {#fix-output}

ファイルを渡した`jafix fix`は成功時に何も表示しません。確認したい内容に応じてオプションを付けます。

| オプション | 出力先 | 内容 |
| --- | --- | --- |
| `--list` | 標準出力 | 修正したファイルのパスを1行ずつ表示 |
| `--show-diff` | 標準出力 | 変更内容のunified diffをUTF-8で表示 |
| `--summary` | 標準エラー | 修正したファイル数と変更なしのファイル数 |
| `--timing` | 標準エラー | ファイルごとの処理時間(秒) |
| `--dry-run` | - | ファイルを保存せずに処理(上の4オプションと併用可) |

`--list`と`--show-diff`はどちらか一方のみ指定できます。標準入力での出力仕様は[チェックと自動修正](../guides/usage.md#stdin-output)を参照してください。

## JSON Schemaの取得 {#schemas}

各コマンドのJSON出力のJSON Schema(draft 2020-12)を1行で標準出力に取得できます(他の引数との併用は終了コード2)。

```sh
jafix check --schema
jafix diff --schema
jafix rules --schema
jafix lang --schema
```
