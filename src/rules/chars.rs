//! ルールごとの日本語の文字の範囲。textlintの正規表現の範囲を写す。`[\uD840-\uD87F][\uDC00-\uDFFF]` は
//! U+20000からU+2FFFFの文字である

use std::ops::RangeInclusive;

/// JTFと `ja-no-space-between-full-width` が和文とみなす文字
pub const JAPANESE: &[RangeInclusive<char>] = &[
    '々'..='々',
    '〇'..='〇',
    '〻'..='〻',
    '\u{3400}'..='\u{4DBF}',
    '\u{4E00}'..='\u{9FFF}',
    '\u{F900}'..='\u{FAFF}',
    '\u{20000}'..='\u{2FFFF}',
    'ぁ'..='ん',
    'ァ'..='ヶ',
];

/// 英数字やインライン要素との境界では `々`・`〇`・`〻` を除く
pub const JAPANESE_WITHOUT_MARKS: &[RangeInclusive<char>] = &[
    '\u{3400}'..='\u{4DBF}',
    '\u{4E00}'..='\u{9FFF}',
    '\u{F900}'..='\u{FAFF}',
    '\u{20000}'..='\u{2FFFF}',
    'ぁ'..='ん',
    'ァ'..='ヶ',
];

/// `ja-nakaguro-or-halfwidth-space-between-katakana` のカタカナ
pub const KATAKANA_WORD: &[RangeInclusive<char>] = &['ァ'..='ヶ', 'ー'..='ー'];

/// `ja-no-space-between-full-width` が、前後がどちらも当たれば外すカタカナ
pub const KATAKANA: RangeInclusive<char> = 'ァ'..='ヶ';

/// `c` が `ranges` のどれかに入るか
pub fn contains(ranges: &[RangeInclusive<char>], c: char) -> bool {
    ranges.iter().any(|range| range.contains(&c))
}
