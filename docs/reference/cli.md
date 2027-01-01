# CLIコマンド

文字コード・終了コード・JSON出力は[出力形式と終了コード](./output.md)、Git差分・ベースライン・標準入力の使い方は[チェックと自動修正](../guides/usage.md)にあります。

## サブコマンド一覧 {#subcommands}

| コマンド | 役割 | 詳細 |
| --- | --- | --- |
| `jafix check` | ファイルを変更せず指摘を表示 | [`check`と`fix`](#check-fix) |
| `jafix fix` | 修正ルールを適用して上書き保存 | [`check`と`fix`](#check-fix) |
| `jafix diff` | 改稿前後の本文から意味の変化候補を表示 | [`diff`](#meaning-diff) |
| `jafix rules` | 現在の設定で有効なルール一覧を表示 | [`rules`](#rules) |
| `jafix lang` | 本文の言語判定結果を表示 | [`lang`](#lang) |
| `jafix variants` | 表記揺れを集計しprh辞書を出力 | [`variants`](#variants) |
| `jafix hook` | Claude Code、Codex、OpenCode、Antigravityの編集を校正 | [`hook`](#hook) |
| `jafix mcp` | stdio MCPサーバーを起動 | [`mcp`](#mcp) |
| `jafix --usage` | コマンド体系をJSONで出力 | [`--usage`](#usage) |

## `check`と`fix` {#check-fix}

`jafix check`は修正・指摘の両ルールの一致を位置順に`パス:行:列: [ルールID] 文面`で出力します(列は1始まりの文字単位)。開始・終了位置が同じ指摘ルールの指摘は1行にまとめます([まとめ方](../concepts/behavior.md#report-merge))。`custom.pattern`は一致文字列を`「」`で囲んで`message`を続けます。

絶対パスで指定したファイルが実行場所の配下にある場合、`check`はテキストとJSONの両方で相対パスを表示します。相対パスでの指定はそのまま表示し、`--diff`と`--staged`ではGitのルートを基準にします。

```console
$ jafix check t.md
t.md:1:1: [custom.pattern] 「照合」: AIが多用する語
t.md:1:3: [typography.spacing] 日本語と英数字の間の空白を削除する
t.md:2:1: [sentence.length] 1文が100文字を超えている (101文字)
t.md:4:8: [punctuation.period, markdown.colon] 文末が「。」で終わっていない / 述語の後のコロンでコードブロックを続けている
```

`jafix fix`は修正ルールを適用して書き戻します。複数ファイル指定に対応し、[対応ソースファイル](#source-files)は`check`で校正、`fix`でスキップします。その他の拡張子と標準入力はMarkdownとして読み込みます。

### 主なオプション {#check-fix-options}

| オプション | 対象 | 内容 |
| --- | --- | --- |
| `--diff[=<RANGE>]` / `--diff[=<BASE>]` | `check` / `fix` | 値なしなら`HEAD`と作業ツリーを比較。`check`はコミット範囲、`fix`は比較元コミットを指定可([詳細](#git-diff-options)) |
| `--staged` | `check` | ステージ済みの追加・変更した行のみ対象([詳細](../guides/usage.md#git-diff)) |
| `--write-baseline <FILE>` | `check` | 現在の指摘をベースラインJSONへ保存([詳細](#baseline)) |
| `--baseline <FILE>` | `check` | ベースラインと比較し新規指摘のみ出力([詳細](#baseline)) |
| `--all-languages` | `check` / `fix` | 非日本語本文も対象に含める([詳細](../concepts/language.md#all-languages)) |
| `--encoding <utf-8\|shift-jis>` | `check` / `fix` | 文字コードを明示指定([詳細](./output.md#encoding)) |
| `--output-format json` | `check` | JSON形式で出力([詳細](./output.md#json)) |
| `--schema` | `check` | JSON出力のJSON Schemaを出力([詳細](./output.md#schemas)) |
| `--dry-run` | `fix` | ファイルを書き換えずに処理 |
| `--list` / `--show-diff` / `--summary` / `--timing` | `fix` | 修正結果の表示オプション([詳細](./output.md#fix-output)) |

形態素解析を使う日本語ルールは漢字だけの短文や日英混在を含め日本語の可能性がある本文に適用します。英語ルールと`expression.ai-vocabulary`の利用者辞書は設定に従って適用します。

### Git差分の比較元を指定する {#git-diff-options}

`--diff`に値を渡すときは`=`で繋ぎます(`jafix check --diff README.md`は値なしの`--diff`とパス指定)。

```sh
jafix check --diff=origin/main...HEAD # 共通祖先からHEADまで
jafix check --diff=main..HEAD          # 2コミット先端を直接比較
jafix fix --diff=origin/main           # origin/mainと作業ツリーを比較して修正
```

比較対象・読み込み元・行番号・設定解決の詳細は[Gitの差分を校正する](../guides/usage.md#git-diff)にあります。

### ソースファイルの対応言語 {#source-files}

拡張子で判別します(大文字・小文字区別なし)。

| 言語 | 拡張子 | 校正対象 |
| --- | --- | --- |
| Rust | `.rs` | 行・ブロックコメント、ドキュメントコメント、通常・raw文字列 |
| JavaScript / JSX | `.js`、`.mjs`、`.cjs`、`.jsx` | 行・ブロックコメント、JSDoc、引用符文字列、補間・タグなしテンプレートリテラル、JSXの子文言と対象属性値 |
| TypeScript / TSX | `.ts`、`.mts`、`.cts`、`.tsx` | JavaScriptと同じ(JSX構文は`.tsx`のみ) |
| Python | `.py`、`.pyw` | `#`コメント、docstring、通常・raw・三重引用符文字列(バイト・f・t文字列は対象外) |
| Go | `.go` | 行・ブロックコメント、ドキュメントコメント、通常・raw文字列(コンパイラー指示・importパス・構造体タグは対象外) |
| HTML | `.html`、`.htm` | HTMLコメント、要素テキスト、対象属性値(`script`・`style`中身は対象外) |
| YAML | `.yaml`、`.yml` | `#`コメントと値の文字列(ブロックスカラー含む) |
| TOML | `.toml` | `#`コメントと値の文字列(基本・リテラル・複数行) |

- **HTML/JSX対象属性**: `alt`、`aria-description`、`aria-label`、`placeholder`、`title`(HTMLは大文字・小文字区別なし)。JSXでは子の式や対象属性式内の静的文字列も対象。
- **除外**: JS/TSのプロパティ名・静的モジュール指定(静的文字列の`import()`第1引数を含む)、YAML/TOMLのキー、Markdown記法依存ルール(リンク先等)。
- **抽出**: コメント記号・行頭飾り・引用符を外し各行を独立した本文として扱い、エスケープ・HTML文字参照で区切ります。HTMLの`textarea`・`title`内のコメント記号はテキスト扱いです。コード実行・補間はしません。
- **言語判定**: 非日本語断片をスキップします。`--all-languages`指定時、コメント・docstringは言語不問で校正し、静的文字列・表示文言も仮名か漢字を含む断片を対象にします。
- **位置・出力**: 元のソース位置を1始まり(列: 文字単位、改行: LF/CRLF/CR)で報告します。`--diff`・`--staged`の対象行判定にはGitの行番号を使います。JSONの`fixable`は常に`false`、`fix`はソースファイルを読み込まず集計にも含めません。

### ベースライン {#baseline}

- `jafix check --write-baseline <FILE> <PATH>...`: 通常の`check`の指摘をJSONへ保存し、指摘があっても保存成功で終了コード0。保存先が校正対象と同一、または読み書き・校正失敗時は終了コード2で保存先を更新しません。
- `jafix check --baseline <FILE> <PATH>...`: 新規指摘のみ標準出力へ出力(新規0件で0、1件以上で1、失敗で2)。新規・解消・継続件数をテキスト時は標準エラー、JSON時は[`baseline`フィールド](./output.md#json)へ出力します。同範囲指摘のまとめ表示時も比較・集計は指摘単位です。
- **制約**: ファイルパス必須(重複指定でも校正は1回)。`--diff`・`--staged`・`-`と併用不可。`--write-baseline`は`--baseline`・`--output-format`とも併用不可。
- **形式**: `schema_version: 1`、`findings`は`path`(symlink解決済み、作業ディレクトリ内は相対パス)・`rule_id`・`context_hash`の配列。`context_hash`は「指摘開始行の原文(先頭BOMと行末改行を除く) + LF + 指摘文面」のUTF-8に対する小文字64桁SHA-256(改行はLF/CRLF/CR対応)。同一項目が複数あればその件数まで継続扱いです。未対応バージョン・形式不正は終了コード2([使い方](../guides/usage.md#baseline))。

## `diff` {#meaning-diff}

`jafix diff <BEFORE> <AFTER>`は2ファイルの本文、`jafix diff --git [PATH]...`は`HEAD`と作業ツリーを比較します(Markdown入力、ファイル非変更)。

| オプション | 動作 |
| --- | --- |
| `--git` | `HEAD`と作業ツリーの差分ファイルを比較(パス指定で絞り込み可) |
| `--encoding <ENCODING>` | `auto` / `utf-8` / `shift-jis`(既定`auto`) |
| `--output-format <FORMAT>` | `text` / `json`(既定`text`) |
| `--fail-on-change` | 候補が1件以上あれば終了コード1 |
| `--schema` | JSON Schemaを出力(単独指定) |

`--git`はステージ済み・未ステージ双方を読み、追加・削除・改名ファイルも対象にします(改名ファイルは前後どちらのパスでも指定可、未追跡ファイルは先に`git add`が必要)。バイナリとsymlinkは対象外で、文面未変更や文面変更なしの改名では候補が出ません。詳細は[改稿前後の意味を確認する](../guides/usage.md#meaning-diff)・[`diff`の出力と終了コード](./output.md#meaning-diff-output)にあります。

## `rules` {#rules}

組み込み全ルールを定義順でタブ区切り3欄出力します(無効ルール含む)。

| 欄 | 内容 |
| --- | --- |
| 1 | ルールID |
| 2 | 設定適用後の状態(`有効` / `無効`) |
| 3 | そのルールの判定を1つ以上有効にするプリセット名(カンマ区切り、該当なしは`-`) |

```console
$ jafix rules
typography.brackets	有効	technical
typography.spacing	有効	-
sentence.length	無効	standard,technical
```

引数にファイルかディレクトリを1つ渡すと、そこからプロジェクト設定を探します(既定はカレントディレクトリ)。`exclude`・`report-exclude`は出力に反映しません。

`--output-format json`は1行JSONで出力します(`presets`は該当なしなら空配列)。

```json
{
  "schema_version": 1,
  "rules": [
    { "id": "typography.brackets", "enabled": true, "presets": ["technical"] },
    { "id": "sentence.length", "enabled": false, "presets": ["standard", "technical"] }
  ]
}
```

設定不正・パス不在時は`jafix: `始まりの理由を標準エラーへ出力し、終了コード2を返します(`--output-format json`時も同様)。

## `lang` {#lang}

Markdown本文の言語判定結果と範囲を表示します(`--output-format json`・`--schema`対応)。詳細は[言語判定](../concepts/language.md#lang)にあります。

## `variants` {#variants}

`jafix variants <PATH>...`はMarkdown表示本文から表記揺れ候補を集計し、表記ごとの件数と出現箇所(`パス:行:列`、1始まり、列は文字単位、改行はLF/CRLF/CR)を出力します(ファイル非変更)。ファイルは拡張子不問、ディレクトリでは`.md`・`.markdown`・`.txt`(大文字・小文字区別なし)を再帰探索し、ドット始まりとsymlinkをスキップします。

| オプション | 動作 |
| --- | --- |
| `--encoding <ENCODING>` | `auto` / `utf-8` / `shift-jis`(既定`auto`) |
| `--prefer <表記>` | 採用表記を指定し、一覧の代わりにprh辞書のYAMLを標準出力へ出力 |
| `--replace <表記>` | 置き換える表記を指定(複数指定可) |

辞書出力時は`--prefer`と`--replace`を併用し、同一候補内の表記を指定します([使い方](../guides/custom-rules.md#variants))。

| 終了コード | 意味 |
| --- | --- |
| 0 | 成功(候補0件を含む) |
| 2 | 引数・表記選択不正、または入出力失敗 |

## `hook` {#hook}

`jafix hook <agent>`に`claude`、`codex`、`opencode`、`antigravity`のいずれかを指定します。`--all-languages`で非日本語も対象にし、`--exclude-dir 名前`で指定した名前のフォルダーを対象から外せます。入力と出力は[agentのhook](../integrations/hooks.md)を参照してください。

## `mcp` {#mcp}

`jafix mcp`はstdioで`check_text`・`fix_text`を提供します(`--project-dir <DIR>`で設定探索起点を指定)。詳細は[MCPサーバー](../integrations/mcp.md)にあります。

## コマンド体系の出力(`--usage`) {#usage}

`--help`末尾には`例:`(サブコマンドでは`終了コード:`も)を出力します。

`jafix --usage`はコマンド体系を1行JSONで標準出力へ出力し終了コード0を返します(agent・スクリプトによる引数調査向け)。他引数との併用や出力失敗時は終了コード2です。

| キー | 内容 |
| --- | --- |
| `schema_version` | 出力形式バージョン(現在は`1`) |
| `name`・`version`・`about` | コマンド名・バージョン・説明 |
| `args` | `jafix`自体の引数(`--help`・`--version`を除く) |
| `examples` | 実行例(`command`・`description`、`--help`の`例:`と同内容) |
| `commands` | サブコマンド(`name`・`about`・`args`・`examples`・`exit_codes`[`code`, `meaning`]) |

`args`各要素のキー: `name`、`long`(位置引数は`null`)、`positional`、`takes_value`、`multiple`、`default`(なければ`null`)、`possible_values`(選択肢なしは`[]`)、`help`(なければ`null`)。
