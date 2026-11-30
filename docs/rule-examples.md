---
outline: 2
---

<!-- このファイルは scripts/rule-examples.mjs が docs/rule-examples/examples.json から生成する。直接編集しない -->

# ルールの例

このページは、ルールが文章をどう変えるかを、ルールごとの画像で示します。画像は、例文を実際の `jafix` に渡した結果から作っています。ルールの種類と初期状態は[ルール一覧](./rules.md)で確認できます。
画像の配色は、サイトで選んだ外観に合わせて切り替わります。

## 画像の見方 {#legend}

画像は、上から順に、ルールIDと種類、例文、指摘の文面を示します。例文には、そのルールだけを有効にした設定を使っています。オプションを変えた例には、その設定を添えています。

- 種類が「修正」の画像は、修正前と修正後の2行です。赤い背景は修正で消える文字、緑の背景は修正で入る文字です
- 種類が「指摘」の画像は、例文だけです。赤い背景は、指摘の対象の語句です
- 底の開いた箱の形は、空白です。空白は見えないので、形に置き換えています
- `U+200B` のような枠は、表示されない文字です。枠の中は、その文字のコードポイントです
- `↵` は改行です
- 下の段は、`jafix check` が出す文面と、指摘の数です

## jafix独自の修正 {#jafix}

### `fullwidth-paren` {#fullwidth-paren}

<p>
<img class="rule-example-light" src="./rule-examples/fullwidth-paren.svg" alt="fullwidth-paren の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/fullwidth-paren.dark.svg" alt="fullwidth-paren の例" width="720" height="204" loading="lazy">
</p>

### `space-between-ja-and-alnum` {#space-between-ja-and-alnum}

英単語の間の空白は残します。

<p>
<img class="rule-example-light" src="./rule-examples/space-between-ja-and-alnum.svg" alt="space-between-ja-and-alnum の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/space-between-ja-and-alnum.dark.svg" alt="space-between-ja-and-alnum の例" width="720" height="204" loading="lazy">
</p>

### `space-between-ja-and-paren` {#space-between-ja-and-paren}

<p>
<img class="rule-example-light" src="./rule-examples/space-between-ja-and-paren.svg" alt="space-between-ja-and-paren の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/space-between-ja-and-paren.dark.svg" alt="space-between-ja-and-paren の例" width="720" height="204" loading="lazy">
</p>

## 日本語の技術文書 {#technical-writing}

### `sentence-length` {#sentence-length}

<p>
<img class="rule-example-light" src="./rule-examples/sentence-length.svg" alt="sentence-length の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/sentence-length.dark.svg" alt="sentence-length の例" width="720" height="192" loading="lazy">
</p>

この例の設定は、次のとおりです。

```toml
[builtin]
sentence-length = { max = 30 }
```

### `max-comma` {#max-comma}

<p>
<img class="rule-example-light" src="./rule-examples/max-comma.svg" alt="max-comma の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-comma.dark.svg" alt="max-comma の例" width="720" height="156" loading="lazy">
</p>

### `max-kanji-continuous-len` {#max-kanji-continuous-len}

<p>
<img class="rule-example-light" src="./rule-examples/max-kanji-continuous-len.svg" alt="max-kanji-continuous-len の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-kanji-continuous-len.dark.svg" alt="max-kanji-continuous-len の例" width="720" height="156" loading="lazy">
</p>

### `arabic-kanji-numbers` {#arabic-kanji-numbers}

<p>
<img class="rule-example-light" src="./rule-examples/arabic-kanji-numbers.svg" alt="arabic-kanji-numbers の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/arabic-kanji-numbers.dark.svg" alt="arabic-kanji-numbers の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-mixed-period` {#ja-no-mixed-period}

箇条書きの項目は、句点がなくても指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-mixed-period.svg" alt="ja-no-mixed-period の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-mixed-period.dark.svg" alt="ja-no-mixed-period の例" width="720" height="228" loading="lazy">
</p>

### `no-nfd` {#no-nfd}

<p>
<img class="rule-example-light" src="./rule-examples/no-nfd.svg" alt="no-nfd の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-nfd.dark.svg" alt="no-nfd の例" width="720" height="204" loading="lazy">
</p>

### `no-invalid-control-character` {#no-invalid-control-character}

<p>
<img class="rule-example-light" src="./rule-examples/no-invalid-control-character.svg" alt="no-invalid-control-character の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-invalid-control-character.dark.svg" alt="no-invalid-control-character の例" width="720" height="204" loading="lazy">
</p>

### `no-zero-width-spaces` {#no-zero-width-spaces}

<p>
<img class="rule-example-light" src="./rule-examples/no-zero-width-spaces.svg" alt="no-zero-width-spaces の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-zero-width-spaces.dark.svg" alt="no-zero-width-spaces の例" width="720" height="204" loading="lazy">
</p>

