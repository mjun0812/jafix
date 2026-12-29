# チェックと自動修正

## `check`と`fix`の使い分け {#check-and-fix}

`jafix check`はファイルを変更せず指摘を表示し、`jafix fix`は修正ルールを適用して上書き保存します。複数ファイルを同時に渡せます。

```sh
jafix check example.md
jafix fix example.md
```

### 保存前に変更を確認する {#dry-run}

ファイルを渡した`jafix fix`は成功時に何も出力しません。結果を確認するには表示オプションを付けます([出力形式と終了コード](../reference/output.md#fix-output))。

```sh
# 書き換えずに差分だけ確認する
jafix fix --dry-run --show-diff example.md

# 保存し、対象ファイル一覧と件数を表示する
jafix fix --list --summary example.md
```

## ソースコード内の文言を校正する {#source-prose}

`jafix check`にソースファイルを渡すと、コメント、ドキュメントコメント、日本語を含む静的文字列、JSX・HTMLの表示文言を校正します([対応言語と抽出仕様](../reference/cli.md#source-files))。

```sh
jafix check src/main.rs src/App.tsx
jafix check --staged -- src/main.rs src/App.tsx
```

指摘の行・列は元のソースファイル上の位置です。`fix`は対応ソースファイルをスキップするため、手作業で修正します。

## Gitの差分を校正する {#git-diff}

値なしの`--diff`は`HEAD`と作業ツリーを比較し、追加・変更した行だけを校正します。比較元や範囲を指定するときは`=`で繋ぎます(`--diff README.md`は値なしの`--diff`とパス指定)。

```sh
# HEADと作業ツリーを比較
jafix check --diff
jafix fix --diff

# PRブランチの変更を共通祖先から校正
jafix check --diff=origin/main...HEAD

# 2つのコミット先端を直接比較
jafix check --diff=main..HEAD

# origin/mainから作業ツリーへの変更を修正
jafix fix --diff=origin/main

# ステージ済みの変更だけを校正
jafix check --staged
```

パスを渡すと対象を絞れます。未追跡ファイルを含めるには先に`git add`を実行します。`BASE..HEAD`は両参照先、`BASE...HEAD`は両参照先と共通祖先をローカルで解決できる必要があります。

### 対象と挙動の詳細 {#git-diff-details}

| コマンド | 比較対象 | 読み込み元 | 修正先 |
| --- | --- | --- | --- |
| `check --diff` / `fix --diff` | `HEAD`と作業ツリー(ステージ済み・未ステージ両方) | 作業ツリーのファイル全体 | 作業ツリー(`fix`) |
| `check --diff=BASE..HEAD` / `check --diff=BASE...HEAD` | 2コミット間、または共通祖先と比較先コミット | 比較先コミットのファイル全体 | - |
| `fix --diff=BASE` | `BASE`と作業ツリー(ステージ済み・未ステージ両方) | 作業ツリーのファイル全体 | 作業ツリー |
| `check --staged` | `HEAD`とインデックス(初回コミット前はステージ済み全体) | インデックスのファイル全体 | - |

- ファイル全体を読み(Markdownは文書構造を解析)、追加・変更した行から始まる指摘だけを報告します。
- 行番号はコミット範囲の`check`では比較先コミット、作業ツリー比較の`check`・`fix`では作業ツリー基準です。
- 設定ファイルとローカルリンクの解決は常に作業ツリーを使います。
- コミット範囲比較にインデックス・未コミットの変更は含まれません。`fix --diff=BASE`の結果をコミットするには`git add`が必要です。
- Gitの実行や差分読み取りに失敗すると終了コード2を返します。

## 改稿前後の意味を確認する {#meaning-diff}

`jafix diff`は改稿前後の本文を比べ、数値・単位・期限・否定の対象・条件・義務・依頼(義務の対象や依頼する行為・提出物を含む)が変わった候補を報告します。たとえば「上限は10件です。」→「上限は12件です。」や、依頼から禁止への反転を検出します。

```sh
# 2ファイルを比較
jafix diff before.md after.md

# HEADと作業ツリーを比較
jafix diff --git docs/

# JSON出力し、候補があれば終了コード1を返す
jafix diff --git --output-format json --fail-on-change docs/
```

- **比較対象**: 段落、リスト、見出し、引用、表のセル。コードとリンク宛先は対象外。太字やリンクの付与だけで表示本文が変わらない場合は候補に出ません。
- **対応づけ**: 一致する文を基準に変更範囲内の類似文を1対1で対応づけます。文の移動だけでは候補に出ません。対応先がない追加・削除文は含まれる数値や条件などを候補に出します。文の分割・結合では一部が追加・削除として出ることがあります。
- **表**: 行を対応づけて列ごとに比較します。同じ内容の行移動では候補に出ません。

出力は見直し候補であり、大きな言い換えでは誤検知や見逃しが起こります。出力仕様は[`diff`の出力と終了コード](../reference/output.md#meaning-diff-output)にあります。

## ベースラインとの比較で新規の指摘を検出する {#baseline}

既存文書へ新ルールを導入するときは、現在の指摘をベースラインに記録し、CIで新規の指摘だけを検出します([CLIリファレンス](../reference/cli.md#baseline))。

```sh
# 現在の指摘を記録し、baseline.jsonをコミットする
jafix check --write-baseline baseline.json docs/*.md

# CIで保存済みの指摘と比較する(新規があれば終了コード1)
jafix check --baseline baseline.json docs/*.md
```

- 生成と比較は同じディレクトリから実行し、パス指定と校正設定をそろえます(相対パスなら別作業ツリーでも比較可)。
- 行番号がずれても、同一ファイルで指摘行・ルールID・文面が一致すれば継続扱いです。指摘行の書き換えやファイル改名は新規+解消として数えます。対象範囲から外したファイルの指摘も解消に含まれます。
- `--diff`は編集行のみ対象ですが、`--baseline`は対象ファイル全体を校正するため、ルール変更で未編集行に増えた指摘も検出できます。

## 標準入力を校正する {#stdin}

ファイル名の代わりに`-`を1つ指定すると、標準入力全体を1文書として校正します(ファイル名が`-`なら`./-`)。

```console
$ printf '%s\n' '本文（補足）です。' | jafix check -
<stdin>:1:3: [typography.brackets] 全角括弧を半角にする
<stdin>:1:6: [typography.brackets] 全角括弧を半角にする
$ printf '%s\n' '本文（補足）です。' | jafix fix -
本文(補足)です。
```

### 指摘と修正結果の出力 {#stdin-output}

- `check -`: パスは`<stdin>`(JSON出力も同様)。読み込み成功時は`checked_files`が1(非日本語スキップ時は0)。
- `fix -`: `--summary`と`--timing`は標準エラーに出力します。

| 指定 | 標準出力 |
| --- | --- |
| `fix -` | 修正後の本文(変更なければそのまま) |
| `fix --dry-run -` | なし |
| `fix --dry-run --show-diff -` | 変更がある場合、`<stdin>`に対するUTF-8の差分 |

読み手が先にパイプを閉じた場合、`fix`は終了コード0、テキスト形式の`check`は指摘の有無に応じた0/1、JSON出力の`check`は2を返します。

### 文字コードとPowerShell {#stdin-encoding}

自動判定と`--encoding`に対応します。パイプやファイルへの出力時は入力の文字コードと改行を保ちます(端末出力時はUTF-8、Windowsコンソールはコードページ非依存)。

PowerShellはパイプやリダイレクトで文字コードを変換することがあるため、ファイル名を直接渡す使い方を推奨します。

```powershell
jafix check notes.md
Copy-Item notes.md result.md
jafix fix result.md
```

### 設定の探索と引数の制約 {#stdin-config}

共通設定と、カレントディレクトリから探したプロジェクト設定を使います。`exclude`・`report-exclude`・`markdown.links`は適用しません。

次の組み合わせは実行前に終了コード2を返します。

- `-`と他のファイル(または2つ目の`-`)の併用
- `-`と`--diff`または`check --staged`の併用
- `fix -`と`--list`の併用
- `fix -`で`--dry-run`なしの`--show-diff`
