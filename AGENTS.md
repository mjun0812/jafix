# AGENTS.md

jafixは、textlintの日本語向けルールをRustで実装したLinterである。バイナリ1つで文章をチェックし、直せる箇所を自動で修正する。

## 作業の前に

- コード、コメント、ドキュメントの用語は [CONTEXT.md](CONTEXT.md) に揃える。`Avoid` にある表記は、対応する用語に置き換える。
- 設定の仕様は [設定](docs/configuration.md)、コマンドの入出力は [CLIリファレンス](docs/cli.md)、ルールの種類と初期状態は [ルール一覧](docs/rules.md) で確認する。
- 設定の優先順位、Markdownの解析、修正が重なった場合の扱いを変える前に、関連する [ADR](docs/adr/) を読む。採用済みの判断を変える場合は、ADRの追加か更新を同じ変更に含める。

## ブランチとPR

- 依頼で指定がなければ、ブランチの起点と差分の比較には `origin/main` を使う。PRのベースは `main` にする。
- コミットメッセージはConventional Commitsに従い、英語で書く。PRのタイトルと本文は日本語で書く。
- PRには利用者から見える変更と、実際に確かめた結果を書く。テンプレートは [.github/pull_request_template.md](.github/pull_request_template.md) にある。

## 開発環境

ツールの版は `mise.toml` で固定している。次のコマンドでツールを入れ、pre-commit hookを登録する。

```sh
mise install
prek install
```

以下のコマンドはリポジトリのルートで実行する。初回のRustビルドでは、Linderaが形態素解析用のIPADIC辞書を取得する。

## 実装とテストの場所

| 変更する箇所 | 主な実装 | 統合テストの対象 |
| --- | --- | --- |
| CLIの引数、出力、終了コード、help | `src/main.rs`、`src/usage.rs`、`src/diagnostics.rs` | `cli`、`self_describe` |
| ファイルの文字コードと標準入力 | `src/text_file.rs`、`src/main.rs` | `cli`、`stdin` |
| 設定の読み込み、既定値、preset、filter | `src/config.rs`、`src/rules/builtin.rs`、`src/filter.rs` | `config` |
| 本文の範囲と文の区切り | `src/prose.rs`、`src/prose/`、`src/sentence.rs` | `markdown_compatibility` |
| 組み込みのルールと修正の適用 | `src/rules.rs`、`src/rules/`、`src/apply.rs` | `builtin_cases`、`rule_overlaps`、該当するルール群のテスト |
| Gitの差分、hookの入力、対象行 | `src/git_diff.rs`、`src/hook/`、`src/apply.rs` | `git_diff`、`hook_claude`、`hook_codex` |
| MCPでのチェックと修正 | `src/mcp.rs` | `mcp` |

配布するAgent Skillの編集先は `skills/jafix/`。テストは `tests/agent_skill.rs` にある。

## 実装で守ること

- `check`、`fix`、hook、MCPに共通する本文の解析とルールの判定は `src/prose.rs` と `src/rules.rs` を使う。呼び出し側では入力と出力を扱い、Gitの差分とhookでは対象行も求める。
- 判定と修正には、元の文書上のUTF-8バイト範囲を使う。表示用の行と列は `LineIndex` で求める。列は文字単位で1から数える。解析を変えたら、指摘の位置と修正後の本文の両方を確かめる。 [ADR-0021](docs/adr/0021-extract-prose-with-a-markdown-parser.md)
- 設定は組み込みの既定値、共通設定、プロジェクト設定の順に適用する。同じファイルの `[builtin]` では、presetより個別のルール指定を優先する。
- filterは文書全体を見て、指摘と修正の両方から範囲を外す。修正の重なりは、その除外を済ませてから解決する。判定の順は [ADR-0015](docs/adr/0015-filters-drop-findings-and-fix-rule-locations.md) と [ADR-0013](docs/adr/0013-keep-the-earlier-rule-for-overlapping-fix-rules.md) を参照する。
- CLIの引数や終了コードを変えたら、`--help` と `--usage` の説明を確認する。JSON出力を変えたら、対応する `check --schema` または `rules --schema` も確かめる。

## ルールとドキュメントの更新

- 利用者から見える振る舞いを変えたら、`README.md` と `docs/` の該当する日本語版と英語版を同じ変更で更新する。ドキュメントサイトはVitePressで、日本語版を基準にし、英語版は同じファイル名で `docs/en/` に置く。
- 組み込みのルールを追加したら、`docs/rule-examples/examples.json` に例文を追加する。日英の `rules.md` では、ルールIDを「ルールの例」の該当箇所にリンクする。設定ビルダーは、この表のルールID・種類・初期状態を読む。
- ルールの判定や文面、presetの構成、例文を変えたら、`cargo build --locked` のあとに `npm run docs:examples` を実行する。英語版のルール一覧の説明を変えた場合も、英語版の画像に反映するため再生成する。
- `rule_overlaps` のテストは、同じ位置から出るルールの組と、組が出る箇所の数を記録している。ルールやfixtureの例文を足すか、指摘の範囲を変えて、どちらかが変わると落ちる。差分が意図どおりなら、`UPDATE_RULE_OVERLAPS=1 cargo test --locked --test rule_overlaps` で `tests/fixtures/rule-overlaps.txt` を更新する。
- `npm run docs:examples` は日英の例のページ、ライト・ダークのSVG、設定ビルダーの `config-presets.json` を更新する。生成物の変更はこの手順で行う。
- リリース、Homebrew tapの更新、サイト公開の手順は [保守と配布](docs/maintenance.md) にある。

## テストと検証

- 統合テストは `tests/common/mod.rs` の `Sandbox` で実際のバイナリを起動する。`HOME` と `XDG_CONFIG_HOME` を一時ディレクトリへ向けるため、利用者の共通設定から独立して実行できる。Windowsでは `USERPROFILE` も設定する。
- まず変更箇所に対応するテストを実行する。たとえば `cargo test --locked --test markdown_compatibility` で、Markdownの解析から指摘と修正の出力までを確かめられる。回帰テストでは、変更が影響する終了コード、出力、保存後の本文を期待値と比べる。
- 作業を終える前に、次のコマンドをすべて通す。CIはLinux・macOS・Windowsでテストし、Linuxでformatとlintを確認する。`rule_overlaps` のテストは、Linuxだけで実行する。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --no-fail-fast
```

| 確かめること | コマンド |
| --- | --- |
| ドキュメントのビルド | `npm ci && npm run docs:build` |
| ドキュメントをブラウザで確認 | `npm run docs:dev` |
| ルール例とpresetデータが実装に合うこと | `cargo build --locked && node scripts/rule-examples.mjs --check` |

Rustファイルをステージすると、pre-commit hookがformatとlintを確認する。`tests/` 以外のMarkdownをステージすると、`cargo run --quiet --locked -- check --staged` で対象行を校正する。設定は [.pre-commit-config.yaml](.pre-commit-config.yaml) にある。