### `no-exclamation-question-mark` {#no-exclamation-question-mark}

URLの中の疑問符は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/no-exclamation-question-mark.svg" alt="no-exclamation-question-mark の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-exclamation-question-mark.dark.svg" alt="no-exclamation-question-mark の例" width="720" height="192" loading="lazy">
</p>

### `no-hankaku-kana` {#no-hankaku-kana}

<p>
<img class="rule-example-light" src="./rule-examples/no-hankaku-kana.svg" alt="no-hankaku-kana の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-hankaku-kana.dark.svg" alt="no-hankaku-kana の例" width="720" height="204" loading="lazy">
</p>

### `ja-unnatural-alphabet` {#ja-unnatural-alphabet}

<p>
<img class="rule-example-light" src="./rule-examples/ja-unnatural-alphabet.svg" alt="ja-unnatural-alphabet の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-unnatural-alphabet.dark.svg" alt="ja-unnatural-alphabet の例" width="720" height="156" loading="lazy">
</p>

### `no-unmatched-pair` {#no-unmatched-pair}

<p>
<img class="rule-example-light" src="./rule-examples/no-unmatched-pair.svg" alt="no-unmatched-pair の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-unmatched-pair.dark.svg" alt="no-unmatched-pair の例" width="720" height="156" loading="lazy">
</p>

### `max-ten` {#max-ten}

名詞を並べる読点は数えません。

<p>
<img class="rule-example-light" src="./rule-examples/max-ten.svg" alt="max-ten の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/max-ten.dark.svg" alt="max-ten の例" width="720" height="192" loading="lazy">
</p>

### `no-doubled-joshi` {#no-doubled-joshi}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-joshi.svg" alt="no-doubled-joshi の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-joshi.dark.svg" alt="no-doubled-joshi の例" width="720" height="192" loading="lazy">
</p>

### `no-doubled-conjunctive-particle-ga` {#no-doubled-conjunctive-particle-ga}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-conjunctive-particle-ga.svg" alt="no-doubled-conjunctive-particle-ga の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-conjunctive-particle-ga.dark.svg" alt="no-doubled-conjunctive-particle-ga の例" width="720" height="156" loading="lazy">
</p>

### `no-doubled-conjunction` {#no-doubled-conjunction}

<p>
<img class="rule-example-light" src="./rule-examples/no-doubled-conjunction.svg" alt="no-doubled-conjunction の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-doubled-conjunction.dark.svg" alt="no-doubled-conjunction の例" width="720" height="192" loading="lazy">
</p>

### `no-mix-dearu-desumasu` {#no-mix-dearu-desumasu}

<p>
<img class="rule-example-light" src="./rule-examples/no-mix-dearu-desumasu.svg" alt="no-mix-dearu-desumasu の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-mix-dearu-desumasu.dark.svg" alt="no-mix-dearu-desumasu の例" width="720" height="156" loading="lazy">
</p>

### `no-double-negative-ja` {#no-double-negative-ja}

<p>
<img class="rule-example-light" src="./rule-examples/no-double-negative-ja.svg" alt="no-double-negative-ja の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-double-negative-ja.dark.svg" alt="no-double-negative-ja の例" width="720" height="156" loading="lazy">
</p>

### `no-dropping-the-ra` {#no-dropping-the-ra}

<p>
<img class="rule-example-light" src="./rule-examples/no-dropping-the-ra.svg" alt="no-dropping-the-ra の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-dropping-the-ra.dark.svg" alt="no-dropping-the-ra の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-weak-phrase` {#ja-no-weak-phrase}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-weak-phrase.svg" alt="ja-no-weak-phrase の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-weak-phrase.dark.svg" alt="ja-no-weak-phrase の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-successive-word` {#ja-no-successive-word}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-successive-word.svg" alt="ja-no-successive-word の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-successive-word.dark.svg" alt="ja-no-successive-word の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-abusage` {#ja-no-abusage}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-abusage.svg" alt="ja-no-abusage の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-abusage.dark.svg" alt="ja-no-abusage の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-redundant-expression` {#ja-no-redundant-expression}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-redundant-expression.svg" alt="ja-no-redundant-expression の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-redundant-expression.dark.svg" alt="ja-no-redundant-expression の例" width="720" height="192" loading="lazy">
</p>

## AIが多用する書き方 {#ai-writing}

### `no-ai-list-formatting` {#no-ai-list-formatting}

太字だけで、コロンの付かない項目は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-list-formatting.svg" alt="no-ai-list-formatting の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-list-formatting.dark.svg" alt="no-ai-list-formatting の例" width="720" height="192" loading="lazy">
</p>

### `no-ai-hype-expressions` {#no-ai-hype-expressions}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-hype-expressions.svg" alt="no-ai-hype-expressions の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-hype-expressions.dark.svg" alt="no-ai-hype-expressions の例" width="720" height="156" loading="lazy">
</p>

