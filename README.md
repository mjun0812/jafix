<h1 align="center">
  <img src="docs/public/icon.svg" width="112" alt=""><br>
  jafix
</h1>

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

配布ファイルの選び方とソースからのビルド手順は[導入の詳細](https://mjunya.com/jafix/getting-started/installation.html#install)にあります。

## 使い方

チェックするテキストファイルを指定します。

```sh
jafix check example.txt
jafix fix example.txt
```

`check` はファイルを書き換えず、ルールに当たった箇所を表示します。`fix` は修正ルールを適用してファイルに保存します。
Markdownでは本文を校正します。

入力はUTF-8とShift_JIS (CP932を含む)に対応します。文字コードはファイルごとに自動で判定します。[文字コードを指定する方法](https://mjunya.com/jafix/reference/output.html#encoding)
`jafix check --diff`を値なしで実行すると、`HEAD`と作業ツリーを比べ、追加・変更した行だけを校正します。ステージ済みの変更を確認するには`jafix check --staged`を使います。

パイプで渡したテキストを校正するには、ファイルの代わりに`-`を指定します。`check`は指摘のパスを`<stdin>`として表示し、`fix`はファイルを書き換えずに修正後の本文を標準出力に書きます。[詳細](https://mjunya.com/jafix/guides/usage.html#stdin)

```sh
echo "本文（補足）です。" | jafix check -
echo "本文（補足）です。" | jafix fix -
```

この例は、パイプへ文字をUTF-8で渡すシェルを前提にしています。[PowerShellでの渡し方](https://mjunya.com/jafix/guides/usage.html#stdin-encoding)

組み込みのルールが今の設定で有効かどうかは、`jafix rules` で確かめられます。

```sh
jafix rules
```

1行に1ルールを、ルールID、`有効` か `無効`、属するpresetの名前の順にタブで区切って出力します。複数のpresetに属する場合は3つ目の欄をカンマで区切り、どのpresetにも属さなければ `-` を出力します。ファイルを渡すと、そのファイルに使うプロジェクト設定で答えます。`exclude` と `report-exclude` によるファイルの除外は反映しません。

`check`、`fix`、`hook`は、既定では日本語以外と判定した本文を直さず、指摘もしません。英語向けルールを有効にしていても、英語の本文を校正するには[`--all-languages`](https://mjunya.com/jafix/concepts/language.html#all-languages)を付けます。

日本語以外の文章を含むファイルで、どの範囲を日本語と判定するかは `jafix lang` で確かめられます。

```sh
jafix lang example.md
```

段落・見出し・表ごとに本文の言語を`ja` (日本語)、`other` (日本語以外)、`unknown` (判定できない)のどれかに決め、連続する同じ言語の範囲を行の左の記号と背景色で示します。`--output-format json`を指定すると、ファイルごとの言語と範囲の行・バイト位置をJSONで出力します。[詳細](https://mjunya.com/jafix/concepts/language.html#lang)

各コマンドの実行例と終了コードは`jafix <コマンド> --help`で表示できます。agentやスクリプトから使う場合は、`jafix --usage`でコマンド体系を、`jafix check --schema`でJSON出力の形をJSONで取得できます。[詳細](https://mjunya.com/jafix/reference/cli.html#rules)

### 用途別のコマンド

- [表記揺れの集計と辞書出力](https://mjunya.com/jafix/guides/custom-rules.html#variants)。`jafix variants docs/`で表記ごとの件数と出現箇所を調べます。同じ候補から採用する表記と置き換える表記を`--prefer`と`--replace`で選ぶと、prh辞書を出力できます。
- [ベースライン](https://mjunya.com/jafix/guides/usage.html#baseline)。`jafix check --write-baseline baseline.json notes.md`で今ある指摘を保存し、`jafix check --baseline baseline.json notes.md`で新規の指摘だけを報告します。
- [改稿前後の意味の確認](https://mjunya.com/jafix/guides/usage.html#meaning-diff)。`jafix diff before.md after.md`で文書を比べ、数値や条件などが変わった箇所を見直します。
- [ソース内の日本語の校正](https://mjunya.com/jafix/guides/usage.html#source-prose)。`jafix check src/main.rs`のようにソースファイルを渡すと、コメントや静的文字列の指摘を元の行と列で確認できます。修正は手で行います。

## 設定ファイル

[設定ファイルを作るページ](https://mjunya.com/jafix/guides/config-builder)でプリセットと個別のルールを選び、TOMLをコピーまたはダウンロードできます。
ルールの一覧は、有効・無効で絞り込めます。

共通設定は `~/.config/jafix/config.toml` に書きます。
環境変数 `XDG_CONFIG_HOME` を設定している場合の共通設定は `$XDG_CONFIG_HOME/jafix/config.toml` です。
プロジェクト設定は `.jafix.toml` に書きます。
同じルールを両方で指定した場合は、対象ファイル(標準入力ではカレントディレクトリ)に最も近い `.jafix.toml` の設定が優先されます。

一般的な日本語の文章には`standard`、技術文書には`technical`を選びます。`technical`には`standard`の判定も含まれます。下書きの残りや定型句、誇張表現なども調べるには`anti-ai-slop`を追加します。[`readability`](https://mjunya.com/jafix/reference/rule-options#readability)は修飾の長さや段落の書き出しなどを調べます。

```toml
presets = ["technical", "anti-ai-slop"]
```

共通設定の後にプロジェクト設定を適用します。各ファイルでは`presets`を左から順に適用し、最後に`[rules]`を適用します。

`[rules]`では分野とルール名をドットでつなぎます。たとえば`typography = false`は分野全体を、`typography.brackets = false`は括弧のルールだけを無効にします。
文の長さの上限などはオプションで指定できます。

```toml
[rules]
sentence.length = { max = 120 }
typography.brackets = false
english.spelling.common = true
```

設定ファイルがなくても7ルールが有効です。
[初期設定のルール一覧](https://mjunya.com/jafix/guides/configuration.html#defaults)

## hookへの登録

agentにhookを登録すると、jafixは`.md`ファイルの編集後に動きます。
編集で追加・変更した行を自動修正し、その行に残った指摘をagentに返します。

| 対象        | 設定ファイル    | matcher       | コマンド            |
| ----------- | --------------- | ------------- | ------------------- |
| Claude Code | `settings.json` | `Edit\|Write` | `jafix hook claude` |
| Codex       | `hooks.json`    | `apply_patch` | `jafix hook codex`  |
| OpenCode v2 | サーバー側のplugin | `execute.after` | `jafix hook opencode` |
| Antigravity | `hooks.json` | `edit_file\|write_file` | `jafix hook antigravity` |

[登録用のJSONとhookの挙動](https://mjunya.com/jafix/integrations/hooks.html)

## MCP

`jafix mcp`を登録すると、agentが下書きの文章を直接チェックし、自動修正した本文を受け取れます。[MCPの登録手順](https://mjunya.com/jafix/integrations/mcp.html)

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
- [ルール一覧](https://mjunya.com/jafix/rules/) ([English](https://mjunya.com/jafix/en/rules/))
- [ルールの例](https://mjunya.com/jafix/rules/examples) ([English](https://mjunya.com/jafix/en/rules/examples))
- [設定](https://mjunya.com/jafix/guides/configuration.html)と[CLIコマンド](https://mjunya.com/jafix/reference/cli.html)
- [textlintとの速度の比較](https://mjunya.com/jafix/internals/benchmark.html)
- [ドキュメントサイトの開発と公開](https://mjunya.com/jafix/internals/maintenance.html#documentation)
- [リリースの手順](https://mjunya.com/jafix/internals/maintenance.html#release)

## ライセンス

[MIT License](LICENSE-MIT) と [Apache License 2.0](LICENSE-APACHE) のデュアルライセンスです。
依存ライブラリや辞書の出典とライセンスは [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) にあります。
