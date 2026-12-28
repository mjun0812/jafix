use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use crate::rules::Finding;

/// 修正ルールを適用してよい行。行番号は1始まり
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetLines {
    All,
    Lines(BTreeSet<usize>),
}

impl TargetLines {
    pub fn contains(&self, line: usize) -> bool {
        match self {
            TargetLines::All => true,
            TargetLines::Lines(lines) => lines.contains(&line),
        }
    }

    /// 行の範囲 `lines` のどれかの行が対象行か
    pub fn overlaps(&self, lines: RangeInclusive<usize>) -> bool {
        match self {
            TargetLines::All => true,
            TargetLines::Lines(targets) => targets.range(lines).next().is_some(),
        }
    }
}

/// バイト位置から1始まりの行と列 (文字で数える) を求める
pub struct LineIndex<'a> {
    src: &'a str,
    /// 各行の始まりのバイト位置
    line_starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(src: &'a str) -> Self {
        let line_starts = std::iter::once(0)
            .chain(src.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Self { src, line_starts }
    }

    /// Markdownは単独のCRも改行として扱う。差分で使う行番号はGitに合わせてLFで数える。
    pub fn markdown(src: &'a str) -> Self {
        let line_starts = std::iter::once(0)
            .chain(src.match_indices(['\r', '\n']).filter_map(|(i, eol)| {
                (eol == "\n" || src.as_bytes().get(i + 1) != Some(&b'\n')).then_some(i + 1)
            }))
            .collect();
        Self { src, line_starts }
    }

    pub fn line(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|&start| start <= offset)
    }

    pub fn text(&self, line: usize) -> &'a str {
        let start = self.line_starts[line - 1];
        let end = self
            .line_starts
            .get(line)
            .copied()
            .unwrap_or(self.src.len());
        self.src[start..end].trim_end_matches(['\r', '\n'])
    }

    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let line = self.line(offset);
        let column = self.src[self.line_starts[line - 1]..offset].chars().count() + 1;
        (line, column)
    }
}

/// 始まりの位置が対象行にある箇所だけを置き換えた内容を返す
pub fn apply<'a, 'f>(
    src: &'a str,
    findings: impl IntoIterator<Item = &'f Finding>,
    targets: &TargetLines,
) -> Cow<'a, str> {
    let index = matches!(targets, TargetLines::Lines(_)).then(|| LineIndex::new(src));
    let mut out = None;
    let mut copied = 0;
    for finding in findings {
        if index
            .as_ref()
            .is_some_and(|index| !targets.contains(index.line(finding.range.start)))
        {
            continue;
        }
        let out = out.get_or_insert_with(|| String::with_capacity(src.len()));
        out.push_str(&src[copied..finding.range.start]);
        out.push_str(&finding.replacement);
        copied = finding.range.end;
    }
    let Some(mut out) = out else {
        return Cow::Borrowed(src);
    };
    out.push_str(&src[copied..]);
    Cow::Owned(out)
}