### `no-ai-emphasis-patterns` {#no-ai-emphasis-patterns}

絵文字の付かない太字は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-emphasis-patterns.svg" alt="no-ai-emphasis-patterns の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-emphasis-patterns.dark.svg" alt="no-ai-emphasis-patterns の例" width="720" height="228" loading="lazy">
</p>

### `no-ai-colon-continuation` {#no-ai-colon-continuation}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-colon-continuation.svg" alt="no-ai-colon-continuation の例" width="720" height="300" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-colon-continuation.dark.svg" alt="no-ai-colon-continuation の例" width="720" height="300" loading="lazy">
</p>

### `ai-tech-writing-guideline` {#ai-tech-writing-guideline}

<p>
<img class="rule-example-light" src="./rule-examples/ai-tech-writing-guideline.svg" alt="ai-tech-writing-guideline の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ai-tech-writing-guideline.dark.svg" alt="ai-tech-writing-guideline の例" width="720" height="156" loading="lazy">
</p>

### `no-ai-words` {#no-ai-words}

<p>
<img class="rule-example-light" src="./rule-examples/no-ai-words.svg" alt="no-ai-words の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-ai-words.dark.svg" alt="no-ai-words の例" width="720" height="156" loading="lazy">
</p>

### `no-short-topic-comma` {#no-short-topic-comma}

主題が6文字以上のときは指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/no-short-topic-comma.svg" alt="no-short-topic-comma の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-short-topic-comma.dark.svg" alt="no-short-topic-comma の例" width="720" height="192" loading="lazy">
</p>

## yomiyasu由来のルール {#yomiyasu}

### `yomiyasu-bold-not-rendered` {#yomiyasu-bold-not-rendered}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-bold-not-rendered.svg" alt="yomiyasu-bold-not-rendered の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-bold-not-rendered.dark.svg" alt="yomiyasu-bold-not-rendered の例" width="720" height="204" loading="lazy">
</p>

### `yomiyasu-instruction-residue` {#yomiyasu-instruction-residue}

参照先のリンクが続く除外は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-instruction-residue.svg" alt="yomiyasu-instruction-residue の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-instruction-residue.dark.svg" alt="yomiyasu-instruction-residue の例" width="720" height="228" loading="lazy">
</p>

### `yomiyasu-chat-response` {#yomiyasu-chat-response}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-chat-response.svg" alt="yomiyasu-chat-response の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-chat-response.dark.svg" alt="yomiyasu-chat-response の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-meta-filler` {#yomiyasu-meta-filler}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-meta-filler.svg" alt="yomiyasu-meta-filler の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-meta-filler.dark.svg" alt="yomiyasu-meta-filler の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-summary-restatement` {#yomiyasu-summary-restatement}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-summary-restatement.svg" alt="yomiyasu-summary-restatement の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-summary-restatement.dark.svg" alt="yomiyasu-summary-restatement の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-meta-intro` {#yomiyasu-meta-intro}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-meta-intro.svg" alt="yomiyasu-meta-intro の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-meta-intro.dark.svg" alt="yomiyasu-meta-intro の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-count-declaration` {#yomiyasu-count-declaration}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-count-declaration.svg" alt="yomiyasu-count-declaration の例" width="720" height="300" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-count-declaration.dark.svg" alt="yomiyasu-count-declaration の例" width="720" height="300" loading="lazy">
</p>

