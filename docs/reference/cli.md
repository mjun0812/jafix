# CLIコマンド

jafixの全サブコマンドと主なオプションをまとめます。文字コード・終了コード・JSON出力形式は[出力形式と終了コード](./output.md)、Git差分・ベースライン・標準入力の使い方は[チェックと自動修正](../guides/usage.md)を参照してください。

## サブコマンド一覧 {#subcommands}

| コマンド | 役割 | 詳細 |
| --- | --- | --- |
| `jafix check` | ファイルを書き換えずに指摘を表示する | [`check`と`fix`](#check-fix) |
| `jafix fix` | 修正ルールを適用してファイルを保存する | [`check`と`fix`](#check-fix) |
| `jafix diff` | 改稿前後の本文から意味の変化の候補を表示する | [`diff`](#meaning-diff) |
| `jafix rules` | 現在の設定で有効なルールの一覧を表示する | [`rules`](#rules) |
| `jafix lang` | 本文の言語判定結果を表示する | [`lang`](#lang) |
| `jafix variants` | 表記揺れを集計し、選んだ表記の置き換えをprh辞書に出力する | [`variants`](#variants) |
| `jafix hook` | Claude Code / CodexのPostToolUse hookとして動く | [`hook`](#hook) |
| `jafix mcp` | stdioでMCPサーバーを起動する | [`mcp`](#mcp) |
| `jafix --usage` | コマンド体系をJSONで出力する | [`--usage`](#usage) |

## `check`と`fix` {#check-fix}

`jafix check`はファイルを書き換えずに、修正ルールに当たる箇所と指摘ルールの指摘を、ファイル内の位置の順に1件1行で出力します。
書式は `パス:行:列: [ルールID] 文面` です。列は文字単位で数え、先頭の列は1です。
範囲の始まりと終わりが同じ指摘ルールの指摘は1件にまとめて1行で出力します。ルールIDは`[ルールID, ルールID]`のように`, `でつなぎ、文面は同じ順に` / `でつなぎます。始まりだけが同じ指摘や、一部だけ重なる指摘は別の行です。修正ルールに当たる箇所も、指摘ルールの指摘とはまとめません。 [まとめ方](../concepts/behavior.md#report-merge)
`custom.pattern` の行では一致した文字列を `「」` で囲み、要素の `message` を続けます。

```console
$ jafix check t.md
t.md:1:1: [custom.pattern] 「照合」: AIが多用する語
t.md:1:3: [typography.spacing] 日本語と英数字の間の空白を削除する
t.md:2:1: [sentence.length] 1文が100文字を超えている (101文字)
t.md:4:8: [punctuation.period, markdown.colon] 文末が「。」で終わっていない / 述語の後のコロンでコードブロックを続けている
```

`jafix fix`は修正ルールを適用し、修正した内容を書き戻します。`check`と`fix`には複数ファイルを指定できます。[対応するソースファイル](#source-files)は`check`で校正し、`fix`では飛ばします。それ以外の拡張子と標準入力はMarkdownとして読みます。

### 主なオプション {#check-fix-options}

| オプション | 対象 | 内容 |
| --- | --- | --- |
| `--diff[=<RANGE>]` / `--diff[=<BASE>]` | `check` / `fix` | 値なしなら`HEAD`と作業ツリーを比較する。`check`はコミット範囲、`fix`は比較元コミットも指定できる([詳細](#git-diff-options)) |
| `--staged` | `check` | ステージ済みで追加・変更した行だけを対象にする([詳細](../guides/usage.md#git-diff)) |
| `--write-baseline <FILE>` | `check` | 現在の指摘をベースラインJSONに保存する([詳細](#baseline)) |
| `--baseline <FILE>` | `check` | 保存したベースラインと比較し、新規の指摘だけを表示する([詳細](#baseline)) |
| `--all-languages` | `check` / `fix` | 日本語以外の本文も校正対象に含める([詳細](../concepts/language.md#all-languages)) |
| `--encoding <utf-8\|shift-jis>` | `check` / `fix` | 文字コードを明示指定する([詳細](./output.md#encoding)) |
| `--output-format json` | `check` | 結果をJSONで出力する([詳細](./output.md#json)) |
| `--schema` | `check` | JSON出力のJSON Schemaを出力する([詳細](./output.md#schemas)) |
| `--dry-run` | `fix` | ファイルを書き換えずに処理する |
| `--list` / `--show-diff` / `--summary` / `--timing` | `fix` | 修正結果の表示オプション([詳細](./output.md#fix-output)) |

形態素解析を使う日本語向けルールは、段落や見出しの本文にある文字をもとに適用します。日本語の可能性がある箇所には、利用者が有効にしたルールを適用します。漢字だけの短文や日英の混在も対象です。英語向けルールと`expression.ai-vocabulary`に追加した利用者の辞書は設定に従って適用します。

### Git差分の比較元を指定する {#git-diff-options}

`--diff`に値を渡すときは`=`を付けます。`jafix check --diff README.md`は値なしの`--diff`とファイルパス`README.md`の組み合わせです。

```sh
# PRブランチの変更を共通祖先から校正する
jafix check --diff=origin/main...HEAD

# 2つのコミット先端を直接比べる
jafix check --diff=main..HEAD

# origin/mainから作業ツリーへの変更を直す
jafix fix --diff=origin/main
```

`check --diff=BASE..HEAD`は2つのコミットを直接比較し、`BASE`と`HEAD`にはブランチ名かコミットを指定できます。`check --diff=BASE...HEAD`は両コミットの共通祖先から比較先のコミットまでを比べます。PRの校正には`origin/main...HEAD`を使えます。作業ツリーがきれいでも、コミット済みの変更を確認できます。`BASE..HEAD`では両方の参照先、`BASE...HEAD`では両方の参照先と共通祖先をローカルで解決できる必要があります。

コミット範囲の`check`は比較先コミットのファイル全体を読み、Markdownなら文書全体の構造を使います。追加・変更した行から始まる指摘を比較先コミットの行番号で出します。`fix --diff=BASE`は`BASE`のコミットと作業ツリーを比べ、作業ツリーのファイル全体を読みます。追加・変更した行だけを直して作業ツリーに書き戻します。修正結果をコミットに含めるには`git add`を実行します。値なしの`--diff`は`HEAD`と作業ツリーを比べ、`check --staged`は`HEAD`とインデックスを比べます。設定ファイルとローカルリンクの解決には、どの方式でも作業ツリーを使います。

### ソースファイルの対応言語 {#source-files}

`check`は拡張子で対応言語を判別します。拡張子の大文字・小文字は区別しません。

| 言語 | 拡張子 | 校正する範囲 |
| --- | --- | --- |
| Rust | `.rs` | 行・ブロックコメント、ドキュメントコメント、通常文字列、raw文字列 |
| JavaScript / JSX | `.js`、`.mjs`、`.cjs`、`.jsx` | 行・ブロックコメント、JSDoc、引用符で囲んだ文字列、補間もタグもないテンプレートリテラル、JSXの子の文言と指定の属性値 |
| TypeScript / TSX | `.ts`、`.mts`、`.cts`、`.tsx` | JavaScriptと同じ。JSXの構文を読むのは`.tsx` |
| Python | `.py`、`.pyw` | `#`コメント、モジュール・クラス・関数のdocstring、通常文字列、raw文字列、三重引用符の文字列。バイト文字列、f文字列、t文字列は対象外 |
| Go | `.go` | 行・ブロックコメント、ドキュメントコメント、通常文字列、raw文字列。コンパイラーへの指示、importパス、構造体タグは対象外 |
| HTML | `.html`、`.htm` | HTMLコメント、要素のテキスト、指定の属性値。`script`と`style`の中身は対象外 |
| YAML | `.yaml`、`.yml` | `#`コメントと値の文字列。引用符の有無を問わず、ブロックスカラーも対象 |
| TOML | `.toml` | `#`コメントと値の文字列。基本文字列、リテラル文字列、複数行形式が対象 |

HTMLとJSXで対象にする属性は`alt`、`aria-description`、`aria-label`、`placeholder`、`title`です。HTMLの属性名は大文字・小文字を区別しません。JSXでは子の式や対象属性の式に含まれる静的文字列も校正します。JSとTSのプロパティ名や静的なモジュール指定、YAMLとTOMLのキーは対象外です。`import()`の第1引数が引用符で囲んだ文字列や補間のないテンプレートリテラルの場合も、モジュール指定として除外します。

コメントの記号、ブロックコメントの行頭の飾り、引用符を外し、各行を独立した本文として校正します。エスケープやHTMLの文字参照として認識した箇所で本文を区切ります。HTMLの`textarea`と`title`の中でコメント記号を含む文言は、要素のテキストとして扱います。コードの実行や文字列の補間は行いません。抽出した本文には、Markdownの記法を前提とするリンク先などのルールを除き、有効なルールを適用します。

通常は日本語以外と判定した断片を飛ばします。`--all-languages`を指定すると、コメントとPythonのdocstringは言語を問わず校正します。静的文字列と表示文言は、仮名か漢字を含む断片が対象です。

テキストとJSONの行・列は、コメント記号や引用符も含めた元のファイルでの位置です。行と列は1から始まり、列は文字単位で数えます。表示上の行番号はLF、CRLF、単独CRを改行として数えます。`--diff`と`--staged`の対象行の判定にはGitの行番号を使います。JSONの`fixable`はソースファイルでは常に`false`です。`fix`では対応するソースファイルを読み込まず、修正件数の集計にも含めません。

### ベースライン {#baseline}

`jafix check --write-baseline <FILE> <PATH>...`は通常の`check`で出る修正ルールと指摘ルールの指摘をJSONに保存します。指摘があっても保存に成功すれば終了コード0を返します。保存先が校正対象と同じファイルを指している場合や、読み込みや校正に失敗した場合は終了コード2を返し、保存先のファイルを更新しません。

`jafix check --baseline <FILE> <PATH>...`は新規の指摘だけを標準出力に書きます。新規が0件なら終了コード0、1件以上なら1、読み込みや校正に失敗した場合は2を返します。比較に成功すると新規・解消・継続の件数をテキスト形式では標準エラーに、JSON形式では[`baseline`フィールド](./output.md#json)に出力します。複数のルールの指摘をまとめて表示する場合も、比較と集計は指摘ごとに行います。

両オプションとも校正するファイルパスが必要です。同じファイルを複数回指定しても、校正は1回だけ行います。`--diff`、`--staged`、標準入力(`-`)とは併用できません。`--write-baseline`は`--baseline`や`--output-format`とも併用できません。

ベースラインファイルの`schema_version`は`1`です。`findings`は`path`、`rule_id`、`context_hash`を持つ項目の配列です。`path`はリンクを解決したパスで、作業ディレクトリ内では相対パスになります。指摘が始まる原文の行(文書先頭のBOMと行末の改行を除く)、LF、指摘の文面をUTF-8で順に連結し、SHA-256を小文字の16進数64桁で`context_hash`に記録します。原文の改行にはLF、CRLF、CRを使えます。同じ項目が複数あれば、その件数まで継続と判定します。未対応のバージョンや形式が不正なベースラインは終了コード2になります。[ベースラインの使い方](../guides/usage.md#baseline)

## `diff` {#meaning-diff}

`jafix diff <BEFORE> <AFTER>`は指定した2つのファイルの本文を比較します。`jafix diff --git [PATH]...`は`HEAD`と作業ツリーを比較します。入力はMarkdownとして読み、ファイルは書き換えません。

| オプション | 動作 |
| --- | --- |
| `--git` | `HEAD`と作業ツリーで差分のあるファイルを比較する。ファイルやディレクトリを渡すと対象を絞る |
| `--encoding <ENCODING>` | 入力の文字コードを`auto`、`utf-8`、`shift-jis`から指定する。既定値は`auto` |
| `--output-format <FORMAT>` | `text`または`json`で表示する。既定値は`text` |
| `--fail-on-change` | 候補が1件以上あれば終了コード1を返す |
| `--schema` | JSON出力のJSON Schemaを表示する。単独で指定する |

`--git`ではステージ済みと未ステージの編集を含む作業ツリーの内容を読みます。追加、削除、改名したファイルも対象です。パスを渡さなければリポジトリ全体が対象です。改名したファイルは、改名前後どちらのパスでも指定できます。未追跡のファイルを含めるには先に`git add`を実行します。バイナリとシンボリックリンクは対象外です。作業ツリーの文面を変更していない場合や、文面を変えずに改名しただけの場合は候補が出ません。

比較方法と使い方は[改稿前後の意味を確認する](../guides/usage.md#meaning-diff)、出力仕様は[`diff`の出力と終了コード](./output.md#meaning-diff-output)を参照してください。

## `rules` {#rules}

`jafix rules`は組み込みの全ルールを定義順で標準出力に書きます。無効なルールも一覧に含みます。1行に1ルールを表示し、各行はタブで区切った3つの欄からなります。

| 欄 | 内容 |
| --- | --- |
| 1つ目 | ルールID |
| 2つ目 | 共通設定とプロジェクト設定を当てた後に有効なら`有効`、無効なら`無効` |
| 3つ目 | そのルールの判定を1つ以上有効にするプリセット名の一覧。該当しなければ`-` |

```console
$ jafix rules
typography.brackets	有効	technical
typography.spacing	有効	-
sentence.length	無効	standard,technical
```

3つ目の欄には、現在の設定にかかわらず、そのルールを有効にするプリセット名をカンマで区切って表示します。[ルール一覧](../rules/index.md)の表では、初期状態の `-` は無効を表します。

引数にはファイルかディレクトリを1つ渡せます。ディレクトリならそのディレクトリから、ファイルならそのファイルのあるディレクトリからプロジェクト設定を探します。既定値はカレントディレクトリです。パスは設定を探す起点としてだけ使い、`exclude`と`report-exclude`によるファイルの除外は出力に反映しません。除外したファイルを渡しても、設定で有効なルールを`有効`と出します。

`--output-format json`を指定すると、同じ内容をJSONオブジェクト1件として1行で書きます。`presets`はpresetに属さないルールでは空の配列です。

```json
{
  "schema_version": 1,
  "rules": [
    { "id": "typography.brackets", "enabled": true, "presets": ["technical"] },
    { "id": "sentence.length", "enabled": false, "presets": ["standard", "technical"] }
  ]
}
```

設定ファイルが不正なときとパスが存在しないときは、`jafix: `で始まる理由を標準エラーに書き、標準出力には何も書かずに終了コード2を返します。`--output-format json`でも同じです。

## `lang` {#lang}

`jafix lang`はMarkdownの本文の言語を判定し、連続する同じ言語の範囲を表示します。`--output-format json`と`--schema`に対応します。判定規則と出力形式の詳細は[言語判定](../concepts/language.md#lang)を参照してください。

## `variants` {#variants}

`jafix variants <PATH>...`はMarkdownの表示上の本文から表記揺れの候補を探します。表記ごとの件数と各出現箇所を表示します。出現箇所の形式は`パス:行:列`です。元のファイルの行番号と列番号は1から始まります。行はLF、CRLF、CRで区切り、列は文字単位で数えます。入力ファイルは書き換えません。

ファイルは拡張子を問わず指定できます。ディレクトリでは`.md`、`.markdown`、`.txt`を再帰的に探します。拡張子の大文字・小文字は区別せず、名前がドットで始まる項目とシンボリックリンクは探索中に飛ばします。

| オプション | 動作 |
| --- | --- |
| `--encoding <ENCODING>` | 入力の文字コードを`auto`、`utf-8`、`shift-jis`から指定する。既定値は`auto` |
| `--prefer <表記>` | 辞書で採用する表記を指定し、一覧に代えてprh辞書のYAMLを標準出力に書く |
| `--replace <表記>` | 置き換える表記を指定する。繰り返し指定できる |

辞書を出力するときは`--prefer`と`--replace`を併用し、一覧の同じ候補に出た表記を指定します。候補の選び方と辞書の使い方は[表記揺れの候補から辞書を作る](../guides/custom-rules.md#variants)を参照してください。

| 終了コード | 意味 |
| --- | --- |
| 0 | 集計または辞書の出力に成功した。候補が0件の場合も含む |
| 2 | 引数や表記の選択が不正、または入力の読み込みや出力に失敗した |

## `hook` {#hook}

`jafix hook claude`と`jafix hook codex`はPostToolUseの入力JSONを標準入力から読み、編集で追加・変更した行を自動修正して残った指摘を標準エラーに返します。`--all-languages`を付けると日本語以外の本文も対象にします。登録手順と終了コードは[PostToolUse hook](../integrations/hooks.md)を参照してください。

## `mcp` {#mcp}

`jafix mcp`はstdioで起動し、`check_text`と`fix_text`を提供します。`--project-dir <DIR>`でプロジェクト設定を探すディレクトリを指定できます。登録手順とツール仕様は[MCPサーバー](../integrations/mcp.md)を参照してください。

## コマンド体系の出力(`--usage`) {#usage}

`jafix --help`と各サブコマンドの`--help`は、末尾に実行例を`例:`の見出しで出します。サブコマンドの`--help`は、終了コードの意味も`終了コード:`の見出しで出します。

`jafix --usage`はコマンド体系をJSONオブジェクト1件として1行で標準出力に書き、終了コード0を返します。agentやスクリプトがドキュメントを読まずに使えるコマンドと引数を調べるのに使います。サブコマンドやほかの引数と一緒に指定すると終了コード2を返します。JSONを標準出力に書き込めないときも、理由を標準エラーに書いて終了コード2を返します。

| キー | 内容 |
| --- | --- |
| `schema_version` | 出力形式のバージョン。今は1 |
| `name`・`version`・`about` | コマンドの名前、版、説明 |
| `args` | `jafix`そのものの引数 |
| `examples` | 実行例。各要素は`command`と`description`を持つ |
| `commands` | サブコマンド。各要素は`name`・`about`・`args`・`examples`、終了コードの`exit_codes` (`code`と`meaning`)を持つ |

`args`の各要素は次のキーを持ちます。`--help`と`--version`は含めません。

| キー | 内容 |
| --- | --- |
| `name` | 引数の名前 |
| `long` | `--`を付けたオプションの名前。位置引数では`null` |
| `positional` | 位置引数か |
| `takes_value` | 値を取るか |
| `multiple` | 複数の値を取れるか |
| `default` | 既定値。無ければ`null` |
| `possible_values` | 取りうる値。選択肢の無い引数と値を取らないフラグでは空の配列 |
| `help` | 説明。無ければ`null` |

`examples`には`--help`の`例:`、`exit_codes`には`終了コード:`と同じ内容が入ります。
