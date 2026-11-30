---
aside: false
---

<script setup>
import ConfigBuilder from './.vitepress/theme/ConfigBuilder.vue'
</script>

# 設定ファイルを作る

presetやルールを選ぶと、その場でTOMLに反映されます。TOMLをコピーして設定ファイルに貼り付けるか、ダウンロードしたファイルを選んだ保存先に置いてください。
「ルールの表示」のスイッチで、有効なルールか無効なルールに一覧を絞り込めます。

<ConfigBuilder />

保存後は、対象ファイルのあるプロジェクトで `jafix rules` を実行すると、読み込んだ設定で有効なルールを確認できます。ルールの詳しいオプションと辞書の書き方は、[設定のガイド](./configuration.md)から確認できます。