### `yomiyasu-ai-phrase` {#yomiyasu-ai-phrase}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-ai-phrase.svg" alt="yomiyasu-ai-phrase の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-ai-phrase.dark.svg" alt="yomiyasu-ai-phrase の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-placeholder-residue` {#yomiyasu-placeholder-residue}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-placeholder-residue.svg" alt="yomiyasu-placeholder-residue の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-placeholder-residue.dark.svg" alt="yomiyasu-placeholder-residue の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-short-mochiron` {#yomiyasu-short-mochiron}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-short-mochiron.svg" alt="yomiyasu-short-mochiron の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-short-mochiron.dark.svg" alt="yomiyasu-short-mochiron の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-say-hedge` {#yomiyasu-say-hedge}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-say-hedge.svg" alt="yomiyasu-say-hedge の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-say-hedge.dark.svg" alt="yomiyasu-say-hedge の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-fragment-run` {#yomiyasu-fragment-run}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-fragment-run.svg" alt="yomiyasu-fragment-run の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-fragment-run.dark.svg" alt="yomiyasu-fragment-run の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-cleft-list-ending` {#yomiyasu-cleft-list-ending}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-cleft-list-ending.svg" alt="yomiyasu-cleft-list-ending の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-cleft-list-ending.dark.svg" alt="yomiyasu-cleft-list-ending の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-copy-comma-noun` {#yomiyasu-copy-comma-noun}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-copy-comma-noun.svg" alt="yomiyasu-copy-comma-noun の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-copy-comma-noun.dark.svg" alt="yomiyasu-copy-comma-noun の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-bare-verb-chain` {#yomiyasu-bare-verb-chain}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-bare-verb-chain.svg" alt="yomiyasu-bare-verb-chain の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-bare-verb-chain.dark.svg" alt="yomiyasu-bare-verb-chain の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-dash-decoration` {#yomiyasu-dash-decoration}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-decoration.svg" alt="yomiyasu-dash-decoration の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-decoration.dark.svg" alt="yomiyasu-dash-decoration の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-dash-insertion` {#yomiyasu-dash-insertion}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-insertion.svg" alt="yomiyasu-dash-insertion の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-insertion.dark.svg" alt="yomiyasu-dash-insertion の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-dash-list-ending` {#yomiyasu-dash-list-ending}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-dash-list-ending.svg" alt="yomiyasu-dash-list-ending の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-dash-list-ending.dark.svg" alt="yomiyasu-dash-list-ending の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-emoji-prohibited` {#yomiyasu-emoji-prohibited}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-emoji-prohibited.svg" alt="yomiyasu-emoji-prohibited の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-emoji-prohibited.dark.svg" alt="yomiyasu-emoji-prohibited の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-renyo-noun` {#yomiyasu-renyo-noun}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-renyo-noun.svg" alt="yomiyasu-renyo-noun の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-renyo-noun.dark.svg" alt="yomiyasu-renyo-noun の例" width="720" height="156" loading="lazy">
</p>

### `yomiyasu-slop-vocabulary` {#yomiyasu-slop-vocabulary}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-slop-vocabulary.svg" alt="yomiyasu-slop-vocabulary の例" width="720" height="192" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-slop-vocabulary.dark.svg" alt="yomiyasu-slop-vocabulary の例" width="720" height="192" loading="lazy">
</p>

### `yomiyasu-katakana-term` {#yomiyasu-katakana-term}

<p>
<img class="rule-example-light" src="./rule-examples/yomiyasu-katakana-term.svg" alt="yomiyasu-katakana-term の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/yomiyasu-katakana-term.dark.svg" alt="yomiyasu-katakana-term の例" width="720" height="156" loading="lazy">
</p>

## 空白と字種 {#spacing}

### `ja-nakaguro-or-halfwidth-space-between-katakana` {#ja-nakaguro-or-halfwidth-space-between-katakana}

<p>
<img class="rule-example-light" src="./rule-examples/ja-nakaguro-or-halfwidth-space-between-katakana.svg" alt="ja-nakaguro-or-halfwidth-space-between-katakana の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-nakaguro-or-halfwidth-space-between-katakana.dark.svg" alt="ja-nakaguro-or-halfwidth-space-between-katakana の例" width="720" height="156" loading="lazy">
</p>

### `ja-no-space-around-parentheses` {#ja-no-space-around-parentheses}

半角の丸括弧は対象にしません。

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-around-parentheses.svg" alt="ja-no-space-around-parentheses の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-around-parentheses.dark.svg" alt="ja-no-space-around-parentheses の例" width="720" height="204" loading="lazy">
</p>

### `ja-no-space-around-slash` {#ja-no-space-around-slash}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-around-slash.svg" alt="ja-no-space-around-slash の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-around-slash.dark.svg" alt="ja-no-space-around-slash の例" width="720" height="204" loading="lazy">
</p>

### `ja-no-space-between-full-width` {#ja-no-space-between-full-width}

<p>
<img class="rule-example-light" src="./rule-examples/ja-no-space-between-full-width.svg" alt="ja-no-space-between-full-width の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-no-space-between-full-width.dark.svg" alt="ja-no-space-between-full-width の例" width="720" height="204" loading="lazy">
</p>

### `ja-space-between-half-and-full-width` {#ja-space-between-half-and-full-width}

英単語の間の空白は残します。

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-between-half-and-full-width.svg" alt="ja-space-between-half-and-full-width の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-between-half-and-full-width.dark.svg" alt="ja-space-between-half-and-full-width の例" width="720" height="204" loading="lazy">
</p>

### `ja-space-after-exclamation` {#ja-space-after-exclamation}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-after-exclamation.svg" alt="ja-space-after-exclamation の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-after-exclamation.dark.svg" alt="ja-space-after-exclamation の例" width="720" height="156" loading="lazy">
</p>

### `ja-space-after-question` {#ja-space-after-question}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-after-question.svg" alt="ja-space-after-question の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-after-question.dark.svg" alt="ja-space-after-question の例" width="720" height="156" loading="lazy">
</p>

### `ja-space-around-code` {#ja-space-around-code}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-code.svg" alt="ja-space-around-code の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-code.dark.svg" alt="ja-space-around-code の例" width="720" height="204" loading="lazy">
</p>

