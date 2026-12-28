use std::ops::Range;
use std::sync::OnceLock;

use crate::sentence::Sentence;

/// 入力から取り出した、ルールを当てる単位
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    /// front matterの直後のバイト位置。front matterがなければ0
    pub(crate) frontmatter_end: usize,
    /// 本文の範囲。出現順に並ぶ
    pub texts: Vec<Prose>,
    /// 表示上の本文。必要な場合だけ作る
    pub rendered: Vec<RenderedProse>,
    /// 段落。文に区切るルールと、段落の末尾を見るルールが使う。見出しと表のセルは段落ではない
    pub paragraphs: Vec<Paragraph>,
    /// 見出し。段落と同じ形で持つ。`footnote`・`list_item_index`・`next_block` は使わない。
    /// `paragraphs` には入らない
    pub headings: Vec<Paragraph>,
    /// GFM表のセルの元のソース上の範囲。隣のセルにまたがる太字の記号は組にしない
    pub table_cells: Vec<Range<usize>>,
    /// GFM表。出現順に並ぶ
    pub tables: Vec<Table>,
    /// リスト項目。出現順に並び、入れ子の項目は親の項目の後に来る
    pub list_items: Vec<ListItem>,
    /// 引用と脚注の定義のうち、ほかの引用・脚注の定義の中にないものの元のソース上の範囲。出現順に並ぶ
    pub containers: Vec<Range<usize>>,
    /// 文書のどこにあるかによらない、すべてのインラインコード・リンク・太字・強調・画像。出現順に並び、
    /// 入れ子のnodeは外側のnodeの後に来る。段落・見出し・表のセル・リンクの文字列・太字の中を含む
    pub inline_nodes: Vec<InlineNode>,
    /// 文書のどこにあるかによらない、すべてのHTMLのnode (ブロックとインライン) の中のコメント。出現順に並ぶ。
    /// 引用・リスト項目・表のセル・見出しの中を含み、コードブロックとインラインコードの中はHTMLのnodeにならないので入らない
    pub comments: Vec<HtmlComment>,
    /// 文書のどこにあるかによらない、インラインのリンク・自動リンク・裸のURL・参照リンクの定義の宛先。出現順に並ぶ。
    /// 画像の宛先と、インラインコード・コードブロック・HTMLの中のURLは入らない
    pub links: Vec<LinkDestination>,
}

/// HTMLのコメント (`<!--` から次の `-->` まで)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlComment {
    /// `<!--` の元のソース上の位置
    pub start: usize,
    /// `<!--` と `-->` の間の中身の、元のソース上のバイト範囲
    pub content: Range<usize>,
}

/// リンクの宛先
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkDestination {
    /// 宛先の文字列。インラインのリンク・自動リンク・定義では、エスケープと文字参照を解いた値である。
    /// 裸のURLでは、本文の範囲と同じく対にならない最初の `）` の手前で切った元のソースで、`www.` で始まれば
    /// 先頭に `http://` を足す。メールアドレスでは先頭に `mailto:` を足す
    pub url: String,
    /// 宛先の元のソース上のバイト範囲。インラインのリンクでは `](` の後 (`<` で囲めばその内側)、自動リンクでは
    /// `<` と `>` の内側、裸のURLでは切った元のソース、定義では `]:` の後の宛先の文字列である
    pub range: Range<usize>,
    /// 引用の中
    pub blockquote: bool,
}

/// インラインのnodeの前後を見るルールが当てるnode
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineNode {
    pub kind: InlineNodeKind,
    /// 元のソース上のバイト範囲。区切りの記号 (`` ` ``・`**`・`[`・`<` など) を含む
    pub range: Range<usize>,
    /// 見出しの中
    pub heading: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlineNodeKind {
    Code,
    /// インラインのリンク (`[x](u)`) と自動リンク (`<…>`)。裸のURLと参照形式のリンクは含めない
    Link,
    Strong,
    Emphasis,
    /// インラインの画像 (`![alt](url)`)。参照形式の画像は含めない
    Image {
        /// altの元のソース上のバイト範囲の並び。altは `![` の直後から対応する `]` の直前までで、その中の入れ子のリンクと
        /// 画像の宛先とtitle (`](…)`) を除いて区切る。空の範囲は含めない
        alt: Vec<Range<usize>>,
    },
}

/// リスト項目
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// 元のソース上のバイト範囲。字下げから、入れ子の項目と継続行を含む項目の終わりまでである
    pub range: Range<usize>,
    /// 元のソース上のリスト記号の範囲。番号付きリストでは番号も含む
    pub marker: Range<usize>,
    /// 項目が属するリストの、文書の中での出現順の番号。同じリストの項目は同じ番号を持ち、入れ子のリストは
    /// 親のリストと別の番号を持つ
    pub list: usize,
    /// GFMのタスクの記号。未完了 (`[ ]`) なら `Some(false)`、完了 (`[x]`) なら `Some(true)`、無ければ `None` である
    pub checked: Option<bool>,
}

/// GFM表
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// 元のソース上のバイト範囲
    pub range: Range<usize>,
    /// 表示されるセルの中身の元のソース上の範囲。GFMの表示で捨てられる、見出しの列数を超えるセルは含めない
    pub cells: Vec<Range<usize>>,
    /// セルの中で表示上の行を分ける位置 (ハード改行と `<br>` の開始位置)。出現順に並ぶ
    pub line_breaks: Vec<usize>,
}

