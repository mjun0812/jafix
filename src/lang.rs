//! Markdownの本文から日本語・他言語・判定不能を判定し、連続する同言語の範囲を求める

use std::fmt::Write as _;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::Serialize;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::prose::{self, Document, Paragraph, Prose};

/// 本文の判定言語
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Ja,
    Other,
    Unknown,
}

impl Language {
    pub fn as_str(self) -> &'static str {
        match self {
            Language::Ja => "ja",
            Language::Other => "other",
            Language::Unknown => "unknown",
        }
    }
}

/// 連続する同言語のブロックをまとめた範囲
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageRange {
    pub language: Language,
    /// 元のソース上のバイト範囲
    pub range: Range<usize>,
}

/// 文書全体の判定言語と、連続する同言語の範囲の一覧
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detection {
    pub language: Language,
    /// 連続する同じ言語のブロックをまとめた範囲
    pub ranges: Vec<LanguageRange>,
    /// 文脈解決後の本文ブロックごとの範囲
    pub blocks: Vec<LanguageRange>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockKind {
    Paragraph,
    Heading,
    Table,
}

struct Block {
    range: Range<usize>,
    kind: BlockKind,
    counts: Counts,
    raw: Language,
    /// 短い英字の見出し (`## MCP` や `## Agent Skill` など) は、後続の確定ブロックがあればその言語に合わせる
    inherits_heading: bool,
    /// 入っている引用か脚注の定義の、`Document::containers` での番号。本文の流れの中なら `None`
    container: Option<usize>,
}

#[derive(Default)]
struct Counts {
    kana: usize,
    han: usize,
    other: usize,
    non_ascii_other: usize,
    /// `other` のうちハングルの文字
    hangul: usize,
    other_words: usize,
    /// 空白以外の本文があるか
    visible: bool,
    /// 本文が文末の記号 (`.`・`?`・`!`・`？`・`！`) で終わるか。文末の記号の後には閉じ引用符や閉じ括弧
    /// (`“Is this safe?”`) が続いてよい。太字や見出しの閉じ記号は本文に含まれないので数えない
    ends_with_sentence_mark: bool,
}

/// `\r\n`・`\n`・単独の `\r` を改行として数える行索引 (`prose::blocks` の改行規則に合わせる)
pub struct LineSpans {
    starts: Vec<usize>,
    spans: Vec<Range<usize>>,
}

impl LineSpans {
    pub fn new(src: &str) -> Self {
        let mut starts = Vec::new();
        let mut spans = Vec::new();
        let bytes = src.as_bytes();
        let mut start = 0;
        let mut i = 0;
        while i < bytes.len() {
            if matches!(bytes[i], b'\r' | b'\n') {
                starts.push(start);
                spans.push(start..i);
                if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
                start = i + 1;
            }
            i += 1;
        }
        if start < src.len() {
            starts.push(start);
            spans.push(start..src.len());
        }
        Self { starts, spans }
    }

    pub fn line(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset).max(1)
    }
}

/// `src` (`document` はその解析結果) の言語と、連続する同言語の範囲を求める
pub fn detect(src: &str, document: &Document) -> Detection {
    let blocks = collect_blocks(src, document);
    if blocks.is_empty() {
        return Detection {
            language: Language::Unknown,
            ranges: Vec::new(),
            blocks: Vec::new(),
        };
    }

    let doc_lang = document_language(&blocks);
    // 引用と脚注の定義は本文の流れの外にあるので、本文とそれぞれの引用・脚注の定義で別々に文脈をたどる。
    // 本文は、引用と脚注の定義の言語を引き継がない
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|&i| blocks[i].container);
    let mut headings: Vec<(Option<usize>, usize, usize)> = document
        .headings
        .iter()
        .map(|heading| {
            let start = heading.range.start;
            (
                container_of(&document.containers, start),
                start,
                heading_level(src, heading),
            )
        })
        .collect();
    headings.sort_by_key(|&(container, ..)| container);
    let mut resolved = vec![doc_lang; blocks.len()];
    for group in order.chunk_by(|&a, &b| blocks[a].container == blocks[b].container) {
        let container = blocks[group[0]].container;
        let part: Vec<&Block> = group.iter().map(|&i| &blocks[i]).collect();
        let first = headings.partition_point(|&(other, ..)| other < container);
        let last = headings.partition_point(|&(other, ..)| other <= container);
        let part_headings: Vec<(usize, usize)> = headings[first..last]
            .iter()
            .map(|&(_, start, level)| (start, level))
            .collect();
        let fallback = match container {
            None => document_language(part.iter().copied()),
            Some(_) => doc_lang,
        };
        for (&i, language) in group
            .iter()
            .zip(resolve_blocks(&part, &part_headings, fallback))
        {
            resolved[i] = language;
        }
    }

    let mut resolved_blocks: Vec<LanguageRange> = Vec::with_capacity(blocks.len());
    let mut ranges: Vec<LanguageRange> = Vec::new();
    for (block, language) in blocks.iter().zip(resolved) {
        resolved_blocks.push(LanguageRange {
            language,
            range: block.range.clone(),
        });
        if let Some(last) = ranges.last_mut()
            && last.language == language
        {
            last.range.end = block.range.end;
            continue;
        }
        ranges.push(LanguageRange {
            language,
            range: block.range.clone(),
        });
    }

    Detection {
        language: doc_lang,
        ranges,
        blocks: resolved_blocks,
    }
}

/// `position` を含む引用か脚注の定義の、`containers` での番号
fn container_of(containers: &[Range<usize>], position: usize) -> Option<usize> {
    let index = containers.partition_point(|container| container.start <= position);
    index
        .checked_sub(1)
        .filter(|&index| position < containers[index].end)
}

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[38;2;113;113;122m";

fn block_style(language: Language) -> &'static str {
    // ダーク・ライトどちらの端末でも読めるよう背景色と前景色を組で指定し、青と橙で区別しやすくする
    match language {
        Language::Ja => "\x1b[48;2;23;58;104;38;2;240;247;255m",
        Language::Other => "\x1b[48;2;120;53;15;38;2;255;247;237m",
        Language::Unknown => "\x1b[48;2;63;63;70;38;2;244;244;245m",
    }
}

fn gutter_style(language: Language) -> &'static str {
    match language {
        Language::Ja => "\x1b[38;2;96;165;250m",
        Language::Other => "\x1b[38;2;251;146;60m",
        Language::Unknown => "\x1b[38;2;161;161;170m",
    }
}

fn plain_marker(language: Language) -> char {
    match language {
        Language::Ja => 'J',
        Language::Other => 'O',
        Language::Unknown => '?',
    }
}

