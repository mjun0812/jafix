use std::fmt;

pub(super) const UNSIGNED_DECIMAL: &str =
    r"(?:[0-9０-９]{1,3}(?:[,，][0-9０-９]{3})+|[0-9０-９]+)(?:[.．][0-9０-９]+)?";
pub(super) const UNIT: &str = r"[a-zA-Zａ-ｚＡ-Ｚ\p{Han}%％°℃つ]*";
pub(super) const SPACE: &str = r"[ \t　]*";
const SIGN_PATTERN: &str = r"[+＋\-－−]?";
pub(super) const SIGNS: [char; 5] = ['+', '＋', '-', '－', '−'];
pub(super) const LARGE_SCALES: [char; 3] = ['兆', '億', '万'];

pub(super) fn decimal_pattern() -> String {
    format!("{SIGN_PATTERN}{UNSIGNED_DECIMAL}")
}

pub(super) fn amount_pattern() -> String {
    let group = format!(r"{UNSIGNED_DECIMAL}(?:[千百十]{UNSIGNED_DECIMAL})*[千百十]?");
    format!("{SIGN_PATTERN}{group}(?:[兆億万](?:{group}[兆億万])*(?:{group})?)?")
}

// 小数点以下12桁までを固定小数点で持ち、比較と換算で丸めを入れない。
const PLACES: usize = 12;
const SCALE: i128 = 10_i128.pow(PLACES as u32);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Decimal(i128);

impl Decimal {
    pub(super) const ZERO: Self = Self(0);

    pub(super) fn read(written: &str) -> Option<Self> {
        let text: String = written
            .chars()
            .filter(|c| !matches!(c, ',' | '，'))
            .map(narrow)
            .collect();
        let unsigned = text.trim_start_matches(['+', '-']);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let fraction = fraction.trim_end_matches('0');
        let places = PLACES.checked_sub(fraction.len())?;
        let fraction = if fraction.is_empty() {
            0
        } else {
            fraction.parse::<i128>().ok()?
        };
        let value = whole
            .parse::<i128>()
            .ok()?
            .checked_mul(SCALE)?
            .checked_add(fraction * 10_i128.pow(places as u32))?;
        Some(Self(if text.starts_with('-') { -value } else { value }))
    }

    pub(super) fn read_amount(written: &str) -> Option<Self> {
        let absolute = written.trim_start_matches(SIGNS);
        let value = read_scaled(absolute, LARGE_SCALES, 10_000, |group| {
            read_scaled(group, ['千', '百', '十'], 10, Self::read)
        })?;
        if written.starts_with(['-', '－', '−']) {
            return value.multiply(-1);
        }
        Some(value)
    }

    pub(super) fn integer_bound(self, lower: bool, inclusive: bool) -> i128 {
        let floor = self.0.div_euclid(SCALE);
        let exact = self.0.rem_euclid(SCALE) == 0;
        if lower {
            return floor + i128::from(!exact || !inclusive);
        }
        floor - i128::from(exact && !inclusive)
    }

    pub(super) fn add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub(super) fn multiply(self, factor: i128) -> Option<Self> {
        self.0.checked_mul(factor).map(Self)
    }

    pub(super) fn divide(self, divisor: i128) -> Option<Self> {
        (self.0 % divisor == 0).then(|| Self(self.0 / divisor))
    }
}

// 万・億・兆で区切った係数の中でも、千・百・十を大きい順に読む。
fn read_scaled(
    written: &str,
    scales: [char; 3],
    base: i128,
    read: impl Fn(&str) -> Option<Decimal>,
) -> Option<Decimal> {
    let mut previous = scales.len();
    let mut value = Decimal::ZERO;
    let mut start = 0;
    for (end, marker) in written.match_indices(scales) {
        let power = scales
            .iter()
            .rev()
            .position(|scale| marker.starts_with(*scale))?;
        if power >= previous {
            return None;
        }
        value = value.add(read(&written[start..end])?.multiply(base.pow(power as u32 + 1))?)?;
        previous = power;
        start = end + marker.len();
    }
    if start < written.len() {
        return value.add(read(&written[start..])?);
    }
    Some(value)
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.0.unsigned_abs();
        let integer = (value / SCALE as u128).to_string();
        if self.0 < 0 {
            f.write_str("-")?;
        }
        for (i, digit) in integer.bytes().enumerate() {
            if i > 0 && (integer.len() - i).is_multiple_of(3) {
                f.write_str(",")?;
            }
            write!(f, "{}", char::from(digit))?;
        }
        let fraction = value % SCALE as u128;
        if fraction > 0 {
            let padded = format!("{fraction:0PLACES$}");
            write!(f, ".{}", padded.trim_end_matches('0'))?;
        }
        Ok(())
    }
}

pub(super) fn narrow(c: char) -> char {
    match c {
        '−' => '-',
        '！'..='～' => char::from_u32(c as u32 - 0xFEE0).unwrap(),
        _ => c,
    }
}

/// 数字の途中や、識別子の一部から読み始めない。
pub(super) fn starts_number(before: &str) -> bool {
    let mut chars = before.chars().rev().map(narrow);
    match chars.next() {
        Some(',' | '.') => !chars.next().is_some_and(|c| c.is_ascii_digit()),
        Some(c) => !c.is_ascii_alphanumeric() && !matches!(c, '_' | '+' | '-'),
        None => true,
    }
}

pub(super) fn starts_amount(before: &str) -> bool {
    starts_number(before)
        && !before.ends_with(['兆', '億', '万', '千', '百', '十'])
        && !before
            .strip_suffix(['割', '分', '厘'])
            .is_some_and(|prefix| {
                prefix.ends_with(|c| {
                    narrow(c).is_ascii_digit() || "〇零一二三四五六七八九".contains(c)
                })
            })
}

pub(super) fn same_unit(left: &str, right: &str) -> bool {
    left.chars().map(narrow).eq(right.chars().map(narrow))
}
