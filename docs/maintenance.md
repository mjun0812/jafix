# 保守と配布

## ドキュメントサイト {#documentation}

ドキュメントは `docs/` にある日本語版を基準にします。英語に翻訳したページは日本語版と同じファイル名で `docs/en/` に置きます。
日本語版のトップページは [docs/index.md](./index.md)、ルール一覧は [docs/rules.md](./rules.md) です。
「ルールの例」の画像は、サイトで選んだ外観に合わせて切り替わります。両テーマのSVGは `npm run docs:examples` で生成します。

ローカルでページを確認するには、Node.js 24以降を使い、リポジトリのルートで次のコマンドを実行します。

```sh
npm ci
npm run docs:dev
```

`npm run docs:build` は、公開用のHTMLを `docs/.vitepress/dist/` に生成します。
生成したページは `npm run docs:preview` で確認できます。

`main` に `docs/`、`package.json`、`package-lock.json`、`.github/workflows/docs.yml` のいずれかの変更をpushすると、GitHub Actionsの **Deploy documentation** がサイトをビルドして公開します。
変更が無いときに公開し直すには、**Actions → Deploy documentation** で `main` を選んで **Run workflow** を実行します。

GitHub Pagesの設定は、リポジトリの **Settings → Pages → Build and deployment** で、**Source** に **GitHub Actions** を選んであります。

## リリース {#release}

まず `Cargo.toml` と `Cargo.lock` のバージョンをそろえたコミットを `main` にpushします。
配布物を事前に確認するには、GitHub Actionsの **release** を手動で実行します。4環境向けの配布物は、対応するジョブのartifactから取得できます。

タグを作る前に、利用者向けの変更点を `release-notes.md` に書きます。
`Cargo.toml` のバージョンの先頭に `v` を付けてタグを作り、pushするとリリースが始まります。
バージョン `0.0.2` をリリースする場合のコマンドは次のとおりです。

```sh
git tag -a v0.0.2 --cleanup=whitespace -F release-notes.md
git push origin v0.0.2
```

タグに取り込んだ変更点は、リリースノートの冒頭に表示されます。その後ろにGitHubが変更履歴を追加します。
自動生成する変更履歴の分類は [`.github/release.yml`](https://github.com/mjun0812/jafix/blob/main/.github/release.yml) で設定します。

テストと梱包が通ると、Actionsが `.tar.gz`、Windows向けのZIP、`install.sh`、`checksums.txt` をGitHub Releasesに登録します。
`v0.2.0-rc.1` のようなタグはプレリリースになります。

安定版の公開後は、[Homebrew tap](https://github.com/mjun0812/homebrew-tap)の `Formula/jafix.rb` で、3つのURLの版と3つのSHA-256を書き換えます。SHA-256は `checksums.txt` にある3環境分です。formulaに `version` の行はありません。tapのGitHub Actionsで、3環境のインストールと動作を確かめます。

## ライセンス {#licenses}

[MIT License](https://github.com/mjun0812/jafix/blob/main/LICENSE-MIT) と [Apache License 2.0](https://github.com/mjun0812/jafix/blob/main/LICENSE-APACHE) のデュアルライセンスです。

組み込みのルールのうち、textlintと同じIDのものはtextlintのルールとライブラリの挙動に合わせて書き直し、正規表現や語の表、辞書の一部をそれらのソースから写しています。`prh` と `@textlint-rule/pattern` は `textlint-rule-prh`・`prh`・`@textlint-rule/textlint-rule-pattern`・`@textlint/regexp-string-matcher` の判定の条件を写しています。

binaryには、MIT Licenseのlinderaと、mecab-ipadicの条件で配られるIPADICの辞書と、CC BY-SAの条件で配られるJTF日本語標準スタイルガイドの4つの辞書(`textlint-rule-preset-jtf-style` の `dict/*.yml`)も入っています。Apache License 2.0で配られる `sudachi-synonyms-dictionary` 20.0.0とSudachiDictの同義語辞書から、`@textlint-ja/no-synonyms` の判定に使う項目だけを取り出したデータも入っています。`no-dead-link` が外部のURLに接続するときは、CDLA-Permissive-2.0で配られる `webpki-roots` 1.0.12の証明書一覧でTLSの証明書を検証します。この一覧もbinaryに含まれます。

`common-misspellings` が使う誤綴りの一覧は、Wikipediaの「Wikipedia:Lists of common misspellings/For machines」のrevision 1199637275 (`https://en.wikipedia.org/w/index.php?title=Wikipedia:Lists_of_common_misspellings/For_machines&oldid=1199637275`)から作ったもので、CC BY-SA 3.0の条件で入っています。`spelling` が使うhunspellの辞書は、`dictionary-en` 4.0.0のen_USの辞書を変えずに入れたもので、SCOWLとIspellの条件(`(MIT AND BSD)`)で配られています。辞書を引く `spellbook` 0.4.2はMPL-2.0で配られています。`terminology` の辞書と `write-good` の単語リストはMIT Licenseのpackageから写しています。`spelling` と `common-misspellings` のtextlintのルールはGPLなので、コードを写さず、判定の条件から書き直しました。

それぞれの名前・version・著作権表示と、MIT License・mecab-ipadic・CC BY-SA・Apache License 2.0・SCOWLとIspellの条件は [THIRD_PARTY_NOTICES.md](https://github.com/mjun0812/jafix/blob/main/THIRD_PARTY_NOTICES.md) にあります。`webpki-roots` と `spellbook` はcrateなので、CDLA-Permissive-2.0とMPL-2.0の全文は次の段落の `CRATE_LICENSES.txt` にあります。`THIRD_PARTY_NOTICES.md` には、その2つのcrateを含める理由と、MPL-2.0が求める `spellbook` のソースの入手先を記載しています。

GitHub Releasesの配布物には `CRATE_LICENSES.txt` が入っています。
バイナリにリンクするすべてのRustのcrateについて、名前、バージョン、ライセンスの種類と文面を記載したファイルです。
`scripts/package.sh` は梱包時に [cargo-about](https://github.com/EmbarkStudios/cargo-about) を使い、`Cargo.lock` と梱包対象の依存関係からこのファイルを生成します。
`CRATE_LICENSES.txt` はリポジトリには置いていません。
配布物にはバイナリとともに `LICENSE-MIT`、`LICENSE-APACHE`、`THIRD_PARTY_NOTICES.md`、`CRATE_LICENSES.txt` を入れています。

依存関係を変えたときは、`cargo about generate --frozen --fail about.hbs -o /dev/null` で、`about.toml` の `accepted` にないライセンスのcrateが入っていないかを確かめられます。
MPL-2.0とCDLA-Permissive-2.0を許可するのは、`THIRD_PARTY_NOTICES.md` に入手先や説明を書いたcrateだけです。
これらのライセンスのcrateが新しく入ると、このコマンドは失敗します。

コマンドが成功してもWARNが出る場合は、`about.toml` のclarifyのchecksumがcrateのファイルと一致していません。
`scripts/package.sh` はWARNが出ると、一覧を作らずに止まります。