/// 本文ブロックに背景色を付け、左ガターで連続範囲のまとまりを示した可視化文字列を `out` に書く
pub fn render_visual(out: &mut String, path: &str, src: &str, detection: &Detection, color: bool) {
    push_sanitized(out, path);
    if color {
        let _ = writeln!(
            out,
            " ({})  {} ja {RESET} {} other {RESET} {} unknown {RESET} {DIM}(無色: 本文外){RESET}",
            detection.language.as_str(),
            block_style(Language::Ja),
            block_style(Language::Other),
            block_style(Language::Unknown),
        );
    } else {
        let _ = writeln!(
            out,
            " ({})  [J:ja O:other ?:unknown]",
            detection.language.as_str(),
        );
    }

    if src.is_empty() {
        return;
    }

    let line_spans = LineSpans::new(src);
    let line_ranges: Vec<(usize, usize, Language)> = detection
        .ranges
        .iter()
        .map(|span| {
            let start = line_spans.line(span.range.start);
            let end = line_spans.line(span.range.end.saturating_sub(1).max(span.range.start));
            (start, end, span.language)
        })
        .collect();

    let width = line_spans.spans.len().to_string().len().max(2);
    let mut range_cursor = 0;
    let mut block_cursor = 0;

    for (i, line_range) in line_spans.spans.iter().enumerate() {
        let line_no = i + 1;
        while range_cursor < line_ranges.len() && line_ranges[range_cursor].1 < line_no {
            range_cursor += 1;
        }
        let gutter_lang = line_ranges
            .get(range_cursor)
            .filter(|&&(start, end, _)| start <= line_no && line_no <= end)
            .map(|&(_, _, lang)| lang);

        if color {
            let _ = write!(out, "{DIM}{line_no:>width$} │{RESET}");
            match gutter_lang {
                Some(lang) => {
                    let _ = write!(out, "{}▌{RESET} ", gutter_style(lang));
                }
                None => out.push_str("  "),
            }
        } else {
            let marker = gutter_lang.map_or(' ', plain_marker);
            let _ = write!(out, "{line_no:>width$} |{marker} ");
        }

        while block_cursor < detection.blocks.len()
            && detection.blocks[block_cursor].range.end <= line_range.start
        {
            block_cursor += 1;
        }

        if !color {
            push_sanitized(out, &src[line_range.clone()]);
            out.push('\n');
            continue;
        }

        let mut pos = line_range.start;
        let mut idx = block_cursor;
        while idx < detection.blocks.len() && detection.blocks[idx].range.start < line_range.end {
            let block = &detection.blocks[idx];
            let seg_start = block.range.start.max(pos);
            let seg_end = block.range.end.min(line_range.end);
            if seg_start > pos {
                push_sanitized(out, &src[pos..seg_start]);
            }
            if seg_end > seg_start {
                out.push_str(block_style(block.language));
                push_sanitized(out, &src[seg_start..seg_end]);
                out.push_str(RESET);
                pos = seg_end;
            }
            idx += 1;
        }
        if pos < line_range.end {
            push_sanitized(out, &src[pos..line_range.end]);
        }
        out.push('\n');
    }
}

/// 入力に含まれる文字が端末の色や表示位置、周りの文字の表示順を変えないよう、タブ以外の制御文字と
/// 双方向の制御文字を可視表記にする
pub fn push_sanitized(out: &mut String, text: &str) {
    for c in text.chars() {
        if (c.is_control() && c != '\t') || is_bidi_control(c) {
            let code = u32::from(c);
            if code <= 0xFF {
                let _ = write!(out, "\\x{code:02x}");
            } else {
                let _ = write!(out, "\\u{{{code:04x}}}");
            }
        } else {
            out.push(c);
        }
    }
}

/// 段落・見出し・表を元のソースの出現順に集め、本文を持たないブロック (画像やインラインコードだけの段落など) は除く
fn collect_blocks(src: &str, document: &Document) -> Vec<Block> {
    // 単語を数える単位と、本文を読む行。段落と見出しはブロック全体を1つの単位にし、各行の中身 (引用記号やインデントを除く)
    // を読む。表はセルごとに単位を分ける
    let mut raw_blocks = Vec::with_capacity(
        document.paragraphs.len() + document.headings.len() + document.tables.len(),
    );
    raw_blocks.extend(document.paragraphs.iter().map(|p| {
        (
            p.range.clone(),
            BlockKind::Paragraph,
            std::slice::from_ref(&p.range),
            lines_or_whole(&p.lines, &p.range),
        )
    }));
    raw_blocks.extend(document.headings.iter().map(|h| {
        (
            h.range.clone(),
            BlockKind::Heading,
            std::slice::from_ref(&h.range),
            lines_or_whole(&h.lines, &h.range),
        )
    }));
    raw_blocks.extend(document.tables.iter().map(|table| {
        (
            table.range.clone(),
            BlockKind::Table,
            table.cells.as_slice(),
            table.cells.as_slice(),
        )
    }));
    raw_blocks.sort_by_key(|(range, ..)| range.start);

    let mut line_breaks = Vec::new();
    for block in document.paragraphs.iter().chain(&document.headings) {
        prose::push_line_breaks(src, &block.children, &mut line_breaks);
    }
    for table in &document.tables {
        line_breaks.extend(&table.line_breaks);
    }
    line_breaks.sort_unstable();

    raw_blocks
        .into_iter()
        .filter_map(|(range, kind, pieces, lines)| {
            let counts = count_block(src, &document.texts, &line_breaks, pieces, lines)?;
            let (raw, inherits_heading) = classify_block(kind, &counts);
            Some(Block {
                container: container_of(&document.containers, range.start),
                range,
                kind,
                counts,
                raw,
                inherits_heading,
            })
        })
        .collect()
}

/// 段落と見出しの本文を読む行。行の中身の範囲を持たない引用の外のブロックは、行の間に空白しかないので全体を1行として読む
fn lines_or_whole<'a>(lines: &'a [Range<usize>], range: &'a Range<usize>) -> &'a [Range<usize>] {
    if lines.is_empty() {
        std::slice::from_ref(range)
    } else {
        lines
    }
}