### `ja-space-around-emphasis` {#ja-space-around-emphasis}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-emphasis.svg" alt="ja-space-around-emphasis の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-emphasis.dark.svg" alt="ja-space-around-emphasis の例" width="720" height="204" loading="lazy">
</p>

### `ja-space-around-link` {#ja-space-around-link}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-link.svg" alt="ja-space-around-link の例" width="720" height="240" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-link.dark.svg" alt="ja-space-around-link の例" width="720" height="240" loading="lazy">
</p>

### `ja-space-around-strong` {#ja-space-around-strong}

<p>
<img class="rule-example-light" src="./rule-examples/ja-space-around-strong.svg" alt="ja-space-around-strong の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-space-around-strong.dark.svg" alt="ja-space-around-strong の例" width="720" height="204" loading="lazy">
</p>

### `no-mixed-zenkaku-and-hankaku-alphabet` {#no-mixed-zenkaku-and-hankaku-alphabet}

<p>
<img class="rule-example-light" src="./rule-examples/no-mixed-zenkaku-and-hankaku-alphabet.svg" alt="no-mixed-zenkaku-and-hankaku-alphabet の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-mixed-zenkaku-and-hankaku-alphabet.dark.svg" alt="no-mixed-zenkaku-and-hankaku-alphabet の例" width="720" height="204" loading="lazy">
</p>

### `no-kangxi-radicals` {#no-kangxi-radicals}

見た目は同じでも、文字のコードは別です。

<p>
<img class="rule-example-light" src="./rule-examples/no-kangxi-radicals.svg" alt="no-kangxi-radicals の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-kangxi-radicals.dark.svg" alt="no-kangxi-radicals の例" width="720" height="204" loading="lazy">
</p>

## 日本語標準スタイルガイド: 文体と句読点 {#jtf-prose}

### `1.1.1.本文` {#1.1.1}

少ないほうの文体を指摘します。

<p>
<img class="rule-example-light" src="./rule-examples/1.1.1.svg" alt="1.1.1.本文 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.1.dark.svg" alt="1.1.1.本文 の例" width="720" height="156" loading="lazy">
</p>

### `1.1.2.見出し` {#1.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.2.svg" alt="1.1.2.見出し の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.2.dark.svg" alt="1.1.2.見出し の例" width="720" height="228" loading="lazy">
</p>

### `1.1.3.箇条書き` {#1.1.3}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.3.svg" alt="1.1.3.箇条書き の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.3.dark.svg" alt="1.1.3.箇条書き の例" width="720" height="228" loading="lazy">
</p>

### `1.1.5.図表のキャプション` {#1.1.5}

<p>
<img class="rule-example-light" src="./rule-examples/1.1.5.svg" alt="1.1.5.図表のキャプション の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.1.5.dark.svg" alt="1.1.5.図表のキャプション の例" width="720" height="228" loading="lazy">
</p>

### `1.2.1.句点(。)と読点(、)` {#1.2.1}

<p>
<img class="rule-example-light" src="./rule-examples/1.2.1.svg" alt="1.2.1.句点(。)と読点(、) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.2.1.dark.svg" alt="1.2.1.句点(。)と読点(、) の例" width="720" height="156" loading="lazy">
</p>

### `1.2.2.ピリオド(.)とカンマ(,)` {#1.2.2}

<p>
<img class="rule-example-light" src="./rule-examples/1.2.2.svg" alt="1.2.2.ピリオド(.)とカンマ(,) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/1.2.2.dark.svg" alt="1.2.2.ピリオド(.)とカンマ(,) の例" width="720" height="156" loading="lazy">
</p>

## 日本語標準スタイルガイド: 文字と用語の表記 {#jtf-characters}

### `2.1.2.漢字` {#2.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.2.svg" alt="2.1.2.漢字 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.2.dark.svg" alt="2.1.2.漢字 の例" width="720" height="156" loading="lazy">
</p>

### `2.1.5.カタカナ` {#2.1.5}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.5.svg" alt="2.1.5.カタカナ の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.5.dark.svg" alt="2.1.5.カタカナ の例" width="720" height="204" loading="lazy">
</p>

### `2.1.6.カタカナの長音` {#2.1.6}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.6.svg" alt="2.1.6.カタカナの長音 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.6.dark.svg" alt="2.1.6.カタカナの長音 の例" width="720" height="156" loading="lazy">
</p>

### `2.1.8.算用数字` {#2.1.8}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.8.svg" alt="2.1.8.算用数字 の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.8.dark.svg" alt="2.1.8.算用数字 の例" width="720" height="204" loading="lazy">
</p>

### `2.1.9.アルファベット` {#2.1.9}

