use std::sync::LazyLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::Serialize;

use crate::morph::{Token, tokenize};

#[derive(Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Category {
    Number,
    Negation,
    Condition,
    Obligation,
    Request,
}

impl Category {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Number => "数値・単位・期限・数量の変化",
            Self::Negation => "否定の有無・対象の変化",
            Self::Condition => "条件の変化",
            Self::Obligation => "義務・禁止の変化",
            Self::Request => "依頼の変化",
        }
    }
}

static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    let measurement = concat!(
        r"(?:[kKMGT]i?B|[kMGT]?bps|[kMGT]?Hz|[kMcmun]?[mgsLWAJ]|[kM]?Pa|ml|min|[Bh])",
        r"(?:[⁻⁺]?[⁰¹²³⁴⁵⁶⁷⁸⁹]+|\^[+\-]?[0-9]+|(?-u:\b))",
    );
    Regex::new(
        &[
            r"(?:(?P<limit>少なくとも|多くとも|最大|最低|最少|最小|約|およそ) *)?",
            r"(?P<value>(?:[¥$€£] *)?[+\-]?(?:[0-9]{1,3}(?:,[0-9]{3})+|[0-9]+)(?:\.[0-9]+)?|",
            r"(?P<kanji>[〇零一二三四五六七八九十百千万億兆]+)|",
            r"翌々日|翌営業日|翌日|前日|当日|今日|明後日|明日|今週|来週|今月|来月|月末|年度末|年末|正午|午前|午後)",
            r"(?: *(?P<scale>[十百千万億兆]+))?",
            r"(?: *(?P<unit>年間|年|か月|ヶ月|カ月|箇月|月間|月|週間|週|営業日|日間|日|時間|時|分間|分|秒間|秒|",
            r"人|名|件|回|個|つ|円|ドル|本|台|枚|冊|部|歳|点|問|社|割|倍|セット|組|通|箱|袋|ページ|文字|%|パーセント|℃|度|",
            measurement,
            r"(?: */ *",
            measurement,
            r")*))?",
            r"(?: *(?P<bound>以上|以下|未満|超過|以内|以降|以前|以後|までに|まで|より前|より後))?",
        ]
        .concat(),
    )
    .expect("数値、単位、範囲のパターン")
});

static OBLIGATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?P<required>(?:なければ|なくては|ないと)(?:ならない|なりません|いけない|いけません)|",
        r"ざるを得(?:ない|ません)|ねばなら(?:ない|ぬ|ず)|必須|必要|義務)",
        r"(?P<waived>では(?:ない|ありません)|は(?:ない|ありません)|(?:が)?(?:ない|ありません))?",
        r"|(?P<optional>不必要|不要|なくても(?:よい|良い|いい|かまわない|構わない)|任意)",
        r"|(?P<prohibited>禁止|厳禁|(?:しては|ては|では)(?:ならない|なりません|いけない|いけません))",
    ))
    .expect("義務と禁止のパターン")
});

static REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?P<prohibited>ないで\s*(?:ください|下さい))|ください|下さい|お願いいたします|お願いします")
        .expect("依頼のパターン")
});

static NEGATION_IDIOM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"かも(?:し|知)れ(?:ない|ません)|に違い(?:ない|ありません)")
        .expect("否定形を含む推量と確信のパターン")
});

