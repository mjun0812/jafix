# 言語判定

jafixは初期設定のままでは日本語以外の本文を校正の対象から外します。英語の段落も含めて校正するには`--all-languages`を使い、判定結果の確認には`jafix lang`を使います。

## 日本語以外の本文も校正する {#all-languages}

`check`・`fix`・`hook`はオプションを付けない限り日本語以外(`other`)と判定した本文を直さず、指摘もしません。英語向けルールを有効にしていても、英語の本文を校正するには`--all-languages`を付けます。

```console
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix -
See 日本語 and 英語 docs.
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix --all-languages -
See日本語and英語docs.
```

### 初期設定のスキップ規則 {#skip-rules}

判定は修正前の本文に対して行います(`--diff`は作業ツリー、`check --staged`はインデックス、標準入力は入力全体)。

- 文書全体が`other`なら、その入力を丸ごと飛ばします(`exclude`と同じく指摘・件数・集計・`--list`等に出ません)。
- 一部だけ`other`の場合、その段落・見出し・表の行を対象行から外します。
- `ja`と`unknown`のブロック、および本文以外の行(コードブロック・空行)は対象のままです。

### hookで`--all-languages`を使う {#hooks-all-languages}

`jafix hook claude`と`jafix hook codex`も同じ規則で非日本語の本文を飛ばします。飛ばしたファイルや行には何も出力しないため、英語の文書を編集してもagentへの出力は増えません。

英語の段落もhookで校正するには、`jafix hook codex --all-languages`または次のように`--all-languages`を付けます。

```json filename=".claude/settings.json"
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude --all-languages" }]
      }
    ]
  }
}
```

## `jafix lang`で判定結果を確認する {#lang}

`jafix lang`はMarkdownの本文の言語を判定して範囲を表示する診断コマンドです(`check`や`fix`の動作自体は変えません)。複数ファイル・`-`(標準入力)・`--encoding`に対応し、`--diff`と`--staged`は使えません。

### 判定カテゴリと規則 {#lang-rules}

コードブロックやfront matterを除く段落・見出し・表ごとに、文字の種類から次の3つに分類します。

| 言語 | 意味 |
| --- | --- |
| `ja` | 日本語 |
| `other` | 日本語以外(英語のほか、仮名を含まない中国語・韓国語など) |
| `unknown` | 文字の種類からも前後のブロックからも決められない |

文字だけで決まらないブロックは、同じ節の前後、なければ直前の確定済みブロック、それもなければ本文全体の言語を引き継ぎます。

- **短い英字見出し**: ASCII英字のみで3語以下(数字・記号のみの語は除く)・文末記号なしの見出しは周囲を引き継ぎます。全角英字やアクセント文字のみなら短くても`other`です。
- **仮名を含まない段落**: 英字の語が3語以上あり、英字の数が漢字の2倍以上なら`other`(例: `See 日本語 and 英語 docs.`)、2語以下なら周囲を引き継ぎます。
- **引用と脚注の定義**: 本文の流れとは別に判定します。本文全体はこれらを除いて判定し、`files[].language`には含めます。

### 表示形式とJSON出力 {#lang-output}

既定の表示では、連続する同じ言語の範囲を行の左端の色付き縦棒で示します(`NO_COLOR`に空でない値を設定すると`J`・`O`・`?`を表示)。判定した段落・見出し・表の行には背景色を付けます。

```console
$ NO_COLOR=1 jafix lang mixed.md
mixed.md (ja)  [J:ja O:other ?:unknown]
 1 |O # Overview
 2 |O
 3 |O This is English.
 4 |
 5 |J ## 日本語
 6 |J
 7 |J 日本語の本文です。
```

`--output-format json`を指定すると全入力の結果を1行のJSONとして出力します(`jafix lang --schema`でJSON Schemaを取得できます)。

```json
{
  "schema_version": 1,
  "files": [
    {
      "path": "mixed.md",
      "language": "ja",
      "ranges": [
        { "language": "other", "start_line": 1, "end_line": 3, "start_byte": 0, "end_byte": 28 },
        { "language": "ja", "start_line": 5, "end_line": 7, "start_byte": 30, "end_byte": 71 }
      ]
    }
  ],
  "errors": []
}
```

| キー | 内容 |
| --- | --- |
| `files[].path` | 入力パス(標準入力は`<stdin>`) |
| `files[].language` | 文書全体の言語 |
| `files[].ranges` | 連続する同じ言語の範囲(`start_line`・`end_line`は1始まり、`start_byte`・`end_byte`は0始まりの半開区間) |
| `errors` | 読み込み失敗や引数誤り(`path`と`message`。入力に紐付かない場合は`path`が`null`) |

### 終了コード {#lang-exit-codes}

- **0**: すべての入力を判定できた(既定表示で読み手が先にパイプを閉じた場合も含む)。
- **2**: 読み込めない入力がある、引数が誤っている、または標準出力に書き込めない。