<p>
<img class="rule-example-light" src="./rule-examples/2.1.9.svg" alt="2.1.9.アルファベット の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.9.dark.svg" alt="2.1.9.アルファベット の例" width="720" height="204" loading="lazy">
</p>

### `2.1.10.算用数字の位取りの表記` {#2.1.10}

千の位の区切りのカンマは指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/2.1.10.svg" alt="2.1.10.算用数字の位取りの表記 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.1.10.dark.svg" alt="2.1.10.算用数字の位取りの表記 の例" width="720" height="156" loading="lazy">
</p>

### `2.2.1.ひらがなと漢字の使い分け` {#2.2.1}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.1.svg" alt="2.2.1.ひらがなと漢字の使い分け の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.1.dark.svg" alt="2.2.1.ひらがなと漢字の使い分け の例" width="720" height="156" loading="lazy">
</p>

### `2.2.2.算用数字と漢数字の使い分け` {#2.2.2}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.2.svg" alt="2.2.2.算用数字と漢数字の使い分け の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.2.dark.svg" alt="2.2.2.算用数字と漢数字の使い分け の例" width="720" height="156" loading="lazy">
</p>

### `2.2.3.一部の助数詞の表記` {#2.2.3}

<p>
<img class="rule-example-light" src="./rule-examples/2.2.3.svg" alt="2.2.3.一部の助数詞の表記 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/2.2.3.dark.svg" alt="2.2.3.一部の助数詞の表記 の例" width="720" height="156" loading="lazy">
</p>

## 日本語標準スタイルガイド: 空白 {#jtf-spacing}

### `3.1.1.全角文字と半角文字の間` {#3.1.1}

英単語の間の空白は残します。

<p>
<img class="rule-example-light" src="./rule-examples/3.1.1.svg" alt="3.1.1.全角文字と半角文字の間 の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.1.1.dark.svg" alt="3.1.1.全角文字と半角文字の間 の例" width="720" height="204" loading="lazy">
</p>

### `3.1.2.全角文字どうし` {#3.1.2}

<p>
<img class="rule-example-light" src="./rule-examples/3.1.2.svg" alt="3.1.2.全角文字どうし の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.1.2.dark.svg" alt="3.1.2.全角文字どうし の例" width="720" height="204" loading="lazy">
</p>

### `3.2.カタカナ語間のスペースの有無` {#3.2}

<p>
<img class="rule-example-light" src="./rule-examples/3.2.svg" alt="3.2.カタカナ語間のスペースの有無 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.2.dark.svg" alt="3.2.カタカナ語間のスペースの有無 の例" width="720" height="156" loading="lazy">
</p>

### `3.3.かっこ類と隣接する文字の間のスペースの有無` {#3.3}

設定を変えなければ、半角の丸括弧の外側の空白は残します。

<p>
<img class="rule-example-light" src="./rule-examples/3.3.svg" alt="3.3.かっこ類と隣接する文字の間のスペースの有無 の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/3.3.dark.svg" alt="3.3.かっこ類と隣接する文字の間のスペースの有無 の例" width="720" height="204" loading="lazy">
</p>

## 日本語標準スタイルガイド: 記号と括弧 {#jtf-punctuation}

### `4.1.1.句点(。)` {#4.1.1}

括弧の外の句点は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/4.1.1.svg" alt="4.1.1.句点(。) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.1.1.dark.svg" alt="4.1.1.句点(。) の例" width="720" height="156" loading="lazy">
</p>

### `4.1.3.ピリオド(.)、カンマ(,)` {#4.1.3}

<p>
<img class="rule-example-light" src="./rule-examples/4.1.3.svg" alt="4.1.3.ピリオド(.)、カンマ(,) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.1.3.dark.svg" alt="4.1.3.ピリオド(.)、カンマ(,) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.1.感嘆符(！)` {#4.2.1}

