---
aside: false
---

<script setup>
import ConfigBuilder from './.vitepress/theme/ConfigBuilder.vue'
</script>

# 設定ファイルを作る

## 会話履歴から設定案を作る {#ai-prompt}

過去の会話を参照できるAIに、次のプロンプトを貼り付けると、文章の好みに合わせた設定案を作れます。

```text
参照できる過去の会話と以下の資料をもとに、私の文章の好みに
合うjafixの設定をTOMLで提案してください。

設定 https://mjunya.com/jafix/configuration
ルール一覧 https://mjunya.com/jafix/rules
ルールのオプション https://mjunya.com/jafix/rule-options
```

## 画面でルールを選ぶ {#select-rules}

presetやルールを選ぶとTOMLプレビューが更新されます。TOMLを設定ファイルに貼り付けるか、ダウンロードしたファイルを選んだ保存先に置いてください。
「ルールの表示」で一覧を有効または無効なルールに絞れます。

<ConfigBuilder />

設定を保存したあと、対象ファイルのあるプロジェクトで `jafix rules` を実行すると有効なルールを確認できます。辞書の書き方は、[ルールのオプション](./rule-options.md)の該当するルールの節にあります。
