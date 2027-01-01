# agentのhook

UTF-8の`.md`ファイル編集後に追加・変更した行を自動修正し、対象行から始まる指摘をagentに返します。設定は`jafix check`と同じ[設定ファイル](../guides/configuration.md)を使います。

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

`~/.codex/hooks.json`に登録するmatcherは`apply_patch`です。シェル経由でもCodexが引き受けたパッチは`apply_patch`として届きます。`Bash`として届く入力は対象外です。パッチの`+`行に対応する位置を編集後のファイルで探して対象行を決めます。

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

## OpenCode {#opencode}

[OpenCode v2のサーバー側のplugin](https://opencode.ai/docs/build/plugins/server/)から、セッションの作業場所とツールの実行結果を`jafix hook opencode`に渡します。ローカルのファイルを対象に、`result.metadata.files[].patch`の追加行を校正します。差分がないファイルは変更しません。

```ts
import { Plugin } from "@opencode/plugin";
import { spawnSync } from "node:child_process";

export default Plugin.define({
  id: "jafix",
  async setup(ctx) {
    await ctx.tool.hook("execute.after", async (event) => {
      const { tool, status } = event;
      if (status !== "completed" || !["edit", "write", "patch"].includes(tool)) return;
      const { directory: cwd } = (await ctx.session.get({ sessionID: event.sessionID })).location;
      const result = { metadata: event.result.metadata };
      const run = spawnSync("jafix", ["hook", "opencode"], {
        input: JSON.stringify({ cwd, tool, status, result }),
        encoding: "utf8",
      });
      if (run.status !== 2) return;
      const content = event.result.content;
      const text = "\n" + run.stderr;
      event.result = {
        ...event.result,
        content: typeof content === "string"
          ? content + text
          : [...(content ?? []), { type: "text", text }],
      };
    });
  },
});
```

## Antigravity {#antigravity}

[Antigravityのhook](https://antigravity.google/docs/hooks/)には編集前後の両方を登録します。`overwriteResult`に対応した版(CLI 1.5.22以降)を使ってください。

編集前に各行のハッシュを一時ファイルへ保存します。編集後は会話ID、ツール呼び出しID、ファイルのパスで記録を照合し、一時ファイルを削除してから差分を調べます。記録がなければ本文を変更しません。操作の中止で編集後の通知が届かない場合、ハッシュが一時ファイルに残ることがあります。

Antigravityには標準出力のJSONと終了コード0で結果を返します。指摘があれば、元のツール出力に指摘を追記した文を`overwriteResult`で返します。

```json filename="hooks.json"
{
  "jafix": {
    "PreToolUse": [{
      "matcher": "edit_file|write_file",
      "hooks": [{ "type": "command", "command": "jafix hook antigravity" }]
    }],
    "PostToolUse": [{
      "matcher": "edit_file|write_file",
      "hooks": [{ "type": "command", "command": "jafix hook antigravity" }]
    }]
  }
}
```

:::tip
`--exclude-dir 名前`を付けると、hookの実行時だけ指定した名前のフォルダーを対象から外します。初期設定では非日本語の本文をスキップします。英語の段落も対象にするには`--all-languages`を付けます([言語判定](../concepts/language.md#hooks-all-languages))。
:::

## agentに返る内容 {#output}

Claude Code、Codex、OpenCodeでは、指摘を標準エラーへ出力して終了コード2を返します。1行目で編集適用済みと対応方針を伝え(Codexでは元出力が置き換わるため)、2行目以降に`jafix check`と同じ書式で指摘を並べます(同範囲の指摘は1件に集約)。対象行判定やI/O失敗が併発した場合は指摘の後に理由を出力します。

指摘に表示するパスは、入力JSONの`cwd`配下ならそこからの相対パス、それ以外は絶対パスです。

```text
jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい
docs/t.md:2:1: [custom.pattern] 「照合」: AIが多用する語
```

同じ行を再編集すると再び指摘対象になります。終了コード1は利用者へ失敗を表示し、agentの作業は継続します。

| 終了コード | 意味 |
| --- | --- |
| 0 | 指摘なし、またはAntigravityにJSONで結果を返した場合 |
| 1 | 指摘なし。入力JSON不正、設定不正、対象行決定不可、I/O失敗のいずれか(理由は標準エラー) |
| 2 | Antigravity以外で対象行に指摘が1件以上ある(指摘と、あればエラー理由を標準エラーに出力) |

対象行を決められない場合、該当ファイルを変更せず、ほかのファイルを処理します。たとえば、差分がない場合や、Codexのパッチの位置を特定できない場合です。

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
