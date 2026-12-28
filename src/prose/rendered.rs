use std::ops::Range;

/// 表示上の本文の1ブロック。位置を元のソースに戻せる。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderedProse {
    pub text: String,
    /// 表のセルなら、元のソース上での中身の開始位置。空のセルも列として残す。
    pub table_cell: Option<usize>,
    /// 表示上の本文で、Markdownのハード改行を表す空白の位置。
    pub hard_breaks: Vec<usize>,
    /// 表示上の各文字の開始位置と、その文字に対応する元のソースの範囲。
    positions: Vec<(usize, Range<usize>)>,
}

impl RenderedProse {
    pub fn from_plain(text: &str, source_start: usize) -> Self {
        let mut rendered = Self::default();
        for (offset, ch) in text.char_indices() {
            let start = source_start + offset;
            rendered.push(ch, start..start + ch.len_utf8());
        }
        rendered
    }

    pub(super) fn push(&mut self, c: char, source: Range<usize>) {
        self.positions.push((self.text.len(), source));
        self.text.push(c);
    }

    pub fn source_range(&self, range: Range<usize>) -> Range<usize> {
        let first = self.positions.partition_point(|(i, _)| *i < range.start);
        let after = self.positions.partition_point(|(i, _)| *i < range.end);
        self.positions[first].1.start..self.positions[after - 1].1.end
    }
}
