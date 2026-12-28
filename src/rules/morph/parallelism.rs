use crate::morph::Token;
use crate::rules::{Report, RuleId};

use super::Analyzed;

pub(super) fn forms(sentence: &Analyzed) -> impl Iterator<Item = Report> {
    sentence.tokens.array_windows().filter_map(|[genitive, first, join, second, verb, nominalizer]| {
        // 「設定と比較する」の「と」は比較対象を表す。名詞を並べる形に読める操作に絞る。
        if genitive.pos_detail_1 != "連体化"
            || first.pos_detail_1 != "サ変接続"
            || join.pos_detail_1 != "並立助詞"
            || !matches!(join.surface, "と" | "や")
            || second.pos_detail_1 != "サ変接続"
            || !matches!(second.surface, "取得" | "保存" | "編集" | "削除" | "登録" | "更新" | "追加")
            || verb.surface != "する"
            || nominalizer.basic_form != "こと"
            || nominalizer.pos_detail_1 != "非自立"
        {
            return None;
        }
        let left = first.surface;
        let right = second.surface;
        let join = join.surface;
        Some(sentence.report_range(
            first.range.start..verb.range.end,
            RuleId::ParallelForms,
            format!("「{left}」と「{right}する」の形がそろっていない。「{left}{join}{right}をする」が候補"),
        ))
    })
}

pub(super) fn missing_tari(sentence: &Analyzed) -> Option<Report> {
    let tokens = sentence.without_sentence_delimiters();
    // 終わりの「たり」「だり」だけを調べ、後半が一つの述語で完結する形に絞る。
    let index = tokens
        .iter()
        .rposition(|t| t.pos_detail_1 == "並立助詞" && matches!(t.surface, "たり" | "だり"))?;
    if index == 0 || tokens[index - 1].pos != "動詞" {
        return None;
    }
    let rest = &tokens[index + 1..];
    let rest = match rest {
        [comma, rest @ ..] if comma.surface == "、" => rest,
        _ => rest,
    };
    let rest = if let Some(index) = rest
        .iter()
        .position(|token| token.surface == "を" && token.pos_detail_1 == "格助詞")
    {
        let (object, rest) = rest.split_at(index);
        // 後半に別の節がある場合を除くため、目的語は名詞句の形に絞る。
        if !object.last().is_some_and(|token| token.pos == "名詞")
            || !object.iter().all(|token| {
                matches!(token.pos, "名詞" | "連体詞") || token.pos_detail_1 == "連体化"
            })
        {
            return None;
        }
        &rest[1..]
    } else {
        rest
    };
    let [first, ..] = rest else {
        return None;
    };
    let (noun, verb, auxiliaries) = match rest {
        [noun, verb, rest @ ..] if noun.pos_detail_1 == "サ変接続" && verb.basic_form == "する" => {
            (noun.surface, verb, rest)
        }
        [verb, rest @ ..] if verb.basic_form != "する" => ("", verb, rest),
        _ => return None,
    };
    if verb.pos != "動詞" || verb.pos_detail_1 != "自立" {
        return None;
    }
    let (ending, last) = match auxiliaries {
        [] if verb.conjugated_form == "基本形" => ("する", verb),
        [past] if past.conjugated_type == "特殊・タ" && past.conjugated_form == "基本形" => {
            ("した", past)
        }
        [polite] if polite.surface == "ます" => ("します", polite),
        [polite, past]
            if polite.surface == "まし"
                && past.basic_form == "た"
                && past.conjugated_form == "基本形" =>
        {
            ("しました", past)
        }
        _ => return None,
    };
    let range = first.range.start..last.range.end;
    let original = &sentence.projection.text[range.clone()];
    let candidate = tari_form(verb)?;
    Some(sentence.report_range(
        range,
        RuleId::MissingTari,
        format!(
            "「{original}」にも「たり」か「だり」を補うなら「{noun}{candidate}{ending}」が候補"
        ),
    ))
}

fn tari_form(verb: &Token) -> Option<String> {
    let (stem, ending) = match verb.conjugated_type {
        "サ変・スル" => ("し", "たり"),
        "カ変・来ル" => ("来", "たり"),
        "カ変・クル" => ("き", "たり"),
        "一段" => (verb.basic_form.strip_suffix('る')?, "たり"),
        "五段・カ行促音便" => (verb.basic_form.strip_suffix('く')?, "ったり"),
        "五段・ワ行ウ音便" => (verb.basic_form.strip_suffix('う')?, "うたり"),
        kind if kind.starts_with("五段") => {
            let mut chars = verb.basic_form.char_indices();
            let (at, last) = chars.next_back()?;
            let ending = match last {
                'う' | 'つ' | 'る' => "ったり",
                'む' | 'ぶ' | 'ぬ' => "んだり",
                'く' => "いたり",
                'ぐ' => "いだり",
                'す' => "したり",
                _ => return None,
            };
            (&verb.basic_form[..at], ending)
        }
        _ => return None,
    };
    Some(format!("{stem}{ending}"))
}
