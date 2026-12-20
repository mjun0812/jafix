# Git差分と標準入力



Gitリポジトリで変更した行だけを校正する方法と、標準入力のテキストを校正する方法を説明します。



## Gitの差分を校正する {#git-diff}

Gitリポジトリで `--diff` を指定すると、`HEAD` から追加または変更した行だけを校正します。本文を判定するときはファイル全体を読みます。

```sh
jafix check --diff
jafix fix --diff
```

`fix --diff` は作業ツリーを書き換えます。修正をコミットに含めるには `git add` を実行します。

ステージ済みの変更を確認するには、`check --staged` を使います。校正対象の本文はGitのインデックスから読みます。

```sh
jafix check --staged
```

どのコマンドもファイル名を渡すと、そのファイルだけを対象にします。未追跡のファイルを差分に含めるには `git add` を実行します。



### 対象と挙動の詳細 {#git-diff-details}



`check --diff` と `fix --diff` は `HEAD` と作業ツリーを比較します。ステージ済みと未ステージの変更の両方が対象です。`fix --diff` の修正先は作業ツリーです。

`check --staged` は、`HEAD` とインデックスを比較します。校正対象の本文はインデックスから読み、設定ファイルとローカルのリンク先は作業ツリーで探します。最初のコミットより前に実行すると、ステージ済みのファイル全体を対象にします。

ファイルを指定すると校正の対象を絞れます。未追跡のファイルと削除した行は対象外です。jafixは対象ファイル全体を解析し、Gitの差分で追加または変更した行から始まる箇所を修正または報告します。Gitの実行や差分の読み取りに失敗した場合は終了コード2を返します。



## 標準入力 {#stdin}

ファイル名の位置に `-` を1つ指定すると、標準入力の全体を1つの文書として校正します。ファイル名が `-` の場合は `./-` と指定します。

```console
$ printf '%s\n' '本文（補足）です。' | jafix check -
<stdin>:1:3: [typography.brackets] 全角括弧を半角にする
<stdin>:1:6: [typography.brackets] 全角括弧を半角にする
$ printf '%s\n' '本文（補足）です。' | jafix fix -
本文(補足)です。
```

### 指摘と修正結果の出力 {#stdin-output}

`check -` は `<stdin>` をパスとして指摘を出します。JSONの場合も `findings` の `path` は `<stdin>` です。空の入力を含め、読み込みに成功すると `checked_files` は1になります。ただし `--skip-non-japanese` で丸ごと飛ばした入力は0です。読み込みや文字コードの判定に失敗すると `errors` にパスが `<stdin>` の項目が入り、`checked_files` は0になります。 [JSON出力](../reference/output.md#json) · [終了コード](../reference/output.md#exit-codes)

`fix -` は修正後の本文を標準出力に書きます。修正箇所がなければ入力した本文がそのまま出ます。`--dry-run` や `--show-diff` を指定した場合は、標準出力に書く内容が変わります。

| 指定 | 標準出力 |
| --- | --- |
| `fix -` | 本文 |
| `fix --dry-run -` | なし |
| `fix --dry-run --show-diff -` | 変更がある場合、`<stdin>` をファイル名とするUTF-8の差分 |

`fix` の `--summary` と `--timing` は標準エラーに出ます。`--timing` は標準入力の読み込みから結果の出力までを測ります。本文や差分を出力できなかった場合は、件数と時間を表示しません。

出力先が書き込みを受け付けなければ、終了コードは2です。`head` などの読み手が先にパイプを閉じた場合は、`fix` は0、テキスト形式の `check` は指摘の有無に応じて0または1で終了します。JSON出力を完了できなかった `check` は2を返します。

### 文字コードとPowerShell {#stdin-encoding}

標準入力でもファイルと同じ文字コードの判定と `--encoding` が使えます。`fix -` の本文をパイプやファイルで受け取ると、入力の文字コードと改行を保ちます。その文字コードで修正後の本文を表せない場合は `--dry-run` でも終了コード2を返します。

端末に出力する場合は、Windowsコンソールではコードページによらず文字を表示し、ほかの端末ではUTF-8で出力します。 [文字コード](../reference/output.md#encoding)

PowerShellではバージョンや設定に応じて、パイプやリダイレクトで文字コードが変わります。ファイル名を渡すとjafixが直接読み書きします。元のファイルを残すにはコピーに `fix` を実行します。

```powershell
jafix check notes.md
Copy-Item notes.md result.md
jafix fix result.md
```

Windowsコンソールから直接入力するときは、`--encoding` を省きます。Shift_JISの本文は、`jafix check --encoding shift-jis notes.txt` のようにファイル名を渡します。Windowsの端末から直接入力した非ASCIIのバイト列がUTF-8としても読める場合、`--encoding shift-jis` を指定すると終了コード2を返します。

### 設定の探索と引数の制約 {#stdin-config}

jafixは共通設定を読み、カレントディレクトリからプロジェクト設定を探します。ファイルを対象とする `exclude`、`report-exclude`、`markdown.links` は標準入力には適用しません。 [設定ファイルの場所](./configuration.md#files)

次の組み合わせは、標準入力を読む前に終了コード2を返します。

- `-` と別の入力。`-` を2回指定した場合も含みます。
- `-` と `--diff`、または `check` の `--staged`。
- `fix` で `-` と `--list`。
- `fix` で `-` と `--show-diff` を指定し、`--dry-run` を省いた場合。
