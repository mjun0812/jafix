use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::rules::builtin::Builtin;
use crate::rules::chars::{KATAKANA_WORD, contains};
use crate::rules::{Report, RuleId};

const LOOKALIKES: [(char, char); 6] = [
    ('口', 'ロ'),
    ('力', 'カ'),
    ('工', 'エ'),
    ('夕', 'タ'),
    ('二', 'ニ'),
    ('一', 'ー'),
];

// 同じ語で始まる項目は、長い方を先に選ぶ。
static KATAKANA_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    let words = [
        "ダウンロード",
        "アップロード",
        "カスタマイズ",
        "カスタム",
        "エラーメッセージ",
        "エラー",
        "データベース",
        "データ",
        "メニュー",
        "サーバー",
        "サーバ",
    ];
    let patterns: Vec<String> = words
        .iter()
        .map(|word| {
            word.chars()
                .map(|kana| match LOOKALIKES.iter().find(|&&(_, k)| k == kana) {
                    Some(&(kanji, _)) => format!("[{kana}{kanji}]"),
                    None => kana.to_string(),
                })
                .collect()
        })
        .collect();
    Regex::new(&patterns.join("|")).unwrap()
});
static AFTER_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{Han}つ]").unwrap());
static OKURIGANA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("行な(な+)([いうえおわ]|っ[たて])|受け取([たて])").unwrap());

pub(super) fn report(text: &str, start: usize, builtin: &Builtin, reports: &mut Vec<Report>) {
    let mut report = |at: Range<usize>, rule: RuleId, message: String| {
        reports.push(Report {
            range: start + at.start..start + at.end,
            rule: rule.name(),
            message: message.into(),
        });
    };
    if builtin.katakana_lookalikes {
        for word in KATAKANA_WORDS.find_iter(text) {
            let before = text[..word.start()].chars().next_back();
            let after = &text[word.end()..];
            if [before, after.chars().next()]
                .into_iter()
                .flatten()
                .any(|c| contains(KATAKANA_WORD, c))
            {
                continue;
            }
            let original = word.as_str();
            for (index, c) in original.char_indices() {
                let Some(&(_, kana)) = LOOKALIKES.iter().find(|&&(kanji, _)| kanji == c) else {
                    continue;
                };
                let at = word.start() + index;
                let end = at + c.len_utf8();
                // 「サーバ一台」のように語の直後に漢数字が来ることがある。
                if c == '一' && end == word.end() && AFTER_NUMBER.is_match(after) {
                    continue;
                }
                report(
                    at..end,
                    RuleId::KatakanaLookalikes,
                    format!("「{original}」の「{c}」はカタカナの「{kana}」が候補"),
                );
            }
        }
    }
    if builtin.okurigana {
        for captures in OKURIGANA.captures_iter(text) {
            let original = &captures[0];
            if let Some(extra) = captures.get(1) {
                let ending = &captures[2];
                report(
                    extra.range(),
                    RuleId::Okurigana,
                    format!("送り仮名が重複している。「{original}」は「行{ending}」が候補"),
                );
                continue;
            }
            let ending = captures.get(3).unwrap();
            // 「受け取ため」「受け取たい」「受け取たび」では「っ」を入れても直らない。
            if ending.as_str() == "た" && text[ending.end()..].starts_with(['め', 'い', 'び']) {
                continue;
            }
            report(
                ending.range(),
                RuleId::Okurigana,
                format!(
                    "送り仮名の「っ」が抜けている。「{original}」は「受け取っ{}」が候補",
                    ending.as_str()
                ),
            );
        }
    }
}
