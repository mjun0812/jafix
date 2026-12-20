# コントリビューションガイド

jafixへの報告と変更の提案を歓迎します。

## Issue

バグの報告と機能の提案は、[Issue](https://github.com/mjun0812/jafix/issues/new/choose)のテンプレートから作成します。

### バグの報告

同じ現象を再現できる最小の例を用意します。報告には次の情報を含めます。

- `jafix --version` の出力とOS
- 入力したファイルの内容と、再現に必要な設定
- 実行したコマンドと操作の順序
- 期待した動作と実際の出力

hookで起きる場合は、Claude CodeかCodexのどちらを使ったかと、どの編集で起きたかを書きます。ルールの指摘に関する報告には、出力にあるルールIDも含めます。

### 機能の提案

困っている場面と、提案する機能を使ったときの入力と出力を書きます。組み込みのルールの追加や変更では、対象になる例と対象に含めない例を示します。textlintとの挙動の一致が必要なら、ルール名と設定も添えます。

### 脆弱性の報告

脆弱性は [SECURITY.md](SECURITY.md) の手順に従い、GitHubの非公開報告から知らせてください。

## 開発環境

ツールの版は `mise.toml` で固定しています。[mise](https://mise.jdx.dev/)を入れてから、リポジトリのルートで次のコマンドを実行します。

```sh
mise install
prek install
cargo build --locked
```

`prek install` が登録するpre-commit hookは、ステージしたRustファイルがあればformatとlintを確認します。`tests/` 以外のMarkdownをステージすると、`cargo run --quiet --locked -- check --staged` で対象行を校正します。

最初のビルドでは、形態素解析用のIPADIC辞書を取得するため、ネットワーク接続が必要です。実装したCLIを試すときは `cargo run --locked --` にjafixの引数を続けます。

## 変更を確かめる

文書やコードに使う言葉は[CONTEXT.md](CONTEXT.md)に揃えます。`Avoid`にある表記は、対応する用語に置き換えます。設定、コマンドの入出力、ルールの仕様は[設定](docs/guides/configuration.md)、[CLIコマンド](docs/reference/cli.md)、[ルール一覧](docs/rules/index.md)で確認できます。採用済みの設計を変える場合は、関連する[ADR](docs/adr/)を追加または更新します。

### 実装とテストの場所

| 変更する箇所 | 主な実装 | 統合テストの対象 |
| --- | --- | --- |
| CLIの引数、出力、終了コード、help | `src/main.rs`、`src/usage.rs`、`src/diagnostics.rs` | `cli`、`self_describe` |
| ファイルの文字コードと標準入力 | `src/text_file.rs`、`src/main.rs` | `cli`、`stdin` |
| 設定の読み込み、既定値、preset、filter | `src/config.rs`、`src/rules/builtin.rs`、`src/filter.rs` | `config` |
| 本文の範囲と文の区切り | `src/prose.rs`、`src/prose/`、`src/sentence.rs` | `markdown_compatibility` |
| 組み込みのルールと修正の適用 | `src/rules.rs`、`src/rules/`、`src/apply.rs` | `builtin_cases`、`rule_overlaps`、該当するルール群のテスト |
| Gitの差分、hookの入力、対象行 | `src/git_diff.rs`、`src/hook/`、`src/apply.rs` | `git_diff`、`hook_claude`、`hook_codex` |
| MCPでのチェックと修正 | `src/mcp.rs` | `mcp` |

配布するAgent Skillの編集先は `skills/jafix/` です。テストは `tests/agent_skill.rs` にあります。

### 実装で守ること

- `check`、`fix`、hook、MCPに共通する本文の解析とルールの判定は `src/prose.rs` と `src/rules.rs` を使います。呼び出し側では入力と出力を扱い、Gitの差分とhookでは対象行も求めます。
- 判定と修正には、元の文書上のUTF-8バイト範囲を使います。表示用の行と列は `LineIndex` で求めます。列は文字単位で1から数えます。解析を変えたら、指摘の位置と修正後の本文の両方を確かめます。 [ADR-0021](docs/adr/0021-extract-prose-with-a-markdown-parser.md)
- 設定は組み込みの既定値、共通設定、プロジェクト設定の順に適用します。各ファイルでは`presets`を左から順に適用し、最後に`[rules]`を適用します。
- filterは文書全体を見て、指摘と修正の両方から範囲を外します。修正の重なりは、その除外を済ませてから解決します。 [ADR-0015](docs/adr/0015-filters-drop-findings-and-fix-rule-locations.md) · [ADR-0013](docs/adr/0013-keep-the-earlier-rule-for-overlapping-fix-rules.md)
- CLIの引数や終了コードを変えたら、`--help` と `--usage` の説明を確認します。JSON出力を変えたら、対応する `check --schema` または `rules --schema` も確かめます。

### Rustの変更

バグを直すときは、まず実際のCLIで失敗する入力を用意し、再現できる場合は統合テストにします。回帰テストでは、変更が影響する終了コード、出力、保存後の本文を期待値と比べます。

統合テストは `tests/common/mod.rs` の `Sandbox` でjafixを実行します。`HOME` と `XDG_CONFIG_HOME`、Windowsでは `USERPROFILE` も一時ディレクトリへ向けるため、手元の共通設定と切り離して検証できます。

変更した箇所に対応するテストを先に実行します。たとえば、CLIのテストだけを実行するには `cargo test --locked --test cli` を使います。PRを作る前に、次のコマンドをすべて通してください。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --no-fail-fast
```

CIはLinux・macOS・Windowsでテストを実行し、Linuxでformatとlintを確認します。`rule_overlaps` のテストは結果がOSで変わらず、実行に時間がかかるので、Linuxだけで実行します。設定は [CIワークフロー](.github/workflows/ci.yml) にあります。

### ルールと例の変更

組み込みのルールを追加したら、`docs/rule-examples/examples.json` に例文を追加します。日英のルール一覧から例へリンクし、オプションがあれば対応するページに記載します。設定ビルダーは、ルール一覧の表からルールID、種類、初期状態を読み取ります。

`rule_overlaps` のテストは、すべてのルールを有効にしてfixtureの例文をチェックし、同じ位置から出るルールの組と、組が出る箇所の数を `tests/fixtures/rule-overlaps.txt` と比べます。ルールやfixtureの例文を足すか、指摘の範囲を変えて、組か箇所の数が変わると、このテストが落ちます。差分が意図どおりなら、次のコマンドで期待値を更新します。

```sh
UPDATE_RULE_OVERLAPS=1 cargo test --locked --test rule_overlaps
```

ルールの判定、指摘の文面、presetの構成、例文、英語版のルール一覧の説明を変更した場合は、次の手順で生成物を更新します。

```sh
cargo build --locked
npm run docs:examples
node scripts/rule-examples.mjs --check
```

例のページ、ライト・ダーク両方の画像、設定ビルダーの `config-presets.json` は同じスクリプトが生成します。生成物は元の変更と同じPRに含めます。

### ドキュメントの変更

利用者から見える動作を変えたら、`README.md` と `docs/` の該当する日英のページを更新します。日本語版を基準にして、英語版は同じファイル名で `docs/en/` に置きます。

ドキュメントサイトを編集した場合は、リポジトリのルートで次を実行してビルドを確認します。

```sh
npm ci
npm run docs:build
```

サイドバーやレイアウトを変更した場合は、`npm run docs:dev`を起動し、編集したページとリンク先をブラウザで確認します。公開とリリースの手順は[保守と配布](docs/internals/maintenance.md)にあります。

### 性能の変更

改善したい指標を先に決めます。同じ入力と設定で変更前後を計測し、PRに測定条件と結果を載せます。スクリプトと実行条件は[ベンチマークの再現手順](docs/internals/benchmark.md#reproduce)にあります。hook単体の計測には`scripts/bench-hook.sh`を使えます。

### 依存関係の変更

依存crateを追加または変更した場合は、[ライセンスの確認手順](docs/internals/maintenance.md#licenses)に従って配布物に含まれるライセンスを確認します。辞書やデータの出典は[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)に記載します。

## Pull Request

1. `origin/main` を起点に作業ブランチを作ります。
2. コミットメッセージは [Conventional Commits](https://www.conventionalcommits.org/) に従い、英語で書きます。
3. `main` をベースにPRを作り、タイトルと本文は日本語で書きます。[PRテンプレート](.github/pull_request_template.md)に沿って、変更の内容、確かめた手順と結果、関連するIssueを書きます。
4. CIの結果を確認します。失敗した場合はログで原因を調べ、修正後に結果を確かめます。すべてのジョブが成功したら、マージに進めます。