/// 本文の1つの範囲
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prose {
    /// 元のソース上のバイト範囲
    pub range: Range<usize>,
    pub context: Context,
}

/// 本文の範囲が置かれた文脈。textlintのルールが祖先のnodeの型で対象を絞るのに合わせて持つ
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// 見出し (ATX形式とsetext形式) の中。見出しの文字を変えるとアンカーが変わるので、修正ルールの多くは指摘にする
    pub heading: bool,
    /// 引用の中
    pub blockquote: bool,
    /// 強調 (`*x*`) の中。太字 (`**x**`) は含めない
    pub emphasis: bool,
    /// リンク (`[x](url)`) の中。参照形式のリンクは含めない
    pub link: bool,
    /// 段落の直下にあり、引用の中でない
    pub plain: bool,
    /// 段落の中。リスト項目・引用・脚注の定義の中の段落を含み、見出しと表のセルは段落ではない
    pub paragraph: bool,
    /// リスト項目の中
    pub list_item: bool,
    /// 表の中
    pub table: bool,
    /// 太字 (`**x**`) の中
    pub strong: bool,
    /// 取り消し線の中
    pub delete: bool,
    /// full形の参照リンク (`[x][id]`) の中
    pub link_reference: bool,
}

/// 段落。`range` は元のソース上のバイト範囲
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paragraph {
    pub range: Range<usize>,
    /// 引用の中
    pub blockquote: bool,
    /// 脚注の定義の中
    pub footnote: bool,
    /// 段落を含むリスト項目のうち、最も内側のものの `Document::list_items` での番号
    pub list_item_index: Option<usize>,
    /// 文書の直下の段落で、次のブロックが `BlockKind` のどれかなら、その種類
    pub next_block: Option<BlockKind>,
    pub children: Vec<Inline>,
    /// 引用の中の段落と見出しの、各行の中身の元のソース上の範囲。行の間にある引用記号を除いて本文を読むのに使う。
    /// 引用の外では行の間に空白しか無いので、メモリを抑えるために持たず空にする
    pub lines: Vec<Range<usize>>,
    pub(crate) list_sentences: OnceLock<Vec<Sentence>>,
}

/// 文書の直下の段落の次に来るブロックのうち、ルールが見る種類
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// コードブロック (フェンスとインデントの両方)
    CodeBlock,
    /// リストの最初の項目の番号と、同じ階層の項目数
    List {
        first_item: usize,
        count: usize,
    },
    Blockquote,
    Table,
}

