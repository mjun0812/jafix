use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::no_synonyms::{MAX_HEADWORD_TOKENS, spelling_groups};
use crate::morph::Token;

/// 集計と生成した辞書が共通して使う語の区切り。
pub(crate) fn noun_terms<'a, 'text>(
    text: &'text str,
    tokens: &'a [Token<'text>],
) -> impl Iterator<Item = (Range<usize>, &'a [Token<'text>])> {
    static JAPANESE_WORD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ーA-Za-z0-9Ａ-Ｚａ-ｚ０-９]+$")
            .unwrap()
    });
    let mut rest = tokens;
    std::iter::from_fn(move || {
        while let Some(first) = rest.first() {
            let adjacent = rest.iter().zip(
                std::iter::once(first.range.start).chain(rest.iter().map(|token| token.range.end)),
            );
            let noun_len = adjacent
                .clone()
                .take_while(|(token, previous_end)| {
                    token.range.start == *previous_end && noun_part(token)
                })
                .count();

            // IPADICが別々の語に分ける辞書見出しも、名詞として使われている文脈では1語にする。
            let registered_len = adjacent
                .take(MAX_HEADWORD_TOKENS)
                .take_while(|(token, previous_end)| {
                    token.range.start == *previous_end && (noun_part(token) || token.pos == "動詞")
                })
                .enumerate()
                .skip(noun_len.max(1))
                .filter(|&(i, (last, _))| {
                    (last.pos == "名詞" || last.conjugated_form == "連用形")
                        && rest.get(i + 1).is_none_or(|next| {
                            next.range.start != last.range.end
                                || next.pos == "記号"
                                || (next.pos == "助詞" && next.pos_detail_1 != "接続助詞")
                                || (next.pos == "助動詞" && next.basic_form == "だ")
                        })
                        && spelling_groups(&text[first.range.start..last.range.end])
                            .next()
                            .is_some()
                })
                .map(|(i, _)| i + 1)
                .last();

            let len = registered_len.unwrap_or(noun_len);
            let term = &rest[..len];
            rest = &rest[len.max(1)..];
            if let Some(last) = term
                .last()
                .filter(|last| registered_len.is_some() || last.pos == "名詞")
            {
                let range = first.range.start..last.range.end;
                let word = &text[range.clone()];
                if word.chars().any(|c| {
                    !c.is_ascii_alphanumeric()
                        && !matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ' | '０'..='９')
                }) && JAPANESE_WORD.is_match(word)
                {
                    return Some((range, term));
                }
            }
        }
        None
    })
}

fn noun_part(token: &Token<'_>) -> bool {
    token.pos == "名詞" || (token.pos == "接頭詞" && token.pos_detail_1 == "名詞接続")
}