英語の直後の感嘆符は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/4.2.1.svg" alt="4.2.1.感嘆符(！) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.1.dark.svg" alt="4.2.1.感嘆符(！) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.2.疑問符(？)` {#4.2.2}

英語の直後の疑問符は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/4.2.2.svg" alt="4.2.2.疑問符(？) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.2.dark.svg" alt="4.2.2.疑問符(？) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.4.中黒(・)` {#4.2.4}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.4.svg" alt="4.2.4.中黒(・) の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.4.dark.svg" alt="4.2.4.中黒(・) の例" width="720" height="204" loading="lazy">
</p>

### `4.2.5.波線(〜)` {#4.2.5}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.5.svg" alt="4.2.5.波線(〜) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.5.dark.svg" alt="4.2.5.波線(〜) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.6.ハイフン(-)` {#4.2.6}

英数字どうしをつなぐハイフンは指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/4.2.6.svg" alt="4.2.6.ハイフン(-) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.6.dark.svg" alt="4.2.6.ハイフン(-) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.7.コロン(：)` {#4.2.7}

URLの中のコロンは指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/4.2.7.svg" alt="4.2.7.コロン(：) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.7.dark.svg" alt="4.2.7.コロン(：) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.8.セミコロン(;)` {#4.2.8}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.8.svg" alt="4.2.8.セミコロン(;) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.8.dark.svg" alt="4.2.8.セミコロン(;) の例" width="720" height="156" loading="lazy">
</p>

### `4.2.9.ダッシュ(-)` {#4.2.9}

<p>
<img class="rule-example-light" src="./rule-examples/4.2.9.svg" alt="4.2.9.ダッシュ(-) の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.2.9.dark.svg" alt="4.2.9.ダッシュ(-) の例" width="720" height="156" loading="lazy">
</p>

### `4.3.1.丸かっこ（）` {#4.3.1}

<p>
<img class="rule-example-light" src="./rule-examples/4.3.1.svg" alt="4.3.1.丸かっこ（） の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.1.dark.svg" alt="4.3.1.丸かっこ（） の例" width="720" height="156" loading="lazy">
</p>

### `4.3.2.大かっこ［］` {#4.3.2}

<p>
<img class="rule-example-light" src="./rule-examples/4.3.2.svg" alt="4.3.2.大かっこ［］ の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.2.dark.svg" alt="4.3.2.大かっこ［］ の例" width="720" height="156" loading="lazy">
</p>

### `4.3.3.かぎかっこ「」` {#4.3.3}

対になったかぎ括弧は指摘せず、閉じていないかぎ括弧だけを指摘します。

<p>
<img class="rule-example-light" src="./rule-examples/4.3.3.svg" alt="4.3.3.かぎかっこ「」 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.3.dark.svg" alt="4.3.3.かぎかっこ「」 の例" width="720" height="156" loading="lazy">
</p>

### `4.3.4.二重かぎかっこ『』` {#4.3.4}

対になった二重かぎ括弧は指摘せず、閉じていない二重かぎ括弧だけを指摘します。

<p>
<img class="rule-example-light" src="./rule-examples/4.3.4.svg" alt="4.3.4.二重かぎかっこ『』 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.4.dark.svg" alt="4.3.4.二重かぎかっこ『』 の例" width="720" height="156" loading="lazy">
</p>

### `4.3.5.二重引用符` {#4.3.5}

引用符の数が奇数のときだけ、対にならない1つを指摘します。

<p>
<img class="rule-example-light" src="./rule-examples/4.3.5.svg" alt="4.3.5.二重引用符 の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.5.dark.svg" alt="4.3.5.二重引用符 の例" width="720" height="156" loading="lazy">
</p>

### `4.3.6.中かっこ{ }` {#4.3.6}

対になった波括弧は指摘せず、閉じていない波括弧だけを指摘します。

<p>
<img class="rule-example-light" src="./rule-examples/4.3.6.svg" alt="4.3.6.中かっこ{ } の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.6.dark.svg" alt="4.3.6.中かっこ{ } の例" width="720" height="156" loading="lazy">
</p>

### `4.3.7.山かっこ<>` {#4.3.7}

矢印や比較の記号は、山かっことして数えません。

<p>
<img class="rule-example-light" src="./rule-examples/4.3.7.svg" alt="4.3.7.山かっこ&lt;&gt; の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/4.3.7.dark.svg" alt="4.3.7.山かっこ&lt;&gt; の例" width="720" height="156" loading="lazy">
</p>

## ひらがな、さ入れ言葉、同義語 {#japanese-wording}

### `ja-hiragana-hojodoushi` {#ja-hiragana-hojodoushi}

補助動詞ではない「頂きました」は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-hojodoushi.svg" alt="ja-hiragana-hojodoushi の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-hojodoushi.dark.svg" alt="ja-hiragana-hojodoushi の例" width="720" height="156" loading="lazy">
</p>

### `ja-hiragana-keishikimeishi` {#ja-hiragana-keishikimeishi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-keishikimeishi.svg" alt="ja-hiragana-keishikimeishi の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-keishikimeishi.dark.svg" alt="ja-hiragana-keishikimeishi の例" width="720" height="156" loading="lazy">
</p>

### `ja-keishikimeishi` {#ja-keishikimeishi}

「うえ」の指摘は設定で外しているので、「上」は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/ja-keishikimeishi.svg" alt="ja-keishikimeishi の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-keishikimeishi.dark.svg" alt="ja-keishikimeishi の例" width="720" height="156" loading="lazy">
</p>

この例の設定は、次のとおりです。

```toml
[builtin]
ja-keishikimeishi = { detection_ue = false }
```

### `ja-hiragana-fukushi` {#ja-hiragana-fukushi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-fukushi.svg" alt="ja-hiragana-fukushi の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-fukushi.dark.svg" alt="ja-hiragana-fukushi の例" width="720" height="156" loading="lazy">
</p>

### `ja-hiragana-daimeishi` {#ja-hiragana-daimeishi}

<p>
<img class="rule-example-light" src="./rule-examples/ja-hiragana-daimeishi.svg" alt="ja-hiragana-daimeishi の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/ja-hiragana-daimeishi.dark.svg" alt="ja-hiragana-daimeishi の例" width="720" height="156" loading="lazy">
</p>

### `@textlint-ja/no-insert-dropping-sa` {#textlint-ja-no-insert-dropping-sa}

<p>
<img class="rule-example-light" src="./rule-examples/textlint-ja-no-insert-dropping-sa.svg" alt="@textlint-ja/no-insert-dropping-sa の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-ja-no-insert-dropping-sa.dark.svg" alt="@textlint-ja/no-insert-dropping-sa の例" width="720" height="156" loading="lazy">
</p>

### `@textlint-ja/no-synonyms` {#textlint-ja-no-synonyms}

<p>
<img class="rule-example-light" src="./rule-examples/textlint-ja-no-synonyms.svg" alt="@textlint-ja/no-synonyms の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-ja-no-synonyms.dark.svg" alt="@textlint-ja/no-synonyms の例" width="720" height="156" loading="lazy">
</p>

## 言語を問わない確認 {#general}

### `no-todo` {#no-todo}

完了したタスクは指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/no-todo.svg" alt="no-todo の例" width="720" height="228" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/no-todo.dark.svg" alt="no-todo の例" width="720" height="228" loading="lazy">
</p>

### `date-weekday-mismatch` {#date-weekday-mismatch}

曜日が合う日付は指摘しません。

<p>
<img class="rule-example-light" src="./rule-examples/date-weekday-mismatch.svg" alt="date-weekday-mismatch の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/date-weekday-mismatch.dark.svg" alt="date-weekday-mismatch の例" width="720" height="156" loading="lazy">
</p>

## 英語の綴りと表現 {#english}

### `terminology` {#terminology}

組み込みの辞書だけに当たる語は、直さずに指摘だけを出します。

<p>
<img class="rule-example-light" src="./rule-examples/terminology.svg" alt="terminology の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/terminology.dark.svg" alt="terminology の例" width="720" height="204" loading="lazy">
</p>

この例の設定は、次のとおりです。

```toml
[builtin]
terminology = { terms = [['front[- ]end(\w*)', 'frontend$1']] }
```

### `spelling` {#spelling}

<p>
<img class="rule-example-light" src="./rule-examples/spelling.svg" alt="spelling の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/spelling.dark.svg" alt="spelling の例" width="720" height="156" loading="lazy">
</p>

### `common-misspellings` {#common-misspellings}

<p>
<img class="rule-example-light" src="./rule-examples/common-misspellings.svg" alt="common-misspellings の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/common-misspellings.dark.svg" alt="common-misspellings の例" width="720" height="156" loading="lazy">
</p>

### `write-good` {#write-good}

<p>
<img class="rule-example-light" src="./rule-examples/write-good.svg" alt="write-good の例" width="720" height="156" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/write-good.dark.svg" alt="write-good の例" width="720" height="156" loading="lazy">
</p>

## 利用者の置き換えとfilter {#custom-rules-and-filters}

### `prh` {#prh}

<p>
<img class="rule-example-light" src="./rule-examples/prh.svg" alt="prh の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/prh.dark.svg" alt="prh の例" width="720" height="204" loading="lazy">
</p>

この例の設定は、次のとおりです。

```toml
[builtin]
prh = { ruleContents = ['''
rules:
  - expected: 利用者
    pattern: /ユーザー?/
'''] }
```

### `@textlint-rule/pattern` {#textlint-rule-pattern}

年の無い日付は、パターンに当たらないので直しません。

<p>
<img class="rule-example-light" src="./rule-examples/textlint-rule-pattern.svg" alt="@textlint-rule/pattern の例" width="720" height="204" loading="lazy">
<img class="rule-example-dark" src="./rule-examples/textlint-rule-pattern.dark.svg" alt="@textlint-rule/pattern の例" width="720" height="204" loading="lazy">
</p>

この例の設定は、次のとおりです。

```toml
[builtin]
"@textlint-rule/pattern" = { patterns = [{ message = "日付はYYYY-MM-DDで書く", pattern = '/(\d{4})/(\d{2})/(\d{2})/', replace = "$1-$2-$3" }] }
```

## 例の無いルール {#skipped}

次のルールは、1つの例文では示せないので、画像がありません。

- `4.3.8.一重引用符`: presetのキーを設定に書けるようにIDだけを持つルールで、どの例文にも指摘を出しません。
- `no-dead-link`: リンク先を調べるルールは標準入力の本文には適用されず、例文は標準入力から渡すので、指摘を出せません。
