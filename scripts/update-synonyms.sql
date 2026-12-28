-- 同義語のグループとグループ内の並びは元のJSONの順を保つ。
CREATE TEMP TABLE original AS
SELECT group_id, position_in_group, item.midashi AS word,
       coalesce(item.vocabularyNumber::VARCHAR, '') AS lexeme,
       CASE WHEN item.hyoukiYure = 'アルファベット表記'
              OR item.ryakusyou = '略語・略称/アルファベット' THEN '1' ELSE '0' END AS alphabet
FROM (
    SELECT row_number() OVER () AS group_id, generate_subscripts(items, 1) AS position_in_group,
           unnest(items) AS item
    FROM read_json('sudachi-synonyms-dictionary.json')
);

-- SudachiDict V1のNormalizedFormは、見出し・品詞情報・読みをカンマでつないだ参照。
-- 活用の違いを表記の揺れとして拾わないよう、活用する語は終止形だけに絞る。
CREATE TEMP TABLE entries AS
WITH words AS (
    SELECT coalesce(Headword, IndexForm) AS word,
           coalesce(split_part(NormalizedForm, ',', 1), Headword, IndexForm) AS norm,
           POS1 AS pos, POS2 AS subpos, ReadingForm AS reading,
           split_part(NormalizedForm, ',', 8) AS norm_reading
    FROM read_csv(['small_lex.csv', 'core_lex.csv'], header = true, all_varchar = true)
    WHERE LeftId <> '-1' AND POS2 <> '固有名詞' AND POS6 IN ('*', '終止形-一般')
)
SELECT *, regexp_replace(word, '[^一-龯々]', '', 'g') AS kanji,
          regexp_replace(norm, '[^一-龯々]', '', 'g') AS norm_kanji
FROM words
WHERE regexp_full_match(word, '[ぁ-ゖァ-ヺー々一-龯・]{2,}')
  AND regexp_full_match(norm, '[ぁ-ゖァ-ヺー々一-龯・]{2,}');

-- 同じ見出しに複数の正規化先がある場合は、文脈なしで決められないので使わない。
CREATE TEMP TABLE unambiguous AS
SELECT word, min(norm) AS norm FROM entries GROUP BY word HAVING count(DISTINCT norm) = 1;

CREATE TEMP TABLE spellings AS
WITH variants AS (
    SELECT e.word, e.norm FROM entries AS e
    JOIN unambiguous AS source ON source.word = e.word
    JOIN unambiguous AS target ON target.word = e.norm AND target.word = target.norm
    WHERE e.word <> e.norm AND ((pos = '名詞' AND subpos = '普通名詞') OR pos = '動詞')
      AND (
          (regexp_full_match(e.word, '[ァ-ヺー・]+') AND regexp_full_match(e.norm, '[ァ-ヺー・]+'))
          OR (reading = norm_reading AND kanji <> '' AND (
              kanji = norm_kanji OR (pos = '名詞' AND kanji = e.word AND norm_kanji = e.norm)
          ))
      )
)
SELECT word, norm FROM variants UNION SELECT norm AS word, norm FROM variants;

-- 既存の同一語彙と2表記以上が重なる組を別に追加すると、同じ箇所を二重に指摘する。
-- 統合先が1つなら不足分だけ足し、複数ならその組を見送る。
CREATE TEMP TABLE matches AS
SELECT norm, group_id, lexeme FROM spellings JOIN original USING (word)
GROUP BY norm, group_id, lexeme HAVING count(DISTINCT word) >= 2;

COPY (
    WITH additions AS (
        SELECT group_id, lexeme, word
        FROM spellings JOIN (
            SELECT norm, min(group_id) AS group_id, min(lexeme) AS lexeme
            FROM matches GROUP BY norm HAVING count(*) = 1
        ) USING (norm)
        EXCEPT SELECT group_id, lexeme, word FROM original
    ), existing AS (
        SELECT group_id, position_in_group, lexeme, alphabet, word FROM original
        UNION ALL
        SELECT group_id, NULL, lexeme, '0', word FROM additions
    ), lines AS (
        SELECT group_id, NULL AS norm,
               string_agg(lexeme || ',' || alphabet || ',' || word, chr(9)
                          ORDER BY position_in_group NULLS LAST, word) AS line
        FROM existing GROUP BY group_id
        UNION ALL
        SELECT NULL, norm, string_agg('1,0,' || word, chr(9) ORDER BY word) AS line
        FROM spellings WHERE norm NOT IN (SELECT norm FROM matches) GROUP BY norm
    )
    SELECT line FROM lines ORDER BY group_id NULLS LAST, norm
) TO 'groups.tsv' (HEADER false, DELIMITER '\x1e', QUOTE '');
