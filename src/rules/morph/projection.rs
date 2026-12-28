use std::ops::Range;

use crate::prose::{self, Inline, InlineKind, Paragraph};
use crate::sentence::Sentence;

/// 文か段落の文字列と、元のソースへの位置の対応。文字列は、文か段落の子の `Inline` から作る。
/// 画像はalt、リンクや強調は内側の文字列を使う。文の解析ではインラインコードを `ー` に置き換える。
pub struct Projection {
    pub text: String,
    /// `text` の各文字の先頭のバイト位置、戻す先の元のソースのバイト位置、その文字のある要素の終わりの組。
    /// `text` の順に並び、末尾に `text` の終わりと文の終わりの組を置く。要素の終わりを持つのは、元のソースの
    /// 同じ文字に戻らない文字 (エスケープや文字参照を解決した文字列、インラインコード、画像のalt、ハード改行) である。
    /// その文字の終わりが元のソースのどこかは分からないので、範囲の終わりには要素の終わりを使う
    positions: Vec<(usize, usize, Option<usize>)>,
}

#[derive(Clone, Copy)]
enum Inlines {
    Raw { code: char },
    Prose,
}

impl Projection {
    /// `src` は、`sentence` を区切った元のソースである。リンクや強調の中の文字列の位置を、文字の境界に寄せるのに使う
    pub fn new(src: &str, sentence: &Sentence) -> Self {
        let mut projection = Self {
            text: String::new(),
            positions: Vec::new(),
        };
        // コードの中身を判定に入れず、後ろの `、` と1つの未知語にまとまらないように、`ー` にする
        projection.push_inlines(src, &sentence.children, Inlines::Raw { code: 'ー' });
        projection
            .positions
            .push((projection.text.len(), sentence.range.end, None));
        projection
    }

    /// 段落の全体を、文と同じ作り方で1つの文字列にする。インラインコードは、中身と同じ文字数の `code` にする
    pub fn paragraph(src: &str, paragraph: &Paragraph, code: char) -> Self {
        Self::from_paragraph(src, paragraph, Inlines::Raw { code })
    }

    /// 読みやすさの判定用に本文と画像altを取り出す。コードと表示上の改行は、書き出しの区切りとして残す。
    pub fn prose_paragraph(src: &str, paragraph: &Paragraph) -> Self {
        Self::from_paragraph(src, paragraph, Inlines::Prose)
    }

    fn from_paragraph(src: &str, paragraph: &Paragraph, inlines: Inlines) -> Self {
        let mut projection = Self {
            text: String::new(),
            positions: Vec::new(),
        };
        projection.push_inlines(src, &paragraph.children, inlines);
        projection
            .positions
            .push((projection.text.len(), paragraph.range.end, None));
        projection
    }

    fn push_inlines(&mut self, src: &str, children: &[Inline], inlines: Inlines) {
        let prose = matches!(inlines, Inlines::Prose);
        for child in children {
            match child.kind {
                InlineKind::Text if prose => self.push_prose_text(src, child.range.clone()),
                InlineKind::Link { literal: true, .. } if prose => {
                    let raw = &src[child.range.clone()];
                    if !raw.starts_with('<')
                        && let Some(suffix) =
                            prose::after_unmatched_closing_paren(raw, child.range.start)
                    {
                        self.push_prose_text(src, suffix);
                    }
                }
                InlineKind::LinkReference { full: false } if prose => {}
                InlineKind::Html | InlineKind::Break
                    if prose && prose::is_line_break(src, child) =>
                {
                    self.push('\n', child.range.start, Some(child.range.end));
                }
                // 段落の直下の文字列は元のソースのままなので、位置は1対1で戻る。リンクや強調の中の文字列は
                // エスケープと文字参照を解決した値なので、元のソースと長さが変わることがある
                InlineKind::Text => {
                    let same = src.get(child.range.clone()) == Some(child.text.as_str());
                    let element_end = (!same).then_some(child.range.end);
                    for (offset, c) in child.text.char_indices() {
                        let source = (child.range.start + offset).min(child.range.end);
                        self.push(c, src.floor_char_boundary(source), element_end);
                    }
                }
                InlineKind::Code => {
                    if let Inlines::Raw { code } = inlines {
                        for _ in child.text.chars() {
                            self.push(code, child.range.start, Some(child.range.end));
                        }
                    } else {
                        self.push('\0', child.range.start, Some(child.range.end));
                    }
                }
                InlineKind::Image => {
                    for c in child.text.chars() {
                        self.push(c, child.range.start, Some(child.range.end));
                    }
                }
                InlineKind::Link { .. }
                | InlineKind::LinkReference { .. }
                | InlineKind::Emphasis
                | InlineKind::Strong
                | InlineKind::Delete => self.push_inlines(src, &child.children, inlines),
                InlineKind::Break => self.push(' ', child.range.start, Some(child.range.end)),
                InlineKind::Html | InlineKind::FootnoteReference => {}
            }
        }
    }