/// `pieces` に含まれる本文のうち、`lines` の中にある文字の種類を数える。単語は `pieces` の範囲ごとに数え直す。
/// `line_breaks` は文書の中で表示上の行を分ける位置を昇順に並べたもの。空白以外の本文が1つも無ければ `None` を返す
fn count_block(
    src: &str,
    texts: &[Prose],
    line_breaks: &[usize],
    pieces: &[Range<usize>],
    lines: &[Range<usize>],
) -> Option<Counts> {
    let mut counts = Counts::default();
    for piece in pieces {
        // 記法で分かれた本文をつないでから数える。記法を挟んだ分解形 (`e**` と `&#x301;`) も合成でき、単語も続く
        let mut text = String::new();
        let first = texts.partition_point(|prose| prose.range.end <= piece.start);
        let mut prev_end = piece.start;
        for prose in texts[first..]
            .iter()
            .take_while(|prose| prose.range.start < piece.end)
        {
            let start = prose.range.start.max(piece.start);
            let end = prose.range.end.min(piece.end);
            if start >= end {
                continue;
            }
            // 太字の記号・HTMLのタグ・リンクの宛先とタイトルは、中で改行しても表示されないので、それだけを挟んだ本文
            // (`Type**Script**`・`Power<wbr />Shell`) は同じ単語の続きとする。ハード改行と `<br>` だけが単語を区切る
            let next_break = line_breaks.partition_point(|&at| at < prev_end);
            if line_breaks.get(next_break).is_some_and(|&at| at < start) {
                text.push('\n');
            }
            prev_end = end;
            // 解析器は先頭のエスケープ (`\&`) のバックスラッシュを本文の範囲から外すので、戻してから解決する
            let start = if src[..start].ends_with('\\') {
                start - 1
            } else {
                start
            };
            // 行の外にある改行・引用記号・インデントは読まず、本文がそこを含めば (ソフト改行) 空白1つとして数える
            let first_line = lines.partition_point(|line| line.end <= start);
            let mut pos = start;
            for line in lines[first_line..]
                .iter()
                .take_while(|line| line.start < end)
            {
                if pos < line.start {
                    text.push('\n');
                }
                let raw = &src[pos.max(line.start)..end.min(line.end)];
                if raw.contains(['\\', '&']) {
                    text.push_str(&prose::decode_text(raw));
                } else {
                    text.push_str(raw);
                }
                pos = line.end;
            }
            if pos < end {
                text.push('\n');
            }
        }
        counts.add(&text);
    }
    counts.visible.then_some(counts)
}

impl Counts {
    /// 分解形 (`e` と結合アクセント、ハングルの字母、タミル文字の母音記号など) は、NFCで合成して合成形と同じ数の
    /// 文字として数える
    fn add(&mut self, text: &str) {
        // 直前の文字が日本語以外の単語の途中かどうか
        let mut in_other_word = false;
        // 表示されない文字 (ソフトハイフンや単語結合子) は、合成を妨げず単語も区切らないよう先に除く。
        // ゼロ幅スペースだけは単語の境界を示す文字なので、空白として扱う
        let visible = text.chars().filter_map(|c| match c {
            '\u{200B}' => Some(' '),
            c if is_default_ignorable(c) => None,
            c => Some(c),
        });
        for c in visible.nfc() {
            if !c.is_whitespace() {
                self.visible = true;
                if matches!(c, '.' | '?' | '!' | '？' | '！') {
                    self.ends_with_sentence_mark = true;
                } else if self.ends_with_sentence_mark && !is_closing_punctuation(c) {
                    self.ends_with_sentence_mark = false;
                }
            }
            // 長音記号と半角の濁点・半濁点は、全角で書いたときと数が揃うよう、仮名にも他言語の文字にも数えない
            if is_kana(c) {
                self.kana += 1;
                in_other_word = false;
            } else if is_han(c) {
                self.han += 1;
                in_other_word = false;
            } else if is_combining_mark(c) {
                // NFCで合成できない結合記号 (`a` と `U+030D`) は、前の文字の一部として単語を非ASCIIにする。
                // インド系文字の母音記号も、前の子音の一部として文字には数えない
                if in_other_word {
                    self.non_ascii_other += 1;
                }
            } else if c.is_alphabetic() && !matches!(c, 'ー' | 'ｰ' | 'ﾞ' | 'ﾟ') {
                self.other += 1;
                if !c.is_ascii_alphabetic() {
                    self.non_ascii_other += 1;
                }
                if is_hangul(c) {
                    self.hangul += 1;
                }
                if !in_other_word {
                    self.other_words += 1;
                    in_other_word = true;
                }
            } else if c.is_whitespace() {
                // 単語は空白 (と仮名・漢字) だけで区切る。記号と数字は単語を区切らないので、
                // `Node.js`・`i18n`・`Quick-Start` も1語と数える。英字を含まないまとまりは単語にならない
                in_other_word = false;
            }
        }
    }
}

/// 閉じ括弧 (Unicodeの一般カテゴリPe) と引用符 (Pi・Pf、開きと閉じを兼ねるASCIIと全角の引用符)。
/// ドイツ語式の `„…“` のように、Piの引用符で閉じる言語もある
fn is_closing_punctuation(c: char) -> bool {
    static CLOSING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"^[\p{Pe}\p{Pi}\p{Pf}"'＂＇]$"#).unwrap());
    CLOSING.is_match(c.encode_utf8(&mut [0; 4]))
}

/// 表示されない文字 (UnicodeのDefault_Ignorable_Code_Point)
fn is_default_ignorable(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFF8}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

/// 周りの文字の表示順を変える双方向の制御文字 (UnicodeのBidi_Control)
fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn is_kana(c: char) -> bool {
    matches!(
        c,
        '\u{3041}'..='\u{3096}'
            | '\u{309D}'..='\u{309F}'
            | '\u{30A1}'..='\u{30FA}'
            | '\u{30FD}'..='\u{30FF}'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{FF66}'..='\u{FF6F}'
            | '\u{FF71}'..='\u{FF9D}'
            | '\u{1AFF0}'..='\u{1AFFF}'
            | '\u{1B000}'..='\u{1B16F}'
    )
}

fn is_hangul(c: char) -> bool {
    matches!(
        c,
        '\u{1100}'..='\u{11FF}'
            | '\u{3131}'..='\u{318E}'
            | '\u{A960}'..='\u{A97F}'
            | '\u{AC00}'..='\u{D7A3}'
            | '\u{D7B0}'..='\u{D7FF}'
            | '\u{FFA0}'..='\u{FFDC}'
    )
}

fn is_han(c: char) -> bool {
    matches!(
        c,
        '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{20000}'..='\u{3FFFF}'
            | '々'
            | '〇'
            | '〻'
    )
}

