# 保守と配布

## ドキュメントサイト {#documentation}

### 日本語版と英語版の配置 {#documentation-files}

`docs/`の日本語版を基準とし、英語版を同パスで`docs/en/`に配置します。

### ローカルでの表示確認 {#documentation-local}

Node.js 24以降でリポジトリルートから実行します。

```sh
npm ci
npm run docs:dev
```

本番ビルドの確認は`npm run docs:build`(`doc_build/`へ出力)と`npm run docs:preview`を使います。

### GitHub Pagesへの公開 {#documentation-deploy}

`main`のドキュメント更新でGitHub Actionsの**Deploy documentation**が自動公開します。手動再公開は同ワークフローを`main`で**Run workflow**します([ワークフロー](https://github.com/mjun0812/jafix/blob/main/.github/workflows/docs.yml))。

## リリース {#release}

### リリース前の配布物の確認 {#release-preview}

GitHub Actionsの**release**を手動実行し、各環境の配布物をartifactから取得して確認します。

### バージョンタグを使った公開 {#release-tag}

1. `Cargo.toml`と`Cargo.lock`のバージョンをそろえて`main`へpushします。
2. 利用者向けの変更点を`release-notes.md`に書きます。
3. `v`付きバージョンタグを作成してpushします。

   ```sh
   git tag -a v0.0.2 --cleanup=whitespace -F release-notes.md
   git push origin v0.0.2
   ```

GitHub Releasesのリリースノートにはタグ本文の後にGitHub自動生成の変更履歴(分類設定: [`.github/release.yml`](https://github.com/mjun0812/jafix/blob/main/.github/release.yml))が付きます。テストと梱包が通るとActionsが配布物を登録します。`v0.2.0-rc.1`のようなタグはプレリリース扱いです([ワークフロー](https://github.com/mjun0812/jafix/blob/main/.github/workflows/release.yml))。

### Homebrew tapの更新 {#homebrew-tap}

安定版タグ(プレリリースを除く)の公開後、**release**ワークフローの`homebrew`ジョブが[Homebrew tap](https://github.com/mjun0812/homebrew-tap)の`Formula/jafix.rb`にある3つの配布URLとSHA-256(`checksums.txt`から取得)を更新して`main`へpushします。push後、tapのGitHub Actionsが3環境でインストールと動作を検証します。

自動更新には、このリポジトリのActionsシークレット`HOMEBREW_TAP_TOKEN`へ`mjun0812/homebrew-tap`の`Contents: Read and write`権限を持つFine-grained PATを登録しておく必要があります。

## ライセンス {#licenses}

MIT LicenseとApache License 2.0のデュアルライセンスです。移植元・同梱辞書・ライブラリの配布条件は[THIRD_PARTY_NOTICES.md](https://github.com/mjun0812/jafix/blob/main/THIRD_PARTY_NOTICES.md)にあります。

### 配布物に含めるライセンス文書 {#release-license-files}

GitHub Releasesの配布物には`LICENSE-MIT`、`LICENSE-APACHE`、`THIRD_PARTY_NOTICES.md`、`CRATE_LICENSES.txt`(リンクするRust crateのライセンス一覧)を含めます。

### 依存関係を変えたときのライセンス確認 {#dependency-license-check}

依存変更時は`about.toml`の`accepted`外のライセンスがないか確認します。

```sh
cargo about generate --frozen --fail about.hbs -o /dev/null
```

MPL-2.0とCDLA-Permissive-2.0は`THIRD_PARTY_NOTICES.md`記載済みのcrateのみ許可しているため、新規crateに含まれると失敗します。成功時でも`WARN`が出たら`about.toml`の`clarify`とcrateファイルを確認します(梱包時は`WARN`を失敗扱い)。