    fn push_prose_text(&mut self, src: &str, range: Range<usize>) {
        let start = range.start;
        // 本文の範囲は先頭のエスケープを外すが、文字を復元するときにはそのエスケープが必要になる。
        let escaped = src[..start].ends_with('\\') && src.as_bytes()[start].is_ascii_punctuation();
        let raw_start = start - usize::from(escaped);
        prose::for_each_decoded_char(&src[raw_start..range.end], |c, range| {
            let source = (raw_start + range.start).max(start);
            let end = raw_start + range.end;
            self.push(c, source, (end - source != c.len_utf8()).then_some(end));
        });
    }

    fn push(&mut self, c: char, source: usize, element_end: Option<usize>) {
        self.positions.push((self.text.len(), source, element_end));
        self.text.push(c);
    }

    /// `text` の中のバイト範囲を、元のソースのバイト範囲に戻す。終わりは、範囲の最後の文字の終わりである。
    /// `source(range.end)` は次の文字の位置で、間にコメントや強調の記号があるとその後ろになり、範囲の全体を
    /// 外す範囲に入れたfilterが、指摘を外さなくなる。最後の文字が元のソースの同じ文字に戻らないときは、
    /// その文字のある要素の終わりにする
    pub fn source_range(&self, range: Range<usize>) -> Range<usize> {
        let start = self.source(range.start);
        let Some(last) = self.text[range.clone()].chars().next_back() else {
            return start..start;
        };
        let (_, source, element_end) = self.position(range.end - last.len_utf8());
        start..element_end.unwrap_or(source + last.len_utf8())
    }

    /// `text` の中のバイト範囲を、元のソースのバイト範囲に戻す。終わりは、範囲の次の文字の位置である。
    /// 最後の文字が元のソースの同じ文字に戻らないときは、その文字のある要素の終わりにする。画像のaltの中の位置は
    /// すべて画像の先頭に戻るので、次の文字の位置を終わりにすると、altの中の範囲が画像の後ろまで伸びる
    pub fn source_to_next(&self, range: Range<usize>) -> Range<usize> {
        let start = self.source(range.start);
        let Some(last) = self.text[range.clone()].chars().next_back() else {
            return start..start;
        };
        let (_, _, element_end) = self.position(range.end - last.len_utf8());
        start..element_end.unwrap_or(self.source(range.end))
    }

    /// `text` の中のバイト位置を、元のソースのバイト位置に戻す。インラインコードと画像の中の位置は、その要素の先頭に戻る
    pub fn source(&self, index: usize) -> usize {
        self.position(index).1
    }

    /// `text` の中のバイト位置 `index` を含む文字の、`positions` の要素
    fn position(&self, index: usize) -> (usize, usize, Option<usize>) {
        let i = self
            .positions
            .partition_point(|&(start, ..)| start <= index);
        self.positions[i - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prose, sentence};

    /// 1つ目の段落の1文目の文字列と、`text` の中の `needle` の位置を戻した元のソースの位置
    fn project(src: &str, needle: &str) -> (String, usize) {
        let paragraph = &prose::parse(src).paragraphs[0];
        let sentence = &sentence::split(src, paragraph, sentence::HardBreak::ListItems)[0];
        let projection = Projection::new(src, sentence);
        let index = projection.text.find(needle).unwrap();
        let source = projection.source(index);
        (projection.text, source)
    }

    #[test]
    fn keeps_direct_text_as_source_and_maps_positions_one_to_one() {
        let src = "前 a\\*b 後。";
        assert_eq!(
            project(src, "後"),
            (src.to_owned(), src.find("後").unwrap())
        );
    }

    #[test]
    fn replaces_inline_code_with_long_vowel_marks_mapped_to_the_code_start() {
        let src = "前`ab`後。";
        let (text, source) = project(src, "ー");
        assert_eq!(text, "前ーー後。");
        assert_eq!(source, src.find('`').unwrap());
        assert_eq!(project(src, "後").1, src.find("後").unwrap());
    }

    #[test]
    fn uses_image_alt_mapped_to_the_image_start_and_drops_html_and_link_markup() {
        let src = "前![代替](a.png)<b>[文字](u)後。";
        let (text, source) = project(src, "替");
        assert_eq!(text, "前代替文字後。");
        assert_eq!(source, src.find('!').unwrap());
        assert_eq!(project(src, "字").1, src.find("字").unwrap());
    }

    #[test]
    fn keeps_decoded_prose_after_bare_urls_and_excludes_autolinks() {
        let src = "前（https://example.com/日本語）&#x53C2;照。 <https://example.com/）除外> 後。";
        let paragraph = &prose::parse(src).paragraphs[0];
        let projection = Projection::prose_paragraph(src, paragraph);

        assert_eq!(projection.text, "前（）参照。  後。");
        let start = projection.text.find('参').unwrap();
        assert_eq!(
            &src[projection.source_range(start..start + '参'.len_utf8())],
            "&#x53C2;"
        );
    }

    #[test]
    fn snaps_positions_inside_resolved_text_to_a_character_boundary_of_the_source() {
        // リンクの中の `&amp;` は `&` に解決されるので、文字列の中の「語」のバイト位置を
        // リンクの文字列の先頭に足すと、元のソースの「日」の途中になる
        let src = "[&amp;日本語](u)。";
        let (text, source) = project(src, "語");
        assert_eq!(text, "&日本語。");
        assert_eq!(source, src.find("日").unwrap());
    }
}