/// ソースコードの断片は、別の断片の言語を引き継がない。静的な文言には仮名か漢字を求める。
pub(crate) fn is_source_text(text: &str, comment: bool, all_languages: bool) -> bool {
    let mut counts = Counts::default();
    counts.add(text);
    (comment || counts.kana + counts.han > 0)
        && (all_languages || classify_block(BlockKind::Paragraph, &counts).0 != Language::Other)
}

/// 仮名なしで中国語とみなす漢字数の下限。短い見出しや熟語だけのブロックは文脈に委ねる
const CHINESE_HAN_THRESHOLD: usize = 12;

fn classify_block(kind: BlockKind, counts: &Counts) -> (Language, bool) {
    if counts.kana > 0 {
        let ja = counts.kana + counts.han;
        // 英語見出しに1文字だけ例示で仮名が混ざる例 (`Hiragana, forms with さ, and synonyms`) と、
        // 日本語見出しの助詞1文字 (`Claude CodeとCodex`) は単独で決めず文脈に委ねる
        if kind == BlockKind::Heading && counts.kana == 1 && counts.han == 0 && counts.other >= 10 {
            return (Language::Unknown, false);
        }
        if ja * 5 >= counts.other {
            return (Language::Ja, false);
        }
        // 表はファイル名や単位など英数字のセルが多くなりやすいため、仮名を含む表は文脈に委ねる
        if kind != BlockKind::Table && ja * 10 < counts.other {
            return (Language::Other, false);
        }
        return (Language::Unknown, false);
    }

    if counts.han > 0 {
        if counts.han >= CHINESE_HAN_THRESHOLD {
            return (Language::Other, false);
        }
        // ハングルが漢字と同数以上あれば、漢字を併記した韓国語 (`한국어 (韓國語)`) とみなす
        if counts.hangul >= counts.han {
            return (Language::Other, false);
        }
        if counts.other >= 20 && counts.han <= 3 {
            return (Language::Other, false);
        }
        // 日本語の語を例に挙げた英語の段落 (`See 日本語 and 英語 docs.`)。英単語が2語以下の短い句は、
        // 日本語の文の一部 (英語の製品名と漢字の語の並び) のこともあるので文脈に委ねる。
        // 見出しと表は短く英数字が多くなりやすいため、この規則を当てはめない
        if kind == BlockKind::Paragraph && counts.other_words >= 3 && counts.other >= counts.han * 2
        {
            return (Language::Other, false);
        }
        return (Language::Unknown, false);
    }

    if counts.other > 0 {
        let short_heading = kind == BlockKind::Heading
            && counts.non_ascii_other == 0
            && counts.other_words <= 3
            && !counts.ends_with_sentence_mark;
        return (Language::Other, short_heading);
    }

    (Language::Unknown, false)
}

fn document_language<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Language {
    let mut ja_weight = 0usize;
    let mut other_weight = 0usize;
    let mut weak_other_weight = 0usize;
    let mut total_kana = 0usize;
    let mut total_han = 0usize;

    for block in blocks {
        total_kana += block.counts.kana;
        total_han += block.counts.han;
        match block.raw {
            Language::Ja => {
                // 日本語1文字はラテン文字より情報量が高いため重みを付ける
                ja_weight += (block.counts.kana + block.counts.han) * 2;
            }
            Language::Other if block.inherits_heading => {
                weak_other_weight += block.counts.other;
            }
            Language::Other => {
                other_weight += block.counts.other + block.counts.han * 2;
            }
            Language::Unknown => {}
        }
    }

    if ja_weight == 0 && other_weight == 0 {
        if weak_other_weight > 0 {
            return Language::Other;
        }
        if total_kana == 0 && total_han >= CHINESE_HAN_THRESHOLD {
            return Language::Other;
        }
        return Language::Unknown;
    }

    if ja_weight >= other_weight {
        Language::Ja
    } else {
        Language::Other
    }
}

/// 未判定の見出しと段落・表に、節の中の文脈から言語を決める。`headings` は本文のない見出しも含むすべての見出しの、
/// 開始位置と階層を出現順に並べたもの
fn resolve_blocks(
    blocks: &[&Block],
    headings: &[(usize, usize)],
    doc_lang: Language,
) -> Vec<Language> {
    let is_firm = |block: &Block| block.raw != Language::Unknown && !block.inherits_heading;
    // 見出しで区切った区間の番号 (その位置までにある見出しの数)。見出しは自分の区間の先頭になる
    let segment =
        |block: &Block| headings.partition_point(|&(start, _)| start <= block.range.start);

    let mut prev_firm: Vec<Option<Language>> = vec![None; blocks.len()];
    let mut seen = None;
    for (i, block) in blocks.iter().enumerate() {
        prev_firm[i] = seen;
        if is_firm(block) {
            seen = Some(block.raw);
        }
    }

    // `i` の区間の見出しの節 (次の同じか上位の階層の見出しの手前まで) で、`i` より後に最初に確定した言語。
    // 最初の見出しより前の区間では、最初の見出しの手前までを探す
    let in_section = |i: usize| {
        let own = segment(blocks[i]);
        let end = match own.checked_sub(1) {
            None => headings.first().map(|&(start, _)| start),
            Some(heading) => {
                let level = headings[heading].1;
                headings[own..]
                    .iter()
                    .find(|&&(_, other)| other <= level)
                    .map(|&(start, _)| start)
            }
        };
        blocks[i + 1..]
            .iter()
            .take_while(|block| end.is_none_or(|end| block.range.start < end))
            .find(|block| is_firm(block))
            .map(|block| block.raw)
    };

    let mut resolved = Vec::with_capacity(blocks.len());
    // 段落と表が引き継ぐ、同じ区間の直前の言語。見出しは区間の始まりなので、見出しの言語にする。
    // 本文のない見出し (インラインコードだけなど) で始まる区間では、直前の言語を持たない
    let mut context = None;
    let mut context_segment = None;
    // 直前の言語を持たない段落と表が使う、区間ごとの `in_section` の結果。区間の中でそうしたブロックより前には
    // 確定したブロックが無いので、区間の最初のそうしたブロックで1回だけ探せばよい
    let mut section_languages: Vec<Option<Option<Language>>> = vec![None; headings.len() + 1];
    for (i, block) in blocks.iter().enumerate() {
        if context_segment != Some(segment(block)) {
            context = None;
            context_segment = Some(segment(block));
        }
        let language = if block.inherits_heading {
            in_section(i).or(prev_firm[i]).unwrap_or(block.raw)
        } else if block.raw != Language::Unknown {
            block.raw
        } else if block.kind == BlockKind::Heading {
            in_section(i).or(prev_firm[i]).unwrap_or(doc_lang)
        } else {
            context
                .or_else(|| *section_languages[segment(block)].get_or_insert_with(|| in_section(i)))
                .or(prev_firm[i])
                .unwrap_or(doc_lang)
        };
        if block.kind == BlockKind::Heading || is_firm(block) {
            context = Some(language);
        }
        resolved.push(language);
    }
    resolved
}

