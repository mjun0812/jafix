# チェックと自動修正

`jafix check`と`jafix fix`の使い分け、Git差分や標準入力の校正、ベースラインとの比較を説明します。

## `check`と`fix`の使い分け {#check-and-fix}

`jafix check`はファイルを書き換えずに指摘を表示します。`jafix fix`は修正ルールに当たる箇所を自動で直してファイルに保存します。

```sh
jafix check example.md
jafix fix example.md
```

複数ファイルを同時に指定でき、拡張子を問わずMarkdownの構文に従って本文を判定します。

### 保存前に変更を確認する {#dry-run}

ファイルを渡した`jafix fix`は成功時に何も出力しません。変更内容を確認したいときは表示オプションを付けます。

```sh
# ファイルを書き換えずに差分だけ確認する
jafix fix --dry-run --show-diff example.md

# 修正して保存し、対象ファイル一覧と件数を表示する
jafix fix --list --summary example.md
```

各オプションの詳細は[出力形式と終了コード](../reference/output.md#fix-output)を参照してください。

## Gitの差分を校正する {#git-diff}

Gitリポジトリで`--diff`を指定すると、`HEAD`から追加・変更した行だけを校正します。ステージ済みの変更だけを確認するには`check --staged`を使います。

```sh
jafix check --diff
jafix fix --diff
jafix check --staged
```

- ファイル名を渡すとそのファイルだけに絞れます。未追跡のファイルを含めるには先に`git add`を実行します。
- `fix --diff`は作業ツリーを書き換えます。コミットに含めるには`git add`を実行します。
- どちらも対象ファイル全体を読んでMarkdownの文脈を解析し、差分で追加・変更した行から始まる箇所だけを修正・指摘します。

### 対象と挙動の詳細 {#git-diff-details}

| コマンド | 比較対象 | 本文の読み込み元 | 修正先 |
| --- | --- | --- | --- |
| `check --diff` / `fix --diff` | `HEAD`と作業ツリー(ステージ済み・未ステージ両方) | 作業ツリー | 作業ツリー(`fix`) |
| `check --staged` | `HEAD`とインデックス(初回コミット前はステージ済み全体) | インデックス | - |

設定ファイルとローカルのリンク先は常に作業ツリーから探します。Gitの実行や差分の読み取りに失敗した場合は終了コード2を返します。

## ベースラインとの比較で新規の指摘を検出する {#baseline}

既存の文書に新しいルールを導入するときは、ルールを有効にしてから現在の指摘をベースラインに保存します。CIでは同じ範囲を校正し、新規の指摘がある場合に終了コード1を受け取れます。

```sh
# 現在の指摘を記録し、baseline.jsonをリポジトリに含める
jafix check --write-baseline baseline.json docs/*.md

# CIでは保存した指摘と比較する
jafix check --baseline baseline.json docs/*.md
```

生成と比較は同じディレクトリから実行し、パスの指定方法と校正の設定をそろえます。相対パスを使うと別の作業ツリーでも比較できます。指摘が別の行番号に移っても、同じファイルで指摘箇所の行、ルールID、文面が一致すれば継続です。指摘が始まる行を書き換えた場合やファイルを改名した場合は、新しい箇所を新規、以前の箇所を解消として数えます。校正するファイルの範囲を狭めると、範囲から外したファイルの指摘も解消に含まれます。

Git差分のオプションは編集した行を確認するときに使います。ベースラインとの比較では対象ファイルの全体を校正するため、ルール設定の変更などで編集していない行に増えた指摘も検出できます。件数の出力先と各オプションの制約は[CLIリファレンス](../reference/cli.md#baseline)を参照してください。

## 標準入力を校正する {#stdin}

ファイル名の代わりに`-`を1つ指定すると、標準入力全体を1つの文書として校正します(ファイル名が`-`の場合は`./-`を指定)。

```console
$ printf '%s\n' '本文（補足）です。' | jafix check -
<stdin>:1:3: [typography.brackets] 全角括弧を半角にする
<stdin>:1:6: [typography.brackets] 全角括弧を半角にする
$ printf '%s\n' '本文（補足）です。' | jafix fix -
本文(補足)です。
```

### 指摘と修正結果の出力 {#stdin-output}

- `check -`はパスを`<stdin>`として指摘を出します(JSON出力も同様)。読み込み成功時は`checked_files`が1(非日本語スキップ時は0)になります。
- `fix -`の標準出力はオプションで変わります。`--summary`と`--timing`は標準エラーに出ます。

| 指定 | 標準出力 |
| --- | --- |
| `fix -` | 修正後の本文(変更なければそのまま) |
| `fix --dry-run -` | なし |
| `fix --dry-run --show-diff -` | 変更がある場合、`<stdin>`に対するUTF-8の差分 |

読み手が先にパイプを閉じた場合、`fix`は終了コード0、テキスト形式の`check`は指摘の有無に応じた0/1、JSON出力の`check`は2を返します。

### 文字コードとPowerShell {#stdin-encoding}

標準入力でも自動判定と`--encoding`が使えます。パイプやファイルへの出力時は入力の文字コードと改行を保ちます(端末出力時はUTF-8、Windowsコンソールはコードページ非依存)。

PowerShellはパイプやリダイレクトで文字コードを変換することがあります。ファイル名を直接渡す使い方を推奨します。

```powershell
jafix check notes.md
Copy-Item notes.md result.md
jafix fix result.md
```

### 設定の探索と引数の制約 {#stdin-config}

共通設定と、カレントディレクトリから探したプロジェクト設定を使います。ファイル対象の`exclude`・`report-exclude`・`markdown.links`は適用しません。

次の組み合わせは実行前に終了コード2を返します。

- `-`と他のファイル(または2つ目の`-`)の併用
- `-`と`--diff`または`check --staged`の併用
- `fix -`と`--list`の併用
- `fix -`で`--dry-run`なしの`--show-diff`
