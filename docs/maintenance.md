# 保守と配布

## ドキュメントサイト {#documentation}

### 日本語版と英語版の配置 {#documentation-files}

ドキュメントは `docs/` の日本語版を基準にします。英語版は日本語版と同じファイル名で `docs/en/` に置きます。

### ローカルでの表示確認 {#documentation-local}

ローカルでページを編集しながら確認するには、Node.js 24以降を使い、リポジトリのルートで実行します。

```sh
npm ci
npm run docs:dev
```

公開用のHTMLを確認する場合は、`npm run docs:build` で `docs/.vitepress/dist/` に生成し、`npm run docs:preview` で開きます。

### GitHub Pagesへの公開 {#documentation-deploy}

`main` のドキュメントを更新すると、GitHub Actionsの **Deploy documentation** がGitHub Pagesに公開します。手動で再公開するには、同じワークフローで `main` を選んで **Run workflow** を実行します。 [ワークフロー](https://github.com/mjun0812/jafix/blob/main/.github/workflows/docs.yml)

## リリース {#release}

### リリース前の配布物の確認 {#release-preview}

配布物を公開前に確認する場合は、GitHub Actionsの **release** を手動で実行し、各環境の配布物をartifactから取得します。

### バージョンタグを使った公開 {#release-tag}

1. `Cargo.toml` と `Cargo.lock` のバージョンをそろえたコミットを `main` にpushします。
2. 利用者向けの変更点を `release-notes.md` に書きます。
3. `Cargo.toml` のバージョンに `v` を付けたタグを作り、pushします。バージョン `0.0.2` の場合は次のとおりです。

   ```sh
   git tag -a v0.0.2 --cleanup=whitespace -F release-notes.md
   git push origin v0.0.2
   ```

GitHub Releasesのリリースノートには、タグに取り込んだ変更点が先に表示され、その後にGitHubが変更履歴を追加します。自動生成する変更履歴の分類は [`.github/release.yml`](https://github.com/mjun0812/jafix/blob/main/.github/release.yml) で設定します。

テストと梱包が通ると、Actionsが配布物をGitHub Releasesに登録します。`v0.2.0-rc.1` のようなタグはプレリリースになります。 [ワークフロー](https://github.com/mjun0812/jafix/blob/main/.github/workflows/release.yml)

### Homebrew tapの更新 {#homebrew-tap}

安定版を公開したら、[Homebrew tap](https://github.com/mjun0812/homebrew-jafix) の `Formula/jafix.rb` に、新しいバージョンと `checksums.txt` にあるFormulaの対象環境のSHA-256を反映します。tapのGitHub Actionsで各環境のインストールと動作を確かめます。

## ライセンス {#licenses}

jafixはMIT LicenseとApache License 2.0のデュアルライセンスです。移植元や同梱した辞書、ライブラリの配布条件は [THIRD_PARTY_NOTICES.md](https://github.com/mjun0812/jafix/blob/main/THIRD_PARTY_NOTICES.md) にあります。

### 配布物に含めるライセンス文書 {#release-license-files}

GitHub Releasesの配布物には `LICENSE-MIT`、`LICENSE-APACHE`、`THIRD_PARTY_NOTICES.md`、`CRATE_LICENSES.txt` が入ります。`CRATE_LICENSES.txt` にはバイナリにリンクするRust crateのライセンスを収録しています。

### 依存関係を変えたときのライセンス確認 {#dependency-license-check}

依存関係を変えたときは、`about.toml` の `accepted` にないライセンスを使っているcrateがないか確かめます。

```sh
cargo about generate --frozen --fail about.hbs -o /dev/null
```

MPL-2.0とCDLA-Permissive-2.0は、`THIRD_PARTY_NOTICES.md` に入手先や説明を記載したcrateだけを許可しています。新しいcrateにこれらのライセンスが含まれると、コマンドは失敗します。

コマンドが成功しても `WARN` が出たら、`about.toml` の `clarify` とcrateのファイルを確認してください。梱包中の `WARN` は失敗として扱います。
