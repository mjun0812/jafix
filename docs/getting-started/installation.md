# インストール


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


インストールできたら、[クイックスタート](./quick-start.md)で最初のチェックを試せます。
