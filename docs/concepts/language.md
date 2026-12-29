# 言語判定

初期設定では非日本語の本文を校正対象から外します。英語段落も含めるには`--all-languages`、判定結果の確認には`jafix lang`を使います。

## 日本語以外の本文も校正する {#all-languages}

`check`・`fix`・`hook`はオプションを付けない限り`other`(非日本語)と判定した本文を修正・指摘しません。英語ルールを有効にしていても、英語本文の校正には`--all-languages`が必要です。

```console
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix -
See 日本語 and 英語 docs.
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix --all-languages -
See日本語and英語docs.
```

### 初期設定のスキップ規則 {#skip-rules}

判定は修正前の本文に対して行います(`--diff`は作業ツリー、`check --staged`はインデックス、標準入力は入力全体)。

- 文書全体が`other`なら入力ごとスキップ(`exclude`と同様に指摘・件数・集計・`--list`等に出ない)。
- 一部だけ`other`なら該当する段落・見出し・表の行を対象行から除外。
- `ja`・`unknown`のブロックと本文以外の行(コードブロック・空行)は対象のまま。

### hookで`--all-languages`を使う {#hooks-all-languages}

`jafix hook claude`と`jafix hook codex`も同じ規則で非日本語をスキップします(英語文書編集時に余計な出力を増やしません)。英語段落も対象にするには`--all-languages`を付けます。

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

`jafix lang`はMarkdown本文の言語判定結果を表示する診断コマンドです(`check`・`fix`の動作は変えません)。複数ファイル・`-`・`--encoding`に対応し、`--diff`・`--staged`は非対応です。

### 判定カテゴリと規則 {#lang-rules}

コードブロックやfront matterを除く段落・見出し・表を文字種から分類します。

| 言語 | 意味 |
| --- | --- |
| `ja` | 日本語 |
| `other` | 非日本語(英語、仮名を含まない中国語・韓国語など) |
| `unknown` | 文字種・前後ブロックから判定不能 |

文字だけで決まらないブロックは、同じ節の前後 → 直前の確定済みブロック → 本文全体の順で言語を引き継ぎます。

- **短い英字見出し**: ASCII英字のみで3語以下(数字・記号のみの語は除く)・文末記号なしの見出しは周囲を引き継ぎます。全角英字・アクセント文字のみなら短くても`other`。
- **仮名を含まない段落**: 英字語を3語以上含み、英字数が漢字数の2倍以上なら`other`(例: `See 日本語 and 英語 docs.`)、2語以下なら周囲を引き継ぎます。
- **引用と脚注の定義**: 本文の流れとは独立して判定します。本文全体はこれらを除いて判定し、`files[].language`には含めます。

### 表示形式とJSON出力 {#lang-output}

既定表示では連続する同言語範囲を行左端の色付き縦棒(`NO_COLOR`設定時は`J`・`O`・`?`)で示し、判定対象の段落・見出し・表に背景色を付けます。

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

`--output-format json`は全入力の結果を1行JSONとして出力します(`jafix lang --schema`でJSON Schemaを取得可能)。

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
| `files[].ranges` | 連続する同言語範囲(`start_line`・`end_line`は1始まり、`start_byte`・`end_byte`は0始まり半開区間) |
| `errors` | 読み込み失敗・引数誤り(`path`と`message`。入力非依存時は`path`が`null`) |

### 終了コード {#lang-exit-codes}

- **0**: 全入力の判定に成功(既定表示で読み手が先にパイプを閉じた場合を含む)
- **2**: 入力読み込み失敗、引数誤り、または標準出力への書き込み失敗