/// 段落の中のインラインの要素。`range` は元のソース上のバイト範囲
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inline {
    pub kind: InlineKind,
    pub range: Range<usize>,
    /// 段落の文字列のうち、この要素の分。文の長さと `,` を数えるのに使う。
    /// 段落の直下の文字列は元のソースのまま、リンクや強調の中の文字列はエスケープと文字参照を解決したもの、
    /// インラインコードは中身、画像はaltで、HTMLのタグ・ハード改行・脚注への参照は空である
    pub text: String,
    /// リンク・強調・太字・取り消し線・参照形式のリンクの中身
    pub children: Vec<Inline>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlineKind {
    Text,
    Code,
    /// 画像 (参照形式を含む)
    Image,
    /// リンク (自動リンクと裸のURLを含む)。裸のURLの範囲は、Markdownの解析結果のままにする
    Link {
        url: String,
        /// 自動リンクと裸のURLは、表示文字列も本文の範囲に入らない。
        literal: bool,
    },
    /// 参照形式のリンク
    LinkReference {
        /// full形 (`[x][id]`)。collapsed形 (`[x][]`) とshortcut形 (`[x]`) の文字列は本文の範囲に入らない
        full: bool,
    },
    Emphasis,
    Strong,
    Delete,
    /// インラインHTMLのタグ
    Html,
    /// ハード改行
    Break,
    /// 脚注への参照
    FootnoteReference,
}

mod blocks;
pub(crate) mod character_reference;
mod inline;
mod rendered;

pub use rendered::RenderedProse;

pub(crate) use inline::{Source, for_each_decoded_char};

pub(crate) fn decode_text(source: &str) -> String {
    inline::decode_text(source)
}

/// Markdownを解析し、校正で使う範囲と文脈を集める
pub fn parse(src: &str) -> Document {
    parse_with_rendered(src, false)
}

pub fn parse_with_rendered(src: &str, render: bool) -> Document {
    let blocks = blocks::parse(src);
    let mut document = Document {
        frontmatter_end: blocks.frontmatter_end,
        texts: Vec::new(),
        rendered: Vec::new(),
        paragraphs: Vec::new(),
        headings: Vec::new(),
        table_cells: Vec::new(),
        tables: blocks.tables,
        list_items: blocks.list_items,
        containers: blocks.containers,
        inline_nodes: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
    };

    for block in blocks.blocks {
        use blocks::Kind;

        match block.kind {
            Kind::Html => {
                collect_html_comments(src, block.range, &mut document.comments);
                continue;
            }
            Kind::Definition { destination } => {
                let start = definition_label_end(src, block.range.start) + "]:".len();
                document.links.push(LinkDestination {
                    url: inline::decode_text(&src[destination]),
                    range: destination_after(src, start),
                    blockquote: block.blockquote,
                });
                continue;
            }
            _ => {}
        }

        let heading = matches!(block.kind, Kind::Heading);
        let paragraph = matches!(block.kind, Kind::Paragraph);
        let table = matches!(block.kind, Kind::TableCell);
        let context = Context {
            heading,
            blockquote: block.blockquote,
            plain: paragraph && !block.blockquote,
            paragraph,
            list_item: block.list_item.is_some(),
            table,
            ..Context::default()
        };
        let children = inline::parse(
            src,
            &block.content,
            context,
            &blocks.references,
            &blocks.footnotes,
            &mut document,
            render,
        );
        if table {
            let index = document
                .tables
                .partition_point(|table| table.range.start <= block.range.start);
            push_line_breaks(src, &children, &mut document.tables[index - 1].line_breaks);
            document.table_cells.push(block.range);
            continue;
        }

        let block = Paragraph {
            range: block.range,
            blockquote: block.blockquote,
            footnote: block.footnote,
            list_item_index: block.list_item,
            next_block: block.next_block,
            children,
            lines: if block.blockquote {
                block.content
            } else {
                Vec::new()
            },
            list_sentences: OnceLock::new(),
        };
        if heading {
            document.headings.push(block);
        } else {
            document.paragraphs.push(block);
        }
    }
    document
}

/// 表示上の行を分ける、ハード改行とHTMLの `<br>` の開始位置を `breaks` に出現順に足す
pub fn push_line_breaks(src: &str, inlines: &[Inline], breaks: &mut Vec<usize>) {
    for inline in inlines {
        // 本文の範囲に入らないラベル ([x][]・[x]) の中の改行は、表示上の行を分けない。
        if matches!(inline.kind, InlineKind::LinkReference { full: false }) {
            continue;
        }
        if is_line_break(src, inline) {
            breaks.push(inline.range.start);
        }
        push_line_breaks(src, &inline.children, breaks);
    }
}

pub(crate) fn is_line_break(src: &str, inline: &Inline) -> bool {
    match inline.kind {
        InlineKind::Break => true,
        InlineKind::Html => {
            let tag = &src[inline.range.clone()];
            is_html_break(tag)
        }
        _ => false,
    }
}

fn is_html_break(tag: &str) -> bool {
    tag.get(..3)
        .is_some_and(|name| name.eq_ignore_ascii_case("<br"))
        && tag[3..].starts_with(['>', '/', ' ', '\t', '\r', '\n'])
}

/// HTML内の `<!--` から次の `-->` までをコメントとして集める
fn collect_html_comments(src: &str, range: Range<usize>, comments: &mut Vec<HtmlComment>) {
    let mut from = range.start;
    while let Some(open) = src[from..range.end].find("<!--") {
        let start = from + open;
        let content_start = start + "<!--".len();
        let Some(close) = src[content_start..range.end].find("-->") else {
            break;
        };
        let content_end = content_start + close;
        comments.push(HtmlComment {
            start,
            content: content_start..content_end,
        });
        from = content_end + "-->".len();
    }
}

/// `start` の `[` で始まる参照リンクの定義の、ラベルを閉じる `]` の位置。CommonMarkのリンクのラベルは退避していない
/// 角括弧を含まず、コードスパンより優先するので、バッククォートは数えずに最初の `]` で終える
fn definition_label_end(src: &str, start: usize) -> usize {
    let bytes = src.as_bytes();
    let mut i = start + 1;
    while bytes[i] != b']' {
        i += if bytes[i] == b'\\' { 2 } else { 1 };
    }
    i
}

/// `start` (`](` か `]:` の直後) から空白を飛ばした先の、リンクの宛先の元のソース上の範囲。`<` で囲めばその内側で、
/// そうでなければ空白か、対にならない `)` の手前までである
fn destination_after(src: &str, start: usize) -> Range<usize> {
    let bytes = src.as_bytes();
    let mut i = start;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if bytes.get(i) == Some(&b'<') {
        let start = i + 1;
        let mut i = start;
        while i < bytes.len() && bytes[i] != b'>' {
            i += if bytes[i] == b'\\' { 2 } else { 1 };
        }
        return start..i.min(bytes.len());
    }
    let start = i;
    let mut depth = 0;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !bytes[i].is_ascii_control() {
        match bytes[i] {
            b'\\' => i += 1,
            b'(' => depth += 1,
            b')' if depth == 0 => break,
            b')' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    start..i.min(bytes.len())
}

/// `start` から始まる画像のaltの終わり (対応する `]` の位置) を返す。`image` は、元のソースの先頭から画像の
/// 終わりまでである。元のソースの括弧を数える。CommonMarkと同じく、
/// altの中の対になった `[` `]`、エスケープした `\]`、コードスパンの中の `[` `]` では終わらない
fn alt_end(image: &str, start: usize) -> usize {
    let bytes = image.as_bytes();
    let mut depth = 0;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'`' => {
                let run = backtick_run(bytes, i);
                // 閉じの並びが無いバッククォートは、コードスパンを始めず文字のまま残る
                i = code_span_end(bytes, i + run, run).unwrap_or(i + run);
                continue;
            }
            b'[' => depth += 1,
            b']' if depth == 0 => return i,
            b']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    // 自動リンクやHTMLのタグの中の `]` など、上で数えない書き方のaltでは、画像の最後の `](` を終わりとみなす
    image[start..]
        .rfind("](")
        .map_or(bytes.len(), |end| start + end)
}

/// altの元のソースの範囲 `alt` から、入れ子のリンクと画像の宛先とtitle (`](…)`) を除いた範囲の並び。altを閉じる `]` は
/// `alt` の外にあるので、`alt` の中の `](` はどれも入れ子のリンクか画像の文字列の終わりである。宛先とtitleがリンクの形に
/// ならない `](` は、文字のまま残す
fn alt_pieces(src: &str, alt: Range<usize>) -> Vec<Range<usize>> {
    let source = &src[..alt.end];
    let bytes = source.as_bytes();
    let mut pieces = Vec::new();
    let mut start = alt.start;
    let mut i = alt.start;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'`' => {
                let run = backtick_run(bytes, i);
                i = code_span_end(bytes, i + run, run).unwrap_or(i + run);
                continue;
            }
            b']' if bytes.get(i + 1) == Some(&b'(') => {
                if let Some(end) = resource_end(source, i + 1) {
                    pieces.push(start..i);
                    start = end;
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    pieces.push(start..alt.end);
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

/// `open` の `(` から始まるインラインのリンクの宛先とtitleを閉じる `)` の直後の位置。`source` の末尾までに閉じないか、
/// 宛先とtitleの後ろが `)` でなければ `None` を返す
fn resource_end(source: &str, open: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let skip_whitespace = |mut i: usize| {
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        i
    };
    let destination = destination_after(source, open + 1);
    // `<…>` の宛先の範囲は `<` と `>` の内側なので、閉じの `>` を飛ばす
    let mut i = destination.end + usize::from(bytes[destination.start - 1] == b'<');
    i = skip_whitespace(i);
    if let Some(&quote) = bytes.get(i).filter(|&&b| matches!(b, b'"' | b'\'' | b'(')) {
        let close = if quote == b'(' { b')' } else { quote };
        i += 1;
        while *bytes.get(i)? != close {
            i += if bytes[i] == b'\\' { 2 } else { 1 };
        }
        i = skip_whitespace(i + 1);
    }
    (bytes.get(i) == Some(&b')')).then_some(i + 1)
}

/// `i` から続くバッククォートの数
fn backtick_run(bytes: &[u8], i: usize) -> usize {
    bytes[i..].iter().take_while(|&&b| b == b'`').count()
}

/// `from` より後ろで、長さがちょうど `run` のバッククォートの並びを探し、その並びの直後の位置を返す
fn code_span_end(bytes: &[u8], from: usize, run: usize) -> Option<usize> {
    let mut i = from;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let len = backtick_run(bytes, i);
        if len == run {
            return Some(i + len);
        }
        i += len;
    }
    None
}

/// `text` のうち、`（` と対にならない最初の `）` から終わりまでの範囲を返す。`start` は `text` のソース上の開始位置
pub(crate) fn after_unmatched_closing_paren(text: &str, start: usize) -> Option<Range<usize>> {
    let mut depth = 0;
    for (offset, c) in text.char_indices() {
        match c {
            '（' => depth += 1,
            '）' if depth == 0 => return Some(start + offset..start + text.len()),
            '）' => depth -= 1,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prose(src: &str) -> Vec<&str> {
        parse(src)
            .texts
            .into_iter()
            .map(|p| &src[p.range])
            .collect()
    }

    #[test]
    fn collects_text_from_prose_blocks() {
        assert_eq!(
            prose("# 見出し\n\n段落\n\n- リスト\n\n> 引用\n"),
            vec!["見出し", "段落", "リスト", "引用"]
        );
    }

    fn in_heading(src: &str) -> Vec<(&str, bool)> {
        parse(src)
            .texts
            .into_iter()
            .map(|p| (&src[p.range], p.context.heading))
            .collect()
    }

    #[test]
    fn marks_text_inside_atx_and_setext_headings() {
        assert_eq!(
            in_heading("# 見出し **強調**\n\n段落\n\n設定 A\n===\n"),
            vec![
                ("見出し ", true),
                ("強調", true),
                ("段落", false),
                ("設定 A", true)
            ]
        );
    }

    fn contexts(src: &str) -> Vec<(&str, Context)> {
        parse(src)
            .texts
            .into_iter()
            .map(|p| (&src[p.range], p.context))
            .collect()
    }

    #[test]
    fn marks_the_context_of_each_text_by_its_ancestors() {
        let paragraph = Context {
            paragraph: true,
            ..Context::default()
        };
        let plain = Context {
            plain: true,
            ..paragraph
        };
        assert_eq!(
            contexts(
                "段 *強 [リ](u)* **太** [参][r] ~~消~~\n\n- 項\n\n> 引\n\n| 表 |\n| - |\n\n# 見\n\n[r]: u\n"
            ),
            vec![
                ("段 ", plain),
                (
                    "強 ",
                    Context {
                        emphasis: true,
                        ..paragraph
                    }
                ),
                (
                    "リ",
                    Context {
                        emphasis: true,
                        link: true,
                        ..paragraph
                    }
                ),
                (" ", plain),
                (
                    "太",
                    Context {
                        strong: true,
                        ..paragraph
                    }
                ),
                (" ", plain),
                (
                    "参",
                    Context {
                        link_reference: true,
                        ..paragraph
                    }
                ),
                (" ", plain),
                (
                    "消",
                    Context {
                        delete: true,
                        ..paragraph
                    }
                ),
                (
                    "項",
                    Context {
                        list_item: true,
                        ..plain
                    }
                ),
                (
                    "引",
                    Context {
                        blockquote: true,
                        ..paragraph
                    }
                ),
                (
                    "表",
                    Context {
                        table: true,
                        ..Context::default()
                    }
                ),
                (
                    "見",
                    Context {
                        heading: true,
                        ..Context::default()
                    }
                ),
            ]
        );
    }

    #[test]
    fn ends_quotes_and_list_items_at_a_line_without_their_markers_after_a_table() {
        let quoted = Context {
            blockquote: true,
            table: true,
            ..Context::default()
        };
        let listed = Context {
            list_item: true,
            table: true,
            ..Context::default()
        };
        let outside = Context {
            plain: true,
            paragraph: true,
            ..Context::default()
        };
        for (src, expected) in [
            (
                "> | 表 |\n> | - |\n外\n",
                vec![("表", quoted), ("外", outside)],
            ),
            (
                "> | 表 |\n> | - |\n> | 行 |\n外\n",
                vec![("表", quoted), ("行", quoted), ("外", outside)],
            ),
            (
                "> | 表 |\n> | - |\n| 外 |\n",
                vec![("表", quoted), ("| 外 |", outside)],
            ),
            (
                "> > | 表 |\n> > | - |\n外\n",
                vec![("表", quoted), ("外", outside)],
            ),
            (
                "> - | 表 |\n>   | - |\n外\n",
                vec![
                    (
                        "表",
                        Context {
                            list_item: true,
                            ..quoted
                        },
                    ),
                    ("外", outside),
                ],
            ),
            (
                "- | 表 |\n  | - |\n外\n",
                vec![("表", listed), ("外", outside)],
            ),
            (
                "- 項\n  | 表 |\n  | - |\n外\n",
                vec![
                    (
                        "項",
                        Context {
                            list_item: true,
                            ..outside
                        },
                    ),
                    ("表", listed),
                    ("外", outside),
                ],
            ),
        ] {
            assert_eq!(contexts(src), expected, "{src:?}");
        }
    }

    #[test]
    fn keeps_a_line_without_container_markers_in_the_paragraph_it_continues() {
        let quoted = Context {
            blockquote: true,
            paragraph: true,
            ..Context::default()
        };
        let listed = Context {
            list_item: true,
            plain: true,
            paragraph: true,
            ..Context::default()
        };
        for (src, expected) in [
            ("> 段\n外\n", vec![("段\n外", quoted)]),
            ("- 段\n外\n", vec![("段\n外", listed)]),
            // 区切り行がリスト項目の字下げを欠くので、表にならず段落が続く
            (
                "> - | 表 |\n> | - |\n外\n",
                vec![(
                    "| 表 |\n> | - |\n外",
                    Context {
                        list_item: true,
                        ..quoted
                    },
                )],
            ),
            // 内側のコンテナーの記号を欠く行は段落の続きなので、その後の行は区切り行にならない
            (
                "> > > 段\n> > 続\n> > | - |\n外\n",
                vec![("段\n> > 続\n> > | - |\n外", quoted)],
            ),
            (
                "> > - 段\n> > 続\n> > | - |\n外\n",
                vec![(
                    "段\n> > 続\n> > | - |\n外",
                    Context {
                        list_item: true,
                        ..quoted
                    },
                )],
            ),
            // 段落の続きの行は表の見出し行にならないので、次の行も区切り行にならない
            (
                "> 段\n続 | 行\n> | - |\n外\n",
                vec![("段\n続 | 行\n> | - |\n外", quoted)],
            ),
            (
                "- 段\n続 | 行\n  | - |\n外\n",
                vec![("段\n続 | 行\n  | - |\n外", listed)],
            ),
            // 入れ子のコンテナーの中で表や段落が続いた後でも、記号を省いた段落の続きはその段落と同じコンテナーに入る
            (
                "> - 段\n>\n>   | 表 |\n>   | - |\n> 段\n外\n",
                vec![
                    (
                        "段",
                        Context {
                            list_item: true,
                            ..quoted
                        },
                    ),
                    (
                        "表",
                        Context {
                            blockquote: true,
                            list_item: true,
                            table: true,
                            ..Context::default()
                        },
                    ),
                    ("段\n外", quoted),
                ],
            ),
            (
                "> - 段\n>\n>   段\n> | - |\n外\n",
                vec![
                    (
                        "段",
                        Context {
                            list_item: true,
                            ..quoted
                        },
                    ),
                    (
                        "段\n> | - |\n外",
                        Context {
                            list_item: true,
                            ..quoted
                        },
                    ),
                ],
            ),
            (
                "- 段\n\n  - 段\n\n    | 表 |\n    | - |\n  段\n外\n",
                vec![
                    ("段", listed),
                    ("段", listed),
                    (
                        "表",
                        Context {
                            list_item: true,
                            table: true,
                            ..Context::default()
                        },
                    ),
                    ("段\n外", listed),
                ],
            ),
        ] {
            assert_eq!(contexts(src), expected, "{src:?}");
        }
    }

    #[test]
    fn treats_text_after_a_bare_url_as_outside_the_link() {
        assert_eq!(
            contexts("公式（https://example.com）を参照"),
            vec![
                (
                    "公式（",
                    Context {
                        plain: true,
                        paragraph: true,
                        ..Context::default()
                    }
                ),
                (
                    "）を参照",
                    Context {
                        plain: true,
                        paragraph: true,
                        ..Context::default()
                    }
                ),
            ]
        );
    }

    #[test]
    fn marks_text_after_a_bare_url_inside_a_heading() {
        assert_eq!(
            in_heading(
                "# 公式（https://example.com）の説明\n\n本文（https://example.com）の説明\n"
            ),
            vec![
                ("公式（", true),
                ("）の説明", true),
                ("本文（", false),
                ("）の説明", false)
            ]
        );
    }

    #[test]
    fn collects_text_inside_inline_elements() {
        assert_eq!(
            prose("a **強調** ~~消し~~ [文字](https://example.com) <span>中</span> b"),
            vec!["a ", "強調", " ", "消し", " ", "文字", " ", "中", " b"]
        );
    }

    #[test]
    fn collects_table_cells_and_footnote_bodies() {
        assert_eq!(
            prose("| 列 |\n| - |\n| セル |\n\n脚注[^1]\n\n[^1]: 本文\n"),
            vec!["列", "セル", "脚注", "本文"]
        );
    }

    #[test]
    fn excludes_code_html_and_front_matter() {
        assert_eq!(
            prose("---\na: 語 A\n---\n\n```\n語 A\n```\n\n<div>\n語 A\n</div>\n\n`語 A` 外\n"),
            vec![" 外"]
        );
        assert_eq!(prose("+++\na = \"語 A\"\n+++\n\n外\n"), vec!["外"]);
    }

    #[test]
    fn excludes_autolinks_and_bare_urls() {
        assert_eq!(
            prose("<https://example.com> と https://example.com と www.example.com と"),
            vec![" と ", " と ", " と"]
        );
    }

    #[test]
    fn keeps_escapes_and_character_references_in_the_original_form() {
        assert_eq!(prose("a\\*b &amp; c"), vec!["a\\*b &amp; c"]);
    }

    #[test]
    fn excludes_image_alt_text_and_link_destinations() {
        assert_eq!(
            prose("![代替 A](a.png) [文字](<語 A> \"題 A\") 外"),
            vec![" ", "文字", " 外"]
        );
    }

    #[test]
    fn excludes_shortcut_and_collapsed_reference_link_text_but_keeps_full_reference_link_text() {
        assert_eq!(
            prose(
                "詳細は[設定 API]を参照。\n\n別に[設定 API][]と[文字][設定 API]も。\n\n[設定 API]: https://example.com/api\n"
            ),
            vec!["詳細は", "を参照。", "別に", "と", "文字", "も。"]
        );
    }

    #[test]
    fn treats_reference_link_text_without_definition_as_prose() {
        assert_eq!(
            prose("[設定 API] と [設定 API][]\n"),
            vec!["[設定 API] と [設定 API][]"]
        );
    }

    #[test]
    fn ends_bare_urls_at_the_first_unmatched_fullwidth_closing_paren() {
        assert_eq!(
            prose("公式サイト（https://example.com）を参照する。"),
            vec!["公式サイト（", "）を参照する。"]
        );
    }

    #[test]
    fn keeps_balanced_fullwidth_parens_inside_bare_urls() {
        assert_eq!(
            prose("公式サイト（https://ja.wikipedia.org/wiki/東京（駅））を参照する。"),
            vec!["公式サイト（", "）を参照する。"]
        );
        assert_eq!(
            prose("https://ja.wikipedia.org/wiki/東京（駅） の記事"),
            vec![" の記事"]
        );
    }

    #[test]
    fn keeps_fullwidth_parens_inside_autolinks() {
        assert_eq!(prose("<https://example.com/a）b> 外"), vec![" 外"]);
    }

    fn paragraphs(src: &str) -> Vec<(&str, bool, bool, bool)> {
        parse(src)
            .paragraphs
            .into_iter()
            .map(|p| {
                (
                    &src[p.range],
                    p.blockquote,
                    p.list_item_index.is_some(),
                    p.footnote,
                )
            })
            .collect()
    }

    #[test]
    fn collects_paragraphs_outside_headings_and_table_cells_with_their_containers() {
        assert_eq!(
            paragraphs("段\n\n- 項\n\n> 引\n\n# 見\n\n| 表 |\n| - |\n\n文[^1]\n\n[^1]: 脚\n"),
            vec![
                ("段", false, false, false),
                ("項", false, true, false),
                ("引", true, false, false),
                ("文[^1]", false, false, false),
                ("脚", false, false, true),
            ]
        );
    }

    #[test]
    fn collects_outermost_blockquotes_and_footnote_definitions_as_containers() {
        let src = "本文\n\n> 引用\n> > 入れ子\n\n- > リストの中の引用\n\n[^1]: 脚注\n    > 脚注の中の引用\n\n本文\n";
        let containers: Vec<&str> = parse(src)
            .containers
            .into_iter()
            .map(|range| src[range].trim_end())
            .collect();
        assert_eq!(
            containers,
            [
                "> 引用\n> > 入れ子",
                "> リストの中の引用",
                "[^1]: 脚注\n    > 脚注の中の引用",
            ]
        );
    }

    #[test]
    fn collects_atx_and_setext_headings_with_inline_children_and_blockquote_flag() {
        let src = "# 見 **太**\n\n段\n\n設定\n===\n\n> ## 引\n";
        let headings: Vec<(&str, bool, Vec<String>)> = parse(src)
            .headings
            .into_iter()
            .map(|h| {
                let texts = h.children.iter().map(|c| c.text.clone()).collect();
                (&src[h.range], h.blockquote, texts)
            })
            .collect();
        assert_eq!(
            headings,
            vec![
                (
                    "# 見 **太**",
                    false,
                    vec!["見 ".to_owned(), "太".to_owned()]
                ),
                ("設定\n===", false, vec!["設定".to_owned()]),
                ("## 引", true, vec!["引".to_owned()]),
            ]
        );
    }

    #[test]
    fn collects_list_items_in_order_with_the_innermost_item_of_each_paragraph() {
        let src = "- 親\n  - 子\n\n  続き\n- 次\n\n段\n";
        let document = parse(src);
        let items: Vec<&str> = document
            .list_items
            .iter()
            .map(|item| &src[item.range.clone()])
            .collect();
        assert_eq!(items, vec!["- 親\n  - 子\n\n  続き", "- 子", "- 次"]);
        let paragraphs: Vec<(&str, Option<usize>)> = document
            .paragraphs
            .iter()
            .map(|p| (&src[p.range.clone()], p.list_item_index))
            .collect();
        assert_eq!(
            paragraphs,
            vec![
                ("親", Some(0)),
                ("子", Some(1)),
                ("続き", Some(0)),
                ("次", Some(2)),
                ("段", None)
            ]
        );
    }

    #[test]
    fn numbers_each_list_and_gives_nested_lists_their_own_number() {
        let src = "- a\n  - b\n  - c\n- d\n\n段\n\n* e\n";
        let lists: Vec<(&str, usize)> = parse(src)
            .list_items
            .iter()
            .map(|item| (&src[item.range.start + 2..item.range.start + 3], item.list))
            .collect();
        assert_eq!(
            lists,
            vec![("a", 0), ("b", 1), ("c", 1), ("d", 0), ("e", 2)]
        );
    }

    #[test]
    fn collects_inline_images_with_the_source_range_of_their_alt() {
        let src =
            "![図 \\] [a] 図](x.png \"t\") ![](y.png) ![参照][r]\n\n# ![見](z.png)\n\n[r]: u\n";
        let alts: Vec<(Vec<&str>, bool)> = parse(src)
            .inline_nodes
            .into_iter()
            .filter_map(|node| match node.kind {
                InlineNodeKind::Image { alt } => Some((
                    alt.into_iter().map(|piece| &src[piece]).collect(),
                    node.heading,
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            alts,
            vec![
                (vec!["図 \\] [a] 図"], false),
                (vec![], false),
                (vec!["見"], true)
            ]
        );
    }

    /// 文書の画像ごとの、altの範囲の文字列の並び
    fn image_alts(src: &str) -> Vec<Vec<&str>> {
        parse(src)
            .inline_nodes
            .into_iter()
            .filter_map(|node| match node.kind {
                InlineNodeKind::Image { alt } => {
                    Some(alt.into_iter().map(|piece| &src[piece]).collect())
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn leaves_the_destinations_and_titles_of_nested_links_and_images_out_of_an_image_alt() {
        assert_eq!(image_alts("![a ![x](y.png) c](d)\n"), [vec!["a ![x", " c"]]);
        assert_eq!(
            image_alts("![a [b](<u v> 't\\'') c](d)\n"),
            [vec!["a [b", " c"]]
        );
        assert_eq!(image_alts("![[a](u (t)) c](d)\n"), [vec!["[a", " c"]]);
        assert_eq!(image_alts("![[a](u \"t\")](d)\n"), [vec!["[a"]]);
        // 宛先の後ろが `)` でない `](` は、リンクにならないので文字のまま残る
        assert_eq!(image_alts("![a [b](u v) c](d)\n"), [vec!["a [b](u v) c"]]);
        // コードスパンの中の `](` と、altの末尾で閉じない宛先とtitleは、範囲を区切らない
        assert_eq!(image_alts("![a `](x)` b](d)\n"), [vec!["a `](x)` b"]]);
        assert_eq!(image_alts("![a [b](<u](d)\n"), [vec!["a [b](<u"]]);
        assert_eq!(image_alts("![a [b](u \"t](d)\n"), [vec!["a [b](u \"t"]]);
        assert_eq!(
            image_alts("![日本語[b](u\\)](d)\n"),
            [vec!["日本語[b](u\\)"]]
        );
    }

    #[test]
    fn does_not_end_an_image_alt_at_brackets_inside_a_code_span() {
        assert_eq!(image_alts("![a `[` b](x.png)\n"), [vec!["a `[` b"]]);
        assert_eq!(image_alts("![a `]` b](x.png)\n"), [vec!["a `]` b"]]);
        assert_eq!(image_alts("![a `[` b](x.png) c]\n"), [vec!["a `[` b"]]);
        assert_eq!(image_alts("![a ``x`]`` b](x.png)\n"), [vec!["a ``x`]`` b"]]);
    }

    #[test]
    fn ends_a_list_item_at_its_last_block_before_a_blank_line_inside_a_blockquote() {
        let src = "> - a\n>\n> - b\n";
        let items: Vec<&str> = parse(src)
            .list_items
            .iter()
            .map(|item| &src[item.range.clone()])
            .collect();
        assert_eq!(items, vec!["- a", "- b"]);
    }

    #[test]
    fn marks_the_next_block_only_for_paragraphs_directly_under_the_document() {
        let src = "a\n\n```\nx\n```\n\nb\n- c\n\nd\n\n> e\n\nf\n\n| g |\n| - |\n\nh\n\n# i\n\n> j\n>\n> - k\n";
        let next: Vec<(&str, Option<BlockKind>)> = parse(src)
            .paragraphs
            .iter()
            .map(|p| (&src[p.range.clone()], p.next_block))
            .collect();
        assert_eq!(
            next,
            vec![
                ("a", Some(BlockKind::CodeBlock)),
                (
                    "b",
                    Some(BlockKind::List {
                        first_item: 0,
                        count: 1
                    })
                ),
                ("c", None),
                ("d", Some(BlockKind::Blockquote)),
                ("e", None),
                ("f", Some(BlockKind::Table)),
                ("h", None),
                ("j", None),
                ("k", None),
            ]
        );
    }

    #[test]
    fn collects_inline_nodes_anywhere_except_bare_urls_and_reference_links() {
        let src = "# 見 `a`\n\n[**b** *c*](u) <https://e.com> https://e.com [d][r]\n\n| `e` |\n| - |\n\n[r]: u\n";
        let nodes: Vec<(&str, InlineNodeKind, bool)> = parse(src)
            .inline_nodes
            .into_iter()
            .map(|node| (&src[node.range], node.kind, node.heading))
            .collect();
        assert_eq!(
            nodes,
            vec![
                ("`a`", InlineNodeKind::Code, true),
                ("[**b** *c*](u)", InlineNodeKind::Link, false),
                ("**b**", InlineNodeKind::Strong, false),
                ("*c*", InlineNodeKind::Emphasis, false),
                ("<https://e.com>", InlineNodeKind::Link, false),
                ("`e`", InlineNodeKind::Code, false),
            ]
        );
    }

    fn inline_texts(src: &str) -> Vec<(&str, String)> {
        parse(src).paragraphs[0]
            .children
            .iter()
            .map(|inline| (&src[inline.range.clone()], inline.text.clone()))
            .collect()
    }

    #[test]
    fn keeps_direct_text_as_source_and_resolves_text_inside_elements() {
        assert_eq!(
            inline_texts("a\\*b&amp;*c\\*d&amp;*`e` ![f](g)<br>h  \ni[^1]\n\n[^1]: x\n"),
            vec![
                ("a\\*b&amp;", "a\\*b&amp;".to_owned()),
                ("*c\\*d&amp;*", "c*d&".to_owned()),
                ("`e`", "e".to_owned()),
                (" ", " ".to_owned()),
                ("![f](g)", "f".to_owned()),
                ("<br>", String::new()),
                ("h", "h".to_owned()),
                ("  \n", String::new()),
                ("i", "i".to_owned()),
                ("[^1]", String::new()),
            ]
        );
    }

    #[test]
    fn keeps_a_bare_url_as_one_link_including_the_text_after_it() {
        let src = "公式（https://example.com）を参照。";
        let paragraph = &parse(src).paragraphs[0];
        let link = &paragraph.children[1];
        assert_eq!(&src[link.range.clone()], "https://example.com）を参照。");
        assert!(matches!(link.kind, InlineKind::Link { .. }));
    }

    /// HTMLのコメントの `<!--` の位置と中身
    fn comments(src: &str) -> Vec<(usize, &str)> {
        parse(src)
            .comments
            .into_iter()
            .map(|comment| (comment.start, &src[comment.content]))
            .collect()
    }

    #[test]
    fn collects_html_comments_in_blocks_and_inline() {
        assert_eq!(
            comments("<!-- a --> <!-- b -->\n\n> 引用 <!--c-->\n\n| 表 <!-- d --> |\n| --- |\n"),
            vec![(0, " a "), (11, " b "), (32, "c"), (48, " d ")]
        );
        assert_eq!(comments("日本<!--語-->本\n"), vec![(6, "語")]);
        assert_eq!(comments("<!---->\n"), vec![(0, "")]);
    }

    #[test]
    fn skips_html_comments_in_code_escapes_and_unclosed_comments() {
        for src in [
            "`<!-- a -->`\n",
            "```\n<!-- a -->\n```\n",
            "    <!-- a -->\n",
            "\\<!-- a -->\n",
            "<!-- 閉じない",
            "<!-- 閉じない\n\n段落\n",
            "段落 <!-- 閉じない",
            "<!--",
            "<!-->",
            "<!-- a --",
        ] {
            assert_eq!(comments(src), vec![], "{src:?}");
        }
        assert_eq!(comments("<!-- a --> <!-- 閉じない"), vec![(0, " a ")]);
    }
}
