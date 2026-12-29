---
pageType: home
hero:
  name: jafix
  text: 日本語に特化した高速なtextlint
  tagline: Rust製のバイナリ1つで、文章をチェックして自動修正できます。
  actions:
    - text: クイックスタート
      link: /getting-started/quick-start
    - text: ルール一覧
      link: /rules/
terminal:
  alt: jafix langがREADME.mdの日本語の行を青、英語の行をオレンジで示した端末の画面
benchmark:
  title: textlintとのベンチマーク
  conditions: 2026年12月27日にLinuxで計測したチェックの結果です。同義語の表記揺れを調べるルールは無効です。
  sizeLabel: サイズ
  ratioLabel: 倍率
  ratioUnit: 倍
  link: /internals/benchmark
  linkText: 詳しく見る
features:
  - title: チェックと自動修正
    details: checkは指摘を表示し、fixは修正できる箇所を直して保存します。check --diffはGitで追加・変更した行だけを校正します。
    link: /getting-started/quick-start
  - title: agentのhook
    details: Claude CodeやCodexが追加・変更した行を編集後に自動修正し、残った指摘を返します。
    link: /integrations/hooks
  - title: 表記揺れの集計と辞書出力（未リリース）
    details: jafix variantsで表記ごとの件数と出現箇所を調べ、採用する表記を選んでprh辞書を出力できます。
    link: /guides/custom-rules#variants
  - title: ベースライン（未リリース）
    details: check --write-baselineで今ある指摘を保存し、check --baselineで新規の指摘だけを報告します。
    link: /guides/usage#baseline
  - title: 改稿前後の意味の確認（未リリース）
    details: jafix diffで改稿前後の本文を比べ、数値や条件などが変わった箇所を見直せます。
    link: /guides/usage#meaning-diff
  - title: ソース内の日本語の校正（未リリース）
    details: checkでコメントや静的文字列の指摘を元の行と列で確認し、必要な箇所を手で直します。
    link: /guides/usage#source-prose
---
