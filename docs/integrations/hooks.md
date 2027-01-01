# PostToolUse hook

UTF-8の`.md`ファイル編集後に追加・変更した行を自動修正し、対象行から始まる指摘を標準エラーでagentに返します。設定は`jafix check`と同じ[設定ファイル](../guides/configuration.md)を使います。

`jafix hook claude`と`jafix hook codex`はPostToolUseの入力JSONを標準入力から読みます。

## Claude Code {#claude-code}

`~/.claude/settings.json`またはプロジェクトの`.claude/settings.json`に追加します。`Edit`・`Write`の差分`+`行(新規ファイルは全行から[言語判定](../concepts/language.md#hooks-all-languages)で絞った行)が対象です。

```json filename=".claude/settings.json"
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude" }]
      }
    ]
  }
}
```

## Codex {#codex}

`~/.codex/hooks.json`に追加します。matcherは`apply_patch`のみ指定します(`tool_name`が`apply_patch`の入力を処理し、`Bash`経由のパッチは対象外)。パッチの`+`行に対応する位置を編集後のファイルで探して対象行を決めます。

```json filename="hooks.json"
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "apply_patch",
        "hooks": [{ "type": "command", "command": "jafix hook codex" }]
      }
    ]
  }
}
```

:::tip
初期設定では非日本語の本文をスキップします。英語の段落も対象にするには`--all-languages`を付けます([言語判定](../concepts/language.md#hooks-all-languages))。
:::

## agentに返る内容 {#output}

指摘がある場合、標準エラーへ出力して終了コード2を返し、Claude Code・Codexがagentへ届けます。1行目で編集適用済みと対応方針を伝え(Codexでは元出力が置き換わるため)、2行目以降に`jafix check`と同じ書式で指摘を並べます(同範囲の指摘は1件に集約)。対象行判定やI/O失敗が併発した場合は指摘の後に理由を出力します。

指摘に表示するパスは、入力JSONの`cwd`配下ならそこからの相対パス、それ以外は絶対パスです。

```text
jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい
docs/t.md:2:1: [custom.pattern] 「照合」: AIが多用する語
```

同じ行を再編集すると再び指摘対象になります。終了コード1は利用者へ失敗を表示し、agentの作業は継続します。

| 終了コード | 意味 |
| --- | --- |
| 0 | 指摘なし |
| 1 | 指摘なし。入力JSON不正、設定不正、対象行決定不可、I/O失敗のいずれか(理由は標準エラー) |
| 2 | 対象行に指摘が1件以上ある(指摘と、あればエラー理由を標準エラーに出力) |

対象行を決定できないケースは、Claude Code入力に差分がないときと、編集後ファイルでCodexパッチchunkの位置を一意に決められないときです。該当ファイルは変更せず、他ファイルを処理します。

## 他のformatterと併用する {#formatters}

:::warning
他のformatter(oxfmt等)が先にファイルを書き換えると対象行の位置がずれます。併用時は1つのスクリプト内でjafixを先に実行してください。
:::

```sh
#!/bin/sh
input=$(cat)
printf '%s' "$input" | jafix hook claude
# この後に他のformatterを呼ぶ
```
