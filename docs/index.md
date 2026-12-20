---
pageType: home
hero:
  name: jafix
  text: 日本語に特化した高速なtextlint
  tagline: Rust製のバイナリ1つで、文章をチェックして自動修正できます。
  actions:
    - theme: brand
      text: クイックスタート
      link: /getting-started/quick-start
    - theme: alt
      text: ルール一覧
      link: /rules/
benchmark:
  title: textlintとのベンチマーク
  sizeLabel: サイズ
  ratioLabel: 倍率
  ratioUnit: 倍
  link: /internals/benchmark
  linkText: 詳細
features:
  - title: チェックと自動修正
    details: checkはファイルを書き換えずに指摘を表示します。fixは修正できる箇所を直して保存します。
    link: /getting-started/quick-start
  - title: 設定なしで使える
    details: 設定ファイルがなくても7ルールが有効です。使うルールはTOMLで選べます。
    link: /guides/configuration
  - title: agentのhook
    details: Claude CodeやCodexが追加・変更した行を編集後に自動修正し、残った指摘を返します。
    link: /guides/agents
---
