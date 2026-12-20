# クイックスタート

## インストール {#install}

### Homebrewでインストール {#homebrew}

macOS (Apple Silicon)とLinux (x86_64、ARM64)では、Homebrewで配布バイナリをインストールできます。
Homebrewは取得した配布ファイルのSHA-256を検証します。

```sh
brew install mjun0812/tap/jafix
```

新しいバージョンに更新するには、`brew update` のあとに `brew upgrade mjun0812/tap/jafix` を実行します。

### curlでインストール {#curl}

macOS (Apple Silicon)とLinux (x86_64、ARM64)では、インストーラーを使えます。

```sh
curl -fsSL https://github.com/mjun0812/jafix/releases/latest/download/install.sh | sh
```

インストーラーは `checksums.txt` のSHA-256で配布ファイルを検証し、`jafix` を `~/.local/bin` に置きます。配置先は `JAFIX_INSTALL_DIR` で指定できます。配置先が `PATH` に含まれていなければ追加してください。

### 配布バイナリを直接ダウンロード {#download}

[GitHub Releases](https://github.com/mjun0812/jafix/releases)から環境に合うファイルをダウンロードして展開します。

| 環境                  | 配布ファイル                            |
| --------------------- | --------------------------------------- |
| macOS (Apple Silicon) | `jafix-aarch64-apple-darwin.tar.gz`       |
| Linux (x86_64)        | `jafix-x86_64-unknown-linux-musl.tar.gz`  |
| Linux (ARM64)         | `jafix-aarch64-unknown-linux-musl.tar.gz` |
| Windows (x64)         | `jafix-x86_64-pc-windows-msvc.zip`        |

展開した `jafix` または `jafix.exe` を `PATH` の通ったディレクトリに置きます。

### miseでインストール {#mise}

[mise](https://mise.jdx.dev/)は環境に合う配布バイナリをGitHub Releasesから取得します。

```sh
mise use -g github:mjun0812/jafix
```

### ソースからビルド {#source}

リポジトリを取得して次を実行します。
初回のビルドでは `lindera.dev` から形態素解析用のIPADIC辞書を取得するため、ネットワーク接続が必要です。辞書はバイナリに含まれます。

```sh
git clone https://github.com/mjun0812/jafix.git
cd jafix
cargo install --path .
```

### インストールを確認する {#verify-install}

`jafix --version` を実行します。miseを有効にしていないシェルでは `mise exec -- jafix --version` を使えます。

```console
$ jafix --version
jafix 0.1.0
```

## 文章をチェックする {#check}

次の内容で `example.md` を作ります。

```markdown
# メモ

jafix は全角括弧（かっこ）を半角にします。
結果をを確認します。
```

`jafix check` は有効なルールを使って本文を調べ、該当箇所を1件1行で出力します。ファイルの内容はそのままです。
各行には `パス:行:列: [ルールID] 文面` の順で表示します。範囲が同じ指摘ルールの指摘は1行にまとめ、ルールIDと文面をそれぞれ `, ` と ` / ` でつなぎます。 [まとめ方](./rule-behavior.md#report-merge)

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

機械で結果を処理するには `jafix check --output-format json example.md` を使います。JSONにはチェックしたファイル数、指摘、処理中に発生したエラーが入ります。[JSONの形式](./cli.md#json)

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

形態素解析を使う日本語向けルールは日本語の可能性がある段落や見出しに適用します。英語向けルールを有効にしても、既定では日本語以外と判定した本文を飛ばします。英語の段落も校正するには [`--include-non-japanese`](./cli.md#include-non-japanese) を付けます。

## Gitの差分を校正する {#git-diff}

Gitリポジトリで `--diff` を指定すると、`HEAD` から追加または変更した行だけを校正します。本文を判定するときはファイル全体を読みます。

```sh
jafix check --diff
jafix fix --diff
```

`fix --diff` は作業ツリーを書き換えます。修正をコミットに含めるには `git add` を実行します。

ステージ済みの変更を確認するには、`check --staged` を使います。校正対象の本文はGitのインデックスから読みます。

```sh
jafix check --staged
```

どのコマンドもファイル名を渡すと、そのファイルだけを対象にします。未追跡のファイルを差分に含めるには `git add` を実行します。

## 標準入力のテキストを校正する {#stdin}

ファイル名の位置に `-` を指定し、本文をパイプで渡すと、ファイルに書く前でも校正できます。

```sh
echo "本文（補足）です。" | jafix check -
echo "本文（補足）です。" | jafix fix -
```

この例はbashやzshなど、パイプで文字をUTF-8として渡すシェルを前提にしています。PowerShellではバージョンや設定によってパイプやリダイレクトで文字が変換されるため、`jafix fix notes.md` のようにファイル名を渡します。

`check -` は指摘のパスを `<stdin>` として表示します。`fix -` は修正後の本文を標準出力に書き、ファイルは書き換えません。どちらも共通設定と、カレントディレクトリから探したプロジェクト設定を使います。ファイル名が `-` の場合は `./-` と指定します。 [標準入力の詳細](./cli.md#stdin)

## 下書きをMCPで校正する {#mcp}

MCPクライアントにstdioの起動コマンド `jafix mcp` を登録します。Claude CodeまたはCodexでは次のコマンドを使えます。

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

`check_text` と `fix_text` は `text` 引数にMarkdownの本文を受け取ります。`check_text` は指摘を返します。`fix_text` は自動修正後の本文と、その本文に残った指摘を返します。どちらもファイルを書き換えません。

サーバーは共通設定と、起動ディレクトリから探したプロジェクト設定を使います。別の場所から設定を探すには `jafix mcp --project-dir /path/to/repo` を起動コマンドにします。ファイルを入力とする設定の `exclude` と `report-exclude`、リンク先を調べる `markdown.links` はMCPの本文には適用しません。

## Agent Skillを導入する {#agent-skill}

Agent Skillを導入すると、Claude CodeやCodexが日本語の文書を編集した後に、今回追加・変更した行と新規ファイルをjafixで校正します。hookを登録していない環境でも、agentが自動修正と手修正を使い分け、指摘が無くなるまで確かめます。

```sh
npx skills add mjun0812/jafix
```

手で導入する場合は、リポジトリの[`skills/jafix`](https://github.com/mjun0812/jafix/tree/main/skills/jafix)ディレクトリを次の場所にコピーします。

| 対象        | 置き場所                 |
| ----------- | ------------------------ |
| Claude Code | `~/.claude/skills/jafix` |
| Codex       | `~/.agents/skills/jafix` |

skillは `jafix` コマンドを使うので、先にjafixをインストールします。

## jafixに使い方を聞く {#usage}

各コマンドの `--help` では、オプションの説明に続いて実行例と終了コードの意味を確認できます。

```sh
jafix check --help
```

`jafix rules` は、組み込みのルールが今の設定で有効かどうかを出力します。1行に1ルールを、タブで区切った3つの欄で出します。1つ目はルールID、2つ目は `有効` か `無効`、3つ目はそのルールを束ねるpresetの名前(どのpresetにも属さなければ `-`)です。ファイルを渡すと、そのファイルに使うプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しません。

```sh
jafix rules docs/guide.md
```

agentやスクリプトから使う場合は、`jafix --usage` でコマンド・引数・終了コード・実行例の一覧を、`jafix check --schema` と `jafix rules --schema` で `--output-format json` の出力のJSON Schemaを取得できます。出力の形は[リファレンス](./cli.md#usage)にあります。

## 次に読むページ {#next}

- [使うルールを設定する](./configuration.md)
- [Claude CodeやCodexのhookに登録する](./hooks.md)
- [ルールIDと内容を調べる](./rules.md)
