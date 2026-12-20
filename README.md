# jafix

jafixはtextlintの日本語向けルールをRustで実装した高速なLinterです。
バイナリ1つで文章をチェックし、直せる箇所は自動で修正できます。

## 導入

macOS (Apple Silicon)とLinux (x86_64、ARM64)では、Homebrewでインストールできます。

```sh
brew install mjun0812/tap/jafix
```

同じ環境でインストーラーを使う場合は、次を実行します。

```sh
curl -fsSL https://github.com/mjun0812/jafix/releases/latest/download/install.sh | sh
```

[GitHub Releases](https://github.com/mjun0812/jafix/releases)から環境に合うバイナリをダウンロードします。展開した `jafix` または `jafix.exe` を `PATH` の通ったディレクトリに置きます。

[mise](https://mise.jdx.dev/)でも配布バイナリをインストールできます。

```sh
mise use -g github:mjun0812/jafix
```

配布ファイルの選び方とソースからのビルド手順は[導入の詳細](https://mjunya.com/jafix/quick-start.html#install)にあります。

## 使い方

チェックするテキストファイルを指定します。

```sh
jafix check example.txt
jafix fix example.txt
```

`check` はファイルを書き換えず、ルールに当たった箇所を表示します。`fix` は修正ルールを適用してファイルに保存します。
どちらもMarkdownの構文に従って本文を判定し、コードブロックなどを対象から外します。

入力はUTF-8とShift_JIS (CP932を含む)に対応します。文字コードはファイルごとに自動で判定します。[文字コードを指定する方法](https://mjunya.com/jafix/cli.html#encoding)
Gitで追加・変更した行だけを校正するには `--diff` を指定します。ステージ済みの変更を確認するには `check --staged` を使います。

パイプで渡したテキストを校正するには、ファイルの代わりに `-` を指定します。`check` は指摘のパスを `<stdin>` として表示し、`fix` はファイルを書き換えずに修正後の本文を標準出力に書きます。[詳細](https://mjunya.com/jafix/cli.html#stdin)

```sh
echo "本文（補足）です。" | jafix check -
echo "本文（補足）です。" | jafix fix -
```

この例は、パイプへ文字をUTF-8で渡すシェルを前提にしています。[PowerShellでの渡し方](https://mjunya.com/jafix/cli.html#stdin)

組み込みのルールが今の設定で有効かどうかは、`jafix rules` で確かめられます。

```sh
jafix rules
```

1行に1ルールを、ルールID、`有効` か `無効`、属するpresetの名前の順にタブで区切って出力します。複数のpresetに属する場合は3つ目の欄をカンマで区切り、どのpresetにも属さなければ `-` を出力します。ファイルを渡すと、そのファイルに使うプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しません。

日本語以外の文章を含むファイルで、どの範囲を日本語と判定するかは `jafix lang` で確かめられます。

```sh
jafix lang example.md
```

段落・見出し・表ごとに本文の言語を `ja` (日本語)、`other` (日本語以外)、`unknown` (判定できない)のどれかに決め、連続する同じ言語の範囲を行の左の記号と背景色で示します。`--output-format json` を指定すると、ファイルごとの言語と範囲の行・バイト位置をJSONで出力します。この判定は `check` と `fix` の対象を変えません。[詳細](https://mjunya.com/jafix/cli.html#lang)

各コマンドの実行例と終了コードは `jafix <コマンド> --help` で表示できます。agentやスクリプトから使う場合は、`jafix --usage` でコマンド体系を、`jafix check --schema` でJSON出力の形をJSONで取得できます。[詳細](https://mjunya.com/jafix/cli.html#rules)

## 設定ファイル

[設定ファイルを作るページ](https://mjunya.com/jafix/config-builder)で校正のレベル、AI slop対策、個別のルールを選び、TOMLをコピーまたはダウンロードできます。
ルールの一覧は、有効・無効で絞り込めます。

共通設定は `~/.config/jafix/config.toml` に書きます。
環境変数 `XDG_CONFIG_HOME` を設定している場合の共通設定は `$XDG_CONFIG_HOME/jafix/config.toml` です。
プロジェクト設定は `.jafix.toml` に書きます。
同じルールを両方で指定した場合は、対象ファイル(標準入力ではカレントディレクトリ)に最も近い `.jafix.toml` の設定が優先されます。

校正のレベルは、文の長さと文体も確認する `standard` がおすすめです。
表記と書き間違いを中心に見る `light`、助詞の重複と冗長な表現も見る `strict` を選べます。
AI slop対策は、下書きの残り、チャット応答の定型句、誇張表現、箇条書きの装飾などを指摘する4ルールです。
どのレベルにも追加できます。

```toml
level = "standard"

[rules]
preset-anti-ai-slop = true
```

各設定ファイルでは、`level`、`[rules]`のpreset、分野またはルールIDの順に適用します。
共通設定を適用してからプロジェクト設定を適用するため、プロジェクト設定のレベルやpresetは共通設定の個別指定も上書きします。

`[rules]`では分野とルール名をドットでつなぎます。たとえば`typography = false`は分野全体を、`typography.brackets = false`は括弧のルールだけを無効にします。
文の長さの上限などはオプションで指定できます。

```toml
[rules]
sentence.length = { max = 120 }
typography.brackets = false
english.spelling.common = true
```

設定ファイルがなくても7ルールが有効です。
[初期設定のルール一覧](https://mjunya.com/jafix/configuration.html#defaults)

## hookへの登録

Claude CodeやCodexのPostToolUse hookに登録すると、jafixは `.md` ファイルの編集後に動きます。
編集で追加・変更した行を自動修正し、その行に残った指摘をagentに返します。

| 対象        | 設定ファイル    | matcher       | コマンド            |
| ----------- | --------------- | ------------- | ------------------- |
| Claude Code | `settings.json` | `Edit\|Write` | `jafix hook claude` |
| Codex       | `hooks.json`    | `apply_patch` | `jafix hook codex`  |

英語の文書や段落も編集するなら、コマンドに `--skip-non-japanese` を付けると、日本語以外と判定した本文を直さず、指摘もしません。[日本語以外の本文を飛ばす](https://mjunya.com/jafix/hooks.html#skip-non-japanese)

[登録用のJSONとhookの挙動](https://mjunya.com/jafix/hooks.html)

## MCP

`jafix mcp` を登録すると、agentが下書きの文章を直接チェックし、自動修正した本文を受け取れます。[MCPの登録手順](https://mjunya.com/jafix/quick-start.html#mcp)

## Agent Skill

Agent Skillを導入すると、Claude CodeやCodexが日本語の文書を編集した後に、今回追加・変更した行と新規ファイルをjafixで校正します。
hookを登録していない環境でも、agentが自動修正と手修正を使い分け、指摘が無くなるまで確かめます。

```sh
npx skills add mjun0812/jafix
```

手で導入する場合は、[`skills/jafix`](skills/jafix)ディレクトリを次の場所にコピーします。

| 対象        | 置き場所                 |
| ----------- | ------------------------ |
| Claude Code | `~/.claude/skills/jafix` |
| Codex       | `~/.agents/skills/jafix` |

skillは `jafix` コマンドを使うので、先にjafixを導入します。

## ドキュメントサイト

- [ドキュメントサイト](https://mjunya.com/jafix/) ([English](https://mjunya.com/jafix/en/))
- [ルール一覧](https://mjunya.com/jafix/rules.html) ([English](https://mjunya.com/jafix/en/rules.html))
- [ルールの例](https://mjunya.com/jafix/rule-examples) ([English](https://mjunya.com/jafix/en/rule-examples))
- [設定](https://mjunya.com/jafix/configuration.html)と[CLIリファレンス](https://mjunya.com/jafix/cli.html)
- [textlintとの速度の比較](https://mjunya.com/jafix/benchmark-vs-textlint.html)
- [ドキュメントサイトの開発と公開](https://mjunya.com/jafix/maintenance.html#documentation)
- [リリースの手順](https://mjunya.com/jafix/maintenance.html#release)

## ライセンス

[MIT License](LICENSE-MIT) と [Apache License 2.0](LICENSE-APACHE) のデュアルライセンスです。
依存ライブラリや辞書の出典とライセンスは [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) にあります。