#[derive(Default)]
pub(super) struct Signals {
    numbers: Vec<String>,
    negations: Vec<Vec<String>>,
    conditions: Vec<(Vec<String>, &'static str)>,
    obligations: Vec<(Vec<String>, &'static str)>,
    requests: Vec<(Vec<String>, bool)>,
}

impl Signals {
    pub(super) fn read(normalized: &str) -> Self {
        let tokens = tokenize(normalized);
        let mut signals = Self::default();
        for captures in NUMBER.captures_iter(normalized) {
            if let Some(kanji) = captures.name("kanji") {
                let start = tokens.partition_point(|token| token.range.end <= kanji.start());
                if tokens.get(start).is_none_or(|token| {
                    token.range.start != kanji.start()
                        || (token.pos_detail_1 != "数"
                            && !(captures
                                .name("unit")
                                .is_some_and(|unit| unit.as_str() == "つ")
                                && token.surface.ends_with('つ')))
                }) {
                    continue;
                }
            }
            let mut value = captures
                .name("limit")
                .map_or(String::new(), |limit| limit.as_str().to_owned());
            value.push_str(&captures["value"].replace([',', ' '], ""));
            for suffix in ["scale", "unit", "bound"] {
                if let Some(found) = captures.name(suffix) {
                    value.extend(found.as_str().chars().filter(|&ch| ch != ' '));
                }
            }
            signals.numbers.push(value);
        }
        let mut obligations = OBLIGATION
            .captures_iter(normalized)
            .filter_map(|captures| {
                let found = captures.get(0).unwrap();
                let start = tokens.partition_point(|token| token.range.start < found.start());
                let end = tokens.partition_point(|token| token.range.end <= found.end());
                // 「必要性」「必要事項」のように、隣接する名詞と一語を作る場合も除く。
                if tokens.get(start)?.range.start != found.start()
                    || end <= start
                    || tokens[end - 1].range.end != found.end()
                    || tokens
                        .get(end)
                        .is_some_and(|next| next.range.start == found.end() && next.pos == "名詞")
                {
                    return None;
                }
                let kind = if captures.name("prohibited").is_some() {
                    "prohibited"
                } else if captures.name("waived").is_some() || captures.name("optional").is_some() {
                    "optional"
                } else {
                    "required"
                };
                Some((start..end, kind))
            })
            .peekable();
        let mut requests = REQUEST.captures_iter(normalized).peekable();
        let idioms: Vec<_> = NEGATION_IDIOM
            .find_iter(normalized)
            .map(|found| found.range())
            .collect();

        let mut clause = 0;
        let mut obligation_end = 0;
        for (index, token) in tokens.iter().enumerate() {
            if index < clause {
                continue;
            }
            let target = &tokens[clause..index];
            if let Some((range, kind)) = obligations.next_if(|(range, _)| range.start == index) {
                signals.obligations.push((scope(target), kind));
                obligation_end = range.end;
            }
            if let Some(captures) =
                requests.next_if(|captures| captures.get(0).unwrap().start() < token.range.end)
            {
                let prohibited = captures.name("prohibited").is_some();
                let target = match target.split_last() {
                    Some((last, rest))
                        if !prohibited
                            && last.pos_detail_1 == "接続助詞"
                            && matches!(last.surface, "て" | "で") =>
                    {
                        rest
                    }
                    _ => target,
                };
                signals.requests.push((scope(target), prohibited));
            }
            if index < obligation_end
                || idioms
                    .iter()
                    .any(|range| range.contains(&token.range.start))
            {
                continue;
            }
            if negative(token) {
                signals.negations.push(scope(target));
            }
            if conditional(token)
                && !(token.surface == "なら"
                    && tokens
                        .get(index + 1)
                        .is_some_and(|next| next.surface == "ば"))
            {
                let tail = normalized[token.range.end..].trim_start();
                let (marker, kind) = [
                    (
                        &[
                            "だけ",
                            "のみ",
                            "にだけ",
                            "にのみ",
                            "に限り",
                            "に限る",
                            "に限って",
                        ][..],
                        "exclusive",
                    ),
                    (&["でも", "にも", "も", "であっても"][..], "concessive"),
                    (&["を除く", "を除き", "を除いて", "以外"][..], "exception"),
                ]
                .into_iter()
                .find_map(|(markers, kind)| {
                    markers
                        .iter()
                        .find(|&&marker| tail.starts_with(marker))
                        .map(|&marker| (marker, kind))
                })
                .unwrap_or(("", "plain"));
                signals.conditions.push((scope(target), kind));
                clause = if marker.is_empty() {
                    index + 1
                } else {
                    // 限定・例外の表記は条件側に含め、後ろの節の対象には含めない。
                    let end = normalized.len() - tail.len() + marker.len();
                    tokens.partition_point(|token| token.range.start < end)
                };
            }
            if clause_boundary(&tokens, index) {
                clause = index + 1;
            }
        }
        signals
    }

    pub(super) fn changes(&self, after: &Self) -> impl Iterator<Item = Category> {
        [
            (self.numbers != after.numbers, Category::Number),
            (self.negations != after.negations, Category::Negation),
            (self.conditions != after.conditions, Category::Condition),
            (self.obligations != after.obligations, Category::Obligation),
            (self.requests != after.requests, Category::Request),
        ]
        .into_iter()
        .filter_map(|(changed, category)| changed.then_some(category))
    }
}

fn clause_boundary(tokens: &[Token<'_>], index: usize) -> bool {
    let token = &tokens[index];
    if matches!(token.surface, "、" | ",") {
        let preceding = tokens[..index]
            .iter()
            .rev()
            .find(|token| !token.surface.trim().is_empty());
        let following = tokens[index + 1..]
            .iter()
            .find(|token| !token.surface.trim().is_empty());
        return !preceding.is_some_and(|token| {
            matches!(token.pos_detail_1, "格助詞" | "係助詞") || junction(token).is_some()
        }) && !following.is_some_and(|token| junction(token).is_some());
    }
    matches!(token.surface, ";" | "。" | "!" | "?")
        || (token.pos_detail_1 == "接続助詞"
            && matches!(
                token.surface,
                "が" | "けど" | "けれど" | "けれども" | "ので" | "のに" | "し"
            ))
}

fn junction(token: &Token<'_>) -> Option<&'static str> {
    match (token.pos, token.surface) {
        ("接続詞", "または" | "又は" | "もしくは" | "若しくは") => Some("または"),
        ("接続詞", "かつ" | "且つ" | "および" | "及び") => Some("かつ"),
        _ => None,
    }
}

fn negative(token: &Token<'_>) -> bool {
    match token.pos {
        "助動詞" => matches!(token.basic_form, "ない" | "ぬ" | "ず" | "ん"),
        "形容詞" => matches!(token.basic_form, "ない" | "無い"),
        _ => false,
    }
}

fn conditional(token: &Token<'_>) -> bool {
    (token.pos_detail_1 == "接続助詞" && matches!(token.surface, "ば" | "と" | "なら"))
        || (matches!(token.surface, "たら" | "なら") && token.pos == "助動詞")
        || (token.pos == "名詞" && matches!(token.surface, "場合" | "とき" | "限り"))
}

fn scope(tokens: &[Token<'_>]) -> Vec<String> {
    tokens
        .iter()
        .filter(|token| {
            junction(token).is_some()
                || matches!(
                    token.pos,
                    "名詞" | "動詞" | "形容詞" | "副詞" | "助詞" | "接頭詞"
                )
                || negative(token)
        })
        .filter(|token| !matches!(token.surface, "もし" | "仮に"))
        .map(|token| {
            junction(token)
                .unwrap_or(if token.basic_form == "*" {
                    token.surface
                } else {
                    token.basic_form
                })
                .to_owned()
        })
        .collect()
}