/// 見出しの階層。ATX見出しは `#` の数、下線形式の見出しは下線が `=` なら1、`-` なら2
fn heading_level(src: &str, heading: &Paragraph) -> usize {
    let text = &src[heading.range.clone()];
    // ATX見出しは1行で、下線形式の見出しは最後の行が下線。単独CRの改行もある
    match text.rsplit_once(['\r', '\n']) {
        Some((_, underline)) if underline.contains('=') => 1,
        Some(_) => 2,
        None => text.trim_start().bytes().take_while(|&b| b == b'#').count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prose;

    fn run(src: &str) -> Detection {
        detect(src, &prose::parse(src))
    }

    #[test]
    fn detects_japanese_document_with_short_english_headings() {
        let src = "# 導入\n\n日本語の本文です。\n\n## MCP\n\nサーバーを起動します。\n";
        let result = run(src);
        assert_eq!(result.language, Language::Ja);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Ja);
        assert_eq!(result.ranges[0].range.start, 0);
        // 単語は空白だけで区切るので、`Node.js`・`i18n`・`Quick-Start` も1語と数える
        for title in [
            "Node.js Quick Start",
            "i18n Quick Start",
            "Internationalization Quick Start",
            "Step 2 Overview",
            "Quick-Start User Guide",
            "Quick\u{2010}Start User Guide",
            "Quick\u{2011}Start User Guide",
        ] {
            let result = run(&format!("## {title}\n\n手順です。\n"));
            assert_eq!(result.language, Language::Ja, "{title}");
            assert_eq!(range_languages_of(&result), [Language::Ja], "{title}");
        }
        for title in ["i18n Quick Start Guide", "What is Node?"] {
            assert_eq!(
                range_languages(&format!("## {title}\n\n手順です。\n")),
                [Language::Other, Language::Ja],
                "{title}"
            );
        }
    }

    #[test]
    fn detects_english_document_with_inline_japanese_code_and_single_kana() {
        let src = "# Rules\n\n## Hiragana, forms with さ, and synonyms\n\nEnable `ja-hiragana-fukushi` for `既に`.\n";
        let result = run(src);
        assert_eq!(result.language, Language::Other);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Other);
    }

    #[test]
    fn detects_mixed_english_and_japanese_sections() {
        let src = "# Overview\n\nThis is an English paragraph explaining the tool.\n\n## 導入\n\nここから日本語のセクションです。\n";
        let result = run(src);
        assert_eq!(result.ranges.len(), 2);
        assert_eq!(result.ranges[0].language, Language::Other);
        assert_eq!(result.ranges[1].language, Language::Ja);
        assert!(src[result.ranges[1].range.clone()].starts_with("## 導入"));
    }

    #[test]
    fn distinguishes_chinese_prose_from_japanese() {
        let src =
            "# 快速开始\n\n这是一个用于检查和修复文本的工具，可以自动发现常见问题并给出建议。\n";
        let result = run(src);
        assert_eq!(result.language, Language::Other);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Other);
    }

    #[test]
    fn detects_short_chinese_blocks_in_aggregate() {
        let src = "# 简介\n\n- 快速检查\n- 自动修复\n- 简单配置\n- 高效运行\n";
        let result = run(src);
        assert_eq!(result.language, Language::Other);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Other);
    }

    #[test]
    fn returns_unknown_for_code_only_and_short_kanji_only() {
        let code_only = "```rust\nfn main() {}\n```\n";
        assert_eq!(run(code_only).language, Language::Unknown);
        assert!(run(code_only).ranges.is_empty());

        let short_kanji = "設定\n";
        let result = run(short_kanji);
        assert_eq!(result.language, Language::Unknown);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Unknown);
    }

    #[test]
    fn keeps_japanese_table_with_english_cells_as_single_japanese_range() {
        let src = "次の表を確認します。\n\n| 対象 | matcher | コマンド |\n| --- | --- | --- |\n| Claude Code | `Edit` | `jafix hook claude` |\n\n以上です。\n";
        let result = run(src);
        assert_eq!(result.language, Language::Ja);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Ja);
    }

    #[test]
    fn keeps_japanese_benchmark_table_with_many_ascii_cells_as_japanese() {
        let src = "各行の結果です。\n\n| 場面 | ファイル | jafix | textlint | 倍率 |\n| --- | --- | ---: | ---: | ---: |\n| check | blocks-10.md (3.44 KiB) | 4.0ms / 7MiB | 104.7ms / 81MiB | 26倍 |\n| fix | blocks-100.md (34.4 KiB) | 4.7ms / 7MiB | 131.6ms / 111MiB | 28倍 |\n| hook | blocks-1000.md (344 KiB) | 10.6ms / 13MiB | 752.2ms / 216MiB | 71倍 |\n\n以上です。\n";
        let result = run(src);
        assert_eq!(result.language, Language::Ja);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Ja);
    }

    fn range_languages(src: &str) -> Vec<Language> {
        range_languages_of(&run(src))
    }

    fn range_languages_of(detection: &Detection) -> Vec<Language> {
        detection
            .ranges
            .iter()
            .map(|range| range.language)
            .collect()
    }

    #[test]
    fn excludes_paragraphs_of_only_code_images_and_whitespace() {
        for block in [
            "`cargo check` `cargo test`",
            "![図](diagram.png) `cargo test`",
        ] {
            assert!(run(&format!("{block}\n")).ranges.is_empty(), "{block}");

            let src = format!("本番用の手順です。\n\n{block}\n");
            let result = run(&src);
            assert_eq!(result.ranges.len(), 1, "{block}");
            assert_eq!(&src[result.ranges[0].range.clone()], "本番用の手順です。");
        }
    }

    #[test]
    fn keeps_escaped_character_reference_as_literal_text() {
        for src in ["\\&#x3042;\n", "&amp;#x3042;\n"] {
            let result = run(src);
            assert_eq!(result.language, Language::Other, "{src}");
            assert_eq!(result.ranges.len(), 1, "{src}");
            assert_eq!(&src[result.ranges[0].range.clone()], src.trim_end());
        }
        // エスケープしたバックスラッシュの後の文字参照は解決する
        assert_eq!(run("\\\\&#x3042;\n").language, Language::Ja);
    }

    #[test]
    fn separates_english_question_heading_written_with_markup() {
        for title in [
            "What is MCP?",
            "**What is MCP?**",
            "What is MCP&#63;",
            "What is MCP? ##",
            "What is MCP?\u{200B}",
            "What is MCP?&ZeroWidthSpace;",
            "What is MCP？",
            "What is MCP&#xff1f;",
            "“Is this safe?”",
            "\"Is this safe?\"",
            "「Is this safe?」",
            "〔Is this safe?〕",
            "„Is this safe?“",
            "»Is this safe?«",
            "＂Is this safe?＂",
            "＇Is this safe?＇",
        ] {
            let src = format!("## {title}\n\n日本語で説明します。\n");
            assert_eq!(
                range_languages(&src),
                [Language::Other, Language::Ja],
                "{title}"
            );
        }
    }

    #[test]
    fn counts_word_split_by_hidden_markup_as_one_word() {
        for title in [
            "TypeScript Quick Start",
            "Type**Script** Quick Start",
            "Power<wbr/>Shell Quick Start",
            "Power<wbr />Shell Quick Start",
            "[Type](https://example.com)Script Quick Start",
            "[Type](https://example.com \"Reference\")Script Quick Start",
        ] {
            let result = run(&format!("## {title}\n\n日本語で説明します。\n"));
            assert_eq!(result.language, Language::Ja, "{title}");
            assert_eq!(range_languages_of(&result), [Language::Ja], "{title}");
        }
        // 下線形式の見出しでは、タグやリンクのタイトルの中の改行は表示されないので単語を区切らない
        for title in [
            "Power<span\nclass=\"word\">Shell</span> Quick Start",
            "[Type](https://example.com \"Reference\ntitle\")Script Quick Start",
        ] {
            let result = run(&format!("{title}\n===\n\n日本語で説明します。\n"));
            assert_eq!(result.language, Language::Ja, "{title:?}");
            assert_eq!(range_languages_of(&result), [Language::Ja], "{title:?}");
        }
        // 本文の範囲に入らない参照リンクのラベルの中の改行は、単語を区切らない
        for (label, definition) in [
            ("release<br>check", "release<br>check"),
            ("release  \ncheck", "release check"),
        ] {
            let src = format!(
                "Post[{label}][]processing Quick Guide\n===\n\n日本語で説明します。\n\n[{definition}]: /guide\n"
            );
            let result = run(&src);
            assert_eq!(result.language, Language::Ja, "{label:?}");
            assert_eq!(range_languages_of(&result), [Language::Ja], "{label:?}");
        }
        // ハード改行と `<br>` は単語を区切るので、4語の見出しになる。ソフト改行も、装飾に接していても単語を区切る
        for title in [
            "Power\\\nShell Quick Start",
            "Power  \nShell Quick Start",
            "Power<br>Shell Quick Start",
            "Power<br />Shell Quick Start",
            "Power<BR/>Shell Quick Start",
            "Power\n**Shell** Quick Start",
            "**Power**\nShell Quick Start",
            "[Power](https://example.com)\nShell Quick Start",
            "Power\n<b>Shell</b> Quick Start",
        ] {
            let src = format!("{title}\n===\n\n日本語で説明します。\n");
            assert_eq!(
                range_languages(&src),
                [Language::Other, Language::Ja],
                "{title:?}"
            );
        }
    }

    #[test]
    fn inherits_language_of_section_heading_for_undecided_blocks() {
        // 漢字だけの箇条書きと表は、前の節の英語ではなく、見出しから始まる節の言語を引き継ぐ
        for heading in ["設定", "設定について"] {
            for items in [
                "- 必須項目\n- 推奨項目\n",
                "| 区分 |\n| --- |\n| 必須項目 |\n| 推奨項目 |\n",
            ] {
                let src = format!(
                    "This section is written in English.\n\n## {heading}\n\n{items}\n手順を順に説明します。\n"
                );
                assert_eq!(
                    range_languages(&src),
                    [Language::Other, Language::Ja],
                    "{heading} {items:?}"
                );
            }
        }
        // 未判定の見出しは、同じか上位の階層の次の見出しより先の節を参照しない
        let src = "# はじめに\n\n## 設定\n\n- 必須項目\n- 推奨項目\n\n## How to troubleshoot errors\n\nThis section is written in English.\n";
        let result = run(src);
        assert_eq!(range_languages_of(&result), [Language::Ja, Language::Other]);
        assert_eq!(
            &src[result.ranges[1].range.clone()],
            "## How to troubleshoot errors\n\nThis section is written in English."
        );
        // 本文のない見出しの下の未判定のブロックも、言語の決まらない見出しの下と同じく、小節を含めた節の中を探す
        for title in ["Tool", "`Tool`"] {
            let src = format!(
                "前の節の説明をします。\n\n## {title}\n\n- 必須項目\n\n### Details\n\nRead the installation instructions.\n"
            );
            let result = run(&src);
            assert_eq!(
                range_languages_of(&result),
                [Language::Ja, Language::Other],
                "{title}"
            );
            assert_eq!(
                &src[result.ranges[0].range.clone()],
                "前の節の説明をします。",
                "{title}"
            );
        }
        // 本文のない見出しも節を区切る
        for heading in ["tool", "`tool`"] {
            let src = format!(
                "以前の節の説明です。\n\n## {heading}\n\n- 必須項目\n\nRead the instructions for this command.\n"
            );
            let result = run(&src);
            assert_eq!(
                range_languages_of(&result),
                [Language::Ja, Language::Other],
                "{heading}"
            );
            assert_eq!(
                &src[result.ranges[0].range.clone()],
                "以前の節の説明です。",
                "{heading}"
            );
        }
    }

    #[test]
    fn keeps_blocks_of_only_brackets() {
        let src = "日本語の括弧です。\n\n- （\n- ）\n";
        let result = run(src);
        assert_eq!(range_languages_of(&result), [Language::Ja]);
        assert_eq!(result.ranges[0].range.end, src.trim_end().len());
        for title in ["\\(", "\\)"] {
            assert_eq!(
                range_languages(&format!("## {title}\n")),
                [Language::Unknown],
                "{title}"
            );
        }
    }

    #[test]
    fn splits_table_cell_text_at_br_tags() {
        for separator in [" ", "<br>"] {
            let src = format!(
                "日本語で説明します。\n\n| \u{1112}{separator}\u{1161}\u{11AB}국 (大韓民國) |\n| --- |\n"
            );
            assert_eq!(
                range_languages(&src),
                [Language::Ja, Language::Other],
                "{separator:?}"
            );
        }
    }

    #[test]
    fn ignores_table_cells_beyond_header_columns() {
        let visible_code =
            "| `status` |\n| --- |\n| `ok` | This field belongs to no visible column. |\n";
        let result = run(visible_code);
        assert_eq!(result.language, Language::Unknown);
        assert!(result.ranges.is_empty());

        let src = "| 状態 |\n| --- |\n| 正常です | This field belongs to no visible column. |\n";
        assert_eq!(run(src).language, Language::Ja);
    }

    #[test]
    fn counts_halfwidth_kana_like_fullwidth() {
        for (fullwidth, halfwidth) in [("ガイド", "ｶﾞｲﾄﾞ"), ("パイプ", "ﾊﾟｲﾌﾟ"), ("クーラー", "ｸｰﾗｰ")]
        {
            for template in [
                "## API {} Release Notes\n\nThis is the English body.\n",
                "## Developer API {} Setup\n\nSign in.\n",
            ] {
                let full = run(&template.replace("{}", fullwidth));
                let half = run(&template.replace("{}", halfwidth));
                assert_eq!(full.language, half.language, "{halfwidth} {template}");
                assert_eq!(
                    range_languages_of(&full),
                    range_languages_of(&half),
                    "{halfwidth} {template}"
                );
            }
        }
        assert_eq!(
            range_languages("## API ｶﾞｲﾄﾞ Release Notes\n\nThis is the English body.\n"),
            [Language::Ja, Language::Other]
        );
    }

    #[test]
    fn ignores_blockquote_markers_inside_multiline_prose() {
        for prefix in ["", "> "] {
            let src = format!("日本語で説明します。\n\n{prefix}&nbsp;\n{prefix}&nbsp;\n");
            let result = run(&src);
            assert_eq!(result.ranges.len(), 1, "{prefix:?}");
            assert_eq!(&src[result.ranges[0].range.clone()], "日本語で説明します。");
        }
        // 4個以上の空白で字下げした継続行の `>` は引用記号ではなく本文である
        for marker in [">", "\\>", "&gt;"] {
            let heading = format!("Is this valid?\n    {marker}\n===\n\n日本語で説明します。\n");
            assert_eq!(range_languages(&heading), [Language::Ja], "{marker}");
            let src = format!("日本語で説明します。\n\n&nbsp;\n    {marker} &nbsp;\n");
            let result = run(&src);
            assert_eq!(result.ranges.len(), 1, "{marker}");
            assert_eq!(result.ranges[0].range.end, src.trim_end().len(), "{marker}");
        }
    }

    #[test]
    fn applies_single_kana_exception_only_to_headings() {
        let english = "The particle は marks the topic of a sentence. It is pronounced differently when used in this position.\n";
        assert_eq!(run(english).language, Language::Other);
        let src = format!("日本語で説明します。\n\n{english}");
        assert_eq!(range_languages(&src), [Language::Ja, Language::Other]);
    }

    #[test]
    fn counts_decomposed_text_like_composed_text() {
        for src in [
            "## Caf\u{e9}\n\nお問い合わせください。\n",
            "# 한국어 안내입니다.\n\n日本語です。\n",
            "## தமிழ் மொழி\n\n日本です。\n",
            "# যোগাযোগ\n\n説明です。\n",
            "## ガイド\n\nThis is the English body of the guide.\n",
        ] {
            let decomposed: String = src.nfd().collect();
            assert_ne!(src, decomposed);
            let (nfc, nfd) = (run(src), run(&decomposed));
            assert_eq!(nfd.language, nfc.language, "{src:?}");
            assert_eq!(
                range_languages_of(&nfd),
                range_languages_of(&nfc),
                "{src:?}"
            );
        }
        // NFCで合成できない結合記号や、記法で前の英字と分かれた結合記号も、単語を非ASCIIにする
        for title in [
            "Cafe\u{301}",
            "Chia\u{30D}h",
            "Chia&#x30d;h",
            "Caf**e**&#x301; R**e**&#x301;sum**e**&#x301;",
            "Cafe<!-- -->&#x301;",
        ] {
            assert_eq!(
                range_languages(&format!("## {title}\n\nお問い合わせください。\n")),
                [Language::Other, Language::Ja],
                "{title:?}"
            );
        }
        // 記法や表示されない文字で字母が分かれていても、つないでから合成する
        for (title, body) in [
            ("한국어", "はい。"),
            ("한국 (大韓民國)", "日本語で説明します。"),
        ] {
            let composed = run(&format!("## {title}\n\n{body}\n"));
            let nfd: String = title.nfd().collect();
            let (head, tail) = nfd.split_at(nfd.chars().next().unwrap().len_utf8());
            for split in [
                format!("{head}<!---->{tail}"),
                format!("{head}&NoBreak;{tail}"),
            ] {
                let result = run(&format!("## {split}\n\n{body}\n"));
                assert_eq!(result.language, composed.language, "{split:?}");
                assert_eq!(
                    range_languages_of(&result),
                    range_languages_of(&composed),
                    "{split:?}"
                );
            }
        }
        // 合成できないハングルの字母は、互換字母と同じく1字ずつ数える
        for (letters, compatibility) in [
            ("\u{1161}", "\u{314F}"),
            ("\u{11A8}", "\u{3131}"),
            ("ᅡ-ᅣ-ᅥ-ᅧ-ᅩ-ᅭ-ᅮ-ᅲ-ᅳ-ᅵ-ᅢ", "ㅏ-ㅑ-ㅓ-ㅕ-ㅗ-ㅛ-ㅜ-ㅠ-ㅡ-ㅣ-ㅐ"),
        ] {
            let (jamo, compat) = (
                run(&format!("## {letters}\n\n日本語です。\n")),
                run(&format!("## {compatibility}\n\n日本語です。\n")),
            );
            assert_eq!(jamo.language, compat.language, "{letters:?}");
            assert_eq!(
                range_languages_of(&jamo),
                [Language::Other, Language::Ja],
                "{letters:?}"
            );
            assert_eq!(
                range_languages_of(&compat),
                range_languages_of(&jamo),
                "{letters:?}"
            );
        }
    }

    #[test]
    fn ignores_invisible_characters_inside_words() {
        for title in [
            "Password Reset Guide",
            "Pass&shy;word Reset Guide",
            "Pass&NoBreak;word Reset Guide",
        ] {
            let src = format!("## {title}\n\n設定です。\n");
            assert_eq!(range_languages(&src), [Language::Ja], "{title}");
        }
        // ゼロ幅スペースは単語の境界を示すので、4語の見出しになる
        assert_eq!(
            range_languages("## Pass\u{200B}word Reset Guide\n\n設定です。\n"),
            [Language::Other, Language::Ja]
        );
    }

    #[test]
    fn separates_korean_heading_with_han_from_japanese() {
        for title in ["한국어", "한국어 (韓國語)"] {
            let src = format!("## {title}\n\n日本語で説明します。\n");
            assert_eq!(
                range_languages(&src),
                [Language::Other, Language::Ja],
                "{title}"
            );
        }
        // 英字や全角英字と漢字の見出しは、これまでどおり文脈に委ねる
        for title in ["API設定", "Café設定", "ＡＰＩ設定"] {
            let src = format!("## {title}\n\n日本語で説明します。\n");
            assert_eq!(range_languages(&src), [Language::Ja], "{title}");
        }
    }

    #[test]
    fn tracks_context_separately_per_blockquote_and_footnote() {
        // 引用の中の見出しは引用の外の節を区切らず、引用の中の本文は引用の外の見出しの言語を決めない
        for level in ["###", "#"] {
            let src = format!(
                "# Overview\n\n> {level} サンプルです\n\nThis is the English introduction.\n"
            );
            assert_eq!(
                range_languages(&src),
                [Language::Other, Language::Ja, Language::Other],
                "{level}"
            );
        }
        // 引用の中の言語は、引用の後の未判定のブロックに引き継がない
        let src = "## 設定について\n\n> ## How to configure the tool\n\n- 必須項目\n- 推奨項目\n\n順に適用してください。\n";
        let result = run(src);
        assert_eq!(
            range_languages_of(&result),
            [Language::Ja, Language::Other, Language::Ja]
        );
        assert_eq!(
            &src[result.ranges[2].range.clone()],
            "必須項目\n- 推奨項目\n\n順に適用してください。"
        );
        // 別の引用の言語は引き継がず、同じ引用の中の本文の言語は引き継ぐ
        let src = "> ## Overview\n\n次に別の引用を示します。\n\n> 次の資料を確認してください。\n";
        assert_eq!(range_languages(src), [Language::Other, Language::Ja]);
        assert_eq!(
            range_languages("> ## Overview\n>\n> 日本語の本文です。\n"),
            [Language::Ja]
        );
        // 脚注の定義の中の見出しも、本文の節を区切らず、本文の見出しの言語を決めない
        for level in ["###", "#"] {
            let src = format!(
                "# Overview\n\n[^foo]: {level} 注記です\n\nThis is the English introduction.[^foo]\n"
            );
            assert_eq!(
                range_languages(&src),
                [Language::Other, Language::Ja, Language::Other],
                "{level}"
            );
        }
        // 本文に引き継ぐ言語がなければ、引用があっても本文は未判定のまま
        for (quote, language) in [
            (
                "See the documentation for more information.",
                Language::Other,
            ),
            ("詳しい手順は別の資料にあります。", Language::Ja),
        ] {
            let src = format!("## 設定\n\n- 必須項目\n\n> {quote}\n");
            assert_eq!(
                range_languages(&src),
                [Language::Unknown, language],
                "{quote}"
            );
        }
    }

    #[test]
    fn finds_heading_levels_with_any_line_ending() {
        // 下線形式の見出しとATX見出しの階層で節を区切るので、改行の種類によらず範囲が同じになる
        for lines in [
            &[
                "Overview",
                "========",
                "",
                "# 設定について",
                "",
                "操作手順を説明します。",
            ][..],
            &[
                "# 概要",
                "",
                "日本語の本文です。",
                "",
                "## MCP",
                "",
                "# Usage guide for the tool",
                "",
                "English text here.",
            ],
        ] {
            let expected = range_languages(&lines.join("\n"));
            for eol in ["\r\n", "\r"] {
                assert_eq!(
                    range_languages(&lines.join(eol)),
                    expected,
                    "{eol:?} {lines:?}"
                );
            }
        }
        assert_eq!(
            range_languages("Overview\r========\r\r# 設定について\r\r操作手順を説明します。"),
            [Language::Other, Language::Ja]
        );
    }

    #[test]
    fn counts_kana_in_supplementary_planes() {
        for kana in ["え", "\u{1B001}", "\u{1B11F}", "\u{1B164}"] {
            let src = format!("## 平安時代仮名遣資料原文集（{kana}）\n\n日本語で説明します。\n");
            assert_eq!(range_languages(&src), [Language::Ja], "{kana:?}");
        }
    }

    #[test]
    fn counts_han_in_tertiary_ideographic_plane() {
        let src = "## 繁體中文實驗資料字形測\u{30000}\n\n日本語で説明します。\n";
        assert_eq!(range_languages(src), [Language::Other, Language::Ja]);
    }

    #[test]
    fn escapes_bidirectional_control_characters() {
        let mut shown = String::new();
        push_sanitized(
            &mut shown,
            "a\u{202A}b\u{202E}c\u{2066}d\u{2069}e\u{200E}f\u{200F}g\u{061C}h",
        );
        assert_eq!(
            shown,
            "a\\u{202a}b\\u{202e}c\\u{2066}d\\u{2069}e\\u{200e}f\\u{200f}g\\u{061c}h"
        );
    }

    #[test]
    fn keeps_standalone_short_english_heading_as_other() {
        let result = run("# Hello World\n");
        assert_eq!(result.language, Language::Other);
        assert_eq!(result.ranges.len(), 1);
        assert_eq!(result.ranges[0].language, Language::Other);
    }

    #[test]
    fn visual_render_highlights_prose_blocks_and_leaves_code_blocks_uncolored() {
        let src = "# 導入\n\n```sh\necho hi\n```\n\n日本語の本文です。\n";
        let detection = run(src);
        let mut colored = String::new();
        render_visual(&mut colored, "sample.md", src, &detection, true);
        let lines: Vec<&str> = colored.lines().collect();
        assert!(lines[0].starts_with("sample.md (ja)"));
        // 見出し行は日本語の背景色が付く
        assert!(lines[1].contains(block_style(Language::Ja)));
        // コードブロック内の行はガターは付くが背景色は付かない
        assert!(lines[4].contains(gutter_style(Language::Ja)));
        assert!(!lines[4].contains(block_style(Language::Ja)));
        // 本文行は日本語の背景色が付く
        assert!(lines[7].contains(block_style(Language::Ja)));

        let mut plain = String::new();
        render_visual(&mut plain, "sample.md", src, &detection, false);
        assert!(!plain.contains("\x1b["));
        assert!(plain.contains(" 1 |J # 導入"));
        assert!(plain.contains(" 4 |J echo hi"));
    }
}
