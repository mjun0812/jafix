use std::collections::HashSet;
use std::ops::Range;

use super::{BlockKind, ListItem, Table};

#[derive(Debug)]
pub(super) struct Block {
    pub range: Range<usize>,
    pub content: Vec<Range<usize>>,
    pub kind: Kind,
    pub blockquote: bool,
    pub footnote: bool,
    pub list_item: Option<usize>,
    pub next_block: Option<BlockKind>,
}

#[derive(Debug)]
pub(super) enum Kind {
    Paragraph,
    Heading,
    TableCell,
    Html,
    Definition { destination: Range<usize> },
}

#[derive(Default, Debug)]
pub(super) struct Blocks {
    pub frontmatter_end: usize,
    pub blocks: Vec<Block>,
    pub tables: Vec<Table>,
    pub list_items: Vec<ListItem>,
    pub references: HashSet<String>,
    pub footnotes: HashSet<String>,
    pub containers: Vec<Range<usize>>,
    lists: usize,
    last_root_paragraph: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
struct Line {
    start: usize,
    end: usize,
    column: usize,
    padding: usize,
    lazy: bool,
    literal_containers: bool,
}

impl Line {
    fn source_start(self) -> usize {
        // コンテナーに一部だけを使ったタブは、元のタブの位置から範囲に含める。
        self.start - usize::from(self.padding > 0)
    }

    fn content_start(self, src: &str) -> usize {
        // タブの残りの空白は、元のソースでは本文に接する空白1字に対応する。
        indentation(src, self).0 - usize::from(self.padding > 0)
    }
}

#[derive(Clone, Copy, Default)]
struct Context {
    blockquote: bool,
    footnote: bool,
    list_item: Option<usize>,
    paragraph_continuation: bool,
    end_eol: bool,
}

impl Context {
    fn root(self) -> bool {
        !self.blockquote && !self.footnote && self.list_item.is_none()
    }
}

pub(super) fn parse(src: &str) -> Blocks {
    let mut lines = Vec::new();
    let bytes = src.as_bytes();
    let mut start = if src.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let mut offset = start;
    while offset < bytes.len() {
        if matches!(bytes[offset], b'\r' | b'\n') {
            lines.push(Line {
                start,
                end: offset,
                column: 0,
                padding: 0,
                lazy: false,
                literal_containers: false,
            });
            if bytes[offset] == b'\r' && bytes.get(offset + 1) == Some(&b'\n') {
                offset += 1;
            }
            start = offset + 1;
        }
        offset += 1;
    }
    if start < src.len() {
        lines.push(Line {
            start,
            end: src.len(),
            column: 0,
            padding: 0,
            lazy: false,
            literal_containers: false,
        });
    }
    let from = frontmatter(src, &lines);
    let mut blocks = Blocks {
        frontmatter_end: from.map_or(0, |from| {
            lines.get(from).map_or(src.len(), |line| line.start)
        }),
        ..Blocks::default()
    };
    let from = from.unwrap_or(0);
    if from == 0
        && lines
            .first()
            .is_some_and(|line| matches!(&src[line.start..line.end], "---" | "+++"))
    {
        // 閉じないfront matterの後は、コンテナーの記号も本文として読む。
        for line in &mut lines {
            line.literal_containers = true;
        }
    }
    blocks.scan(
        src,
        &lines[from..],
        Context {
            end_eol: true,
            ..Context::default()
        },
    );
    blocks
}

fn frontmatter(src: &str, lines: &[Line]) -> Option<usize> {
    let first = lines.first()?;
    let marker = &src[first.start..first.end];
    if !matches!(marker, "---" | "+++") {
        return None;
    }
    for (index, line) in lines.iter().enumerate().skip(1) {
        if &src[line.start..line.end] == marker {
            return Some(index + 1);
        }
    }
    None
}

impl Blocks {
    /// 走査を終えた行の位置も返す。表の後のようにコンテナーの記号を省けない行が来たら、そこで止まる
    fn scan(&mut self, src: &str, lines: &[Line], context: Context) -> (Option<usize>, usize) {
        let mut offset = 0;
        let mut end = None;
        let mut after_definition = false;
        let mut after_setext = false;
        while offset < lines.len() {
            let line = lines[offset];
            let (start, indent) = indentation(src, line);
            if start == line.end {
                after_definition = false;
                after_setext = false;
                offset += 1;
                continue;
            }
            let definition_continuation = std::mem::take(&mut after_definition);
            let setext_continuation = std::mem::take(&mut after_setext);
            let paragraph_continuation = (offset == 0 && context.paragraph_continuation)
                || (offset > 0
                    && self.blocks.last().is_some_and(|block| {
                        matches!(block.kind, Kind::Paragraph)
                            && block.range.end == lines[offset - 1].end
                            && block.blockquote == context.blockquote
                            && block.footnote == context.footnote
                            && block.list_item == context.list_item
                    }));
            // コンテナーの記号や字下げを省けるのは段落の続きだけなので、それ以外の位置の行はコンテナーの外にある
            if line.lazy && !paragraph_continuation && !definition_continuation {
                break;
            }
            if indent >= 4
                && !line.lazy
                && !definition_continuation
                && !(offset == 0 && context.paragraph_continuation)
            {
                self.next_root(context, Some(BlockKind::CodeBlock));
                let mut code_end = line.end;
                offset += 1;
                while offset < lines.len() {
                    let (start, indent) = indentation(src, lines[offset]);
                    if start != lines[offset].end && indent < 4 {
                        break;
                    }
                    if start != lines[offset].end {
                        code_end = lines[offset].end;
                    }
                    offset += 1;
                }
                end = Some(code_end);
                continue;
            }
            if let Some((mark, count)) = fence(src, line) {
                self.next_root(context, Some(BlockKind::CodeBlock));
                offset += 1;
                let mut code_end = line.end;
                let mut closed = false;
                while offset < lines.len() {
                    let close = lines[offset];
                    code_end = close.end;
                    offset += 1;
                    let (close_start, indent) = indentation(src, close);
                    let run = src.as_bytes()[close_start..close.end]
                        .iter()
                        .take_while(|&&b| b == mark)
                        .count();
                    if indent < 4
                        && run >= count
                        && src[close_start + run..close.end]
                            .trim_matches([' ', '\t'])
                            .is_empty()
                    {
                        closed = true;
                        break;
                    }
                }
                if !closed && context.end_eol {
                    code_end = after_eol(src, code_end);
                }
                end = Some(code_end);
                continue;
            }
            if let Some(content) = heading(src, line) {
                self.next_root(context, None);
                self.push(
                    line.source_start()..line.end,
                    vec![content],
                    Kind::Heading,
                    context,
                );
                end = Some(line.end);
                offset += 1;
                continue;
            }
            if thematic(src, line)
                && !((definition_continuation || setext_continuation) && setext(src, line))
            {
                self.next_root(context, None);
                end = Some(line.end);
                offset += 1;
                continue;
            }
            if quote(src, line).is_some() {
                self.next_root(context, Some(BlockKind::Blockquote));
                let first = offset;
                let mut inner = Vec::new();
                let mut flow = Flow {
                    paragraph: paragraph_continuation,
                    ..Flow::default()
                };
                while offset < lines.len() {
                    let next = lines[offset];
                    if let Some(content) = quote(src, next) {
                        flow.advance(src, content);
                        inner.push(content);
                        offset += 1;
                        continue;
                    }
                    if !flow.paragraph || blank(src, next) || interrupts(src, next, true) {
                        break;
                    }
                    inner.push(Line { lazy: true, ..next });
                    offset += 1;
                }
                let (inner_end, consumed) = self.scan(
                    src,
                    &inner,
                    Context {
                        blockquote: true,
                        paragraph_continuation,
                        end_eol: container_ends_after_eol(src, lines, offset, context.end_eol),
                        ..context
                    },
                );
                inner.truncate(consumed);
                offset = first + consumed;
                end = inner
                    .last()
                    .map(|line| line.end.max(inner_end.unwrap_or(line.end)));
                self.push_container(line.source_start(), end, context);
                continue;
            }
            if let Some(first) = marker(src, line)
                && (!paragraph_continuation || (first.interrupt && !blank(src, first.content)))
            {
                let first_item = self.list_items.len();
                let mut count = 0;
                let list = self.lists;
                self.lists += 1;
                let mut item_continuation = paragraph_continuation;
                while offset < lines.len() {
                    let line = lines[offset];
                    let Some(item) = marker(src, line) else { break };
                    if item.bullet != first.bullet || thematic(src, line) {
                        break;
                    }
                    count += 1;
                    let index = self.list_items.len();
                    self.list_items.push(ListItem {
                        range: line.source_start()..line.end,
                        marker: item.range,
                        list,
                        checked: None,
                    });
                    let item_start = offset;
                    let mut inner = vec![item.content];
                    offset += 1;
                    let paragraph_continuation = std::mem::take(&mut item_continuation);
                    let mut flow = Flow {
                        paragraph: paragraph_continuation,
                        ..Flow::default()
                    };
                    flow.advance(src, item.content);
                    let mut after_blank = blank(src, item.content);
                    while offset < lines.len() {
                        let next = lines[offset];
                        if blank(src, next) {
                            if inner.len() == 1 && blank(src, inner[0]) {
                                break;
                            }
                            inner.push(next);
                            after_blank = true;
                            flow.advance(src, next);
                            offset += 1;
                            continue;
                        }
                        if let Some(content) = strip_indent(src, next, item.indent) {
                            flow.advance(src, content);
                            after_blank = false;
                            inner.push(content);
                            offset += 1;
                            continue;
                        }
                        if marker(src, next).is_some()
                            || after_blank
                            || !flow.paragraph
                            || interrupts(src, next, true)
                        {
                            break;
                        }
                        inner.push(Line { lazy: true, ..next });
                        offset += 1;
                    }
                    let first_block = self.blocks.len();
                    let (item_end, consumed) = self.scan(
                        src,
                        &inner,
                        Context {
                            list_item: Some(index),
                            paragraph_continuation,
                            end_eol: container_ends_after_eol(src, lines, offset, context.end_eol),
                            ..context
                        },
                    );
                    let item_end = item_end.unwrap_or(line.end);
                    inner.truncate(consumed);
                    offset = item_start + consumed;
                    if let Some(block) = self.blocks.get_mut(first_block)
                        && matches!(block.kind, Kind::Paragraph)
                        && block.list_item == Some(index)
                        && let Some(content) = block.content.first_mut()
                    {
                        let bytes = src.as_bytes();
                        let from = content.start;
                        if from + 3 <= content.end
                            && bytes[from] == b'['
                            && matches!(bytes[from + 1], b' ' | b'\t' | b'x' | b'X')
                            && bytes[from + 2] == b']'
                            && from + 3 < content.end
                            && matches!(bytes[from + 3], b' ' | b'\t')
                            && src[from + 3..block.range.end]
                                .bytes()
                                .any(|b| !b.is_ascii_whitespace())
                        {
                            self.list_items[index].checked =
                                Some(matches!(bytes[from + 1], b'x' | b'X'));
                            let after_marker = from + 4;
                            content.start = after_marker;
                            block.range.start = after_marker;
                        }
                    }
                    self.list_items[index].range.end = item_end;
                    end = Some(item_end);
                    if inner
                        .last()
                        .is_some_and(|line| !blank(src, *line) && item_end > line.end)
                    {
                        break;
                    }
                    while offset < lines.len() && blank(src, lines[offset]) {
                        offset += 1;
                    }
                }
                self.next_root(context, Some(BlockKind::List { first_item, count }));
                if offset > 0 && blank(src, lines[offset - 1]) {
                    let last = lines[offset - 1];
                    end = Some(last.start);
                }
                continue;
            }
            if let Some((label, content)) = footnote(src, line) {
                self.next_root(context, None);
                self.footnotes.insert(label);
                let first = offset;
                let mut inner = vec![content];
                offset += 1;
                let mut flow = Flow::default();
                flow.advance(src, content);
                let mut after_blank = blank(src, content);
                while offset < lines.len() {
                    let next = lines[offset];
                    if blank(src, next) {
                        inner.push(next);
                        after_blank = true;
                        flow.advance(src, next);
                        offset += 1;
                        continue;
                    }
                    if let Some(content) = strip_indent(src, next, 4) {
                        flow.advance(src, content);
                        inner.push(content);
                        after_blank = false;
                        offset += 1;
                        continue;
                    }
                    if after_blank
                        || !flow.paragraph
                        || interrupts(src, next, true)
                        || setext(src, next)
                    {
                        break;
                    }
                    inner.push(Line { lazy: true, ..next });
                    offset += 1;
                }
                let (_, consumed) = self.scan(
                    src,
                    &inner,
                    Context {
                        footnote: true,
                        paragraph_continuation: false,
                        end_eol: container_ends_after_eol(src, lines, offset, context.end_eol),
                        ..context
                    },
                );
                inner.truncate(consumed);
                offset = first + consumed;
                end = inner.last().map(|line| {
                    if blank(src, *line) {
                        line.start
                    } else {
                        line.end
                    }
                });
                self.push_container(line.source_start(), end, context);
                continue;
            }
            if !paragraph_continuation
                && let Some((label, destination, consumed)) = definition(src, &lines[offset..])
            {
                self.next_root(context, None);
                self.references.insert(label);
                let last = lines[offset + consumed - 1];
                self.push(
                    line.source_start()..last.end,
                    Vec::new(),
                    Kind::Definition { destination },
                    context,
                );
                end = Some(last.end);
                offset += consumed;
                after_definition = true;
                continue;
            }
            if let Some(html) = html_start(src, line)
                && (!paragraph_continuation || html.interrupt)
            {
                self.next_root(context, None);
                let first = offset;
                offset += 1;
                if let Some(close) = html.close {
                    if !html_closed(src, line, close) {
                        while offset < lines.len() {
                            let done = html_closed(src, lines[offset], close);
                            offset += 1;
                            if done {
                                break;
                            }
                        }
                    }
                } else {
                    while offset < lines.len() && !blank(src, lines[offset]) {
                        offset += 1;
                    }
                }
                let last = lines[offset - 1];
                let html_end = if offset == lines.len()
                    && last.end + 2 >= src.len()
                    && html
                        .close
                        .is_some_and(|close| !html_closed(src, last, close))
                {
                    src[last.end..]
                        .bytes()
                        .take_while(|b| matches!(b, b'\r' | b'\n'))
                        .count()
                        + last.end
                } else {
                    last.end
                };
                let content = lines[first..offset]
                    .iter()
                    .map(|line| line.start..line.end)
                    .collect();
                self.push(line.source_start()..html_end, content, Kind::Html, context);
                end = Some(html_end);
                continue;
            }
            let first = offset;
            offset += 1;
            let mut heading = false;
            let mut table = None;
            while offset < lines.len() {
                let next = lines[offset];
                if blank(src, next) {
                    break;
                }
                if offset + 1 < lines.len()
                    && !next.lazy
                    && !lines[offset + 1].lazy
                    && table_delimiter(src, lines[offset + 1])
                        .is_some_and(|columns| cells(src, next).len() == columns)
                    && !setext(src, lines[offset + 1])
                {
                    break;
                }
                if setext(src, next) {
                    heading = true;
                    offset += 1;
                    break;
                }
                if offset == first + 1
                    && !line.lazy
                    && !next.lazy
                    && let Some(columns) = table_delimiter(src, next)
                    && cells(src, line).len() == columns
                {
                    table = Some(columns);
                    break;
                }
                if interrupts(src, next, true) {
                    break;
                }
                offset += 1;
            }
            if let Some(columns) = table {
                self.next_root(context, Some(BlockKind::Table));
                let table_start = line.source_start();
                let mut visible = Vec::new();
                self.table_row(src, line, columns, &mut visible, context);
                offset += 1;
                while offset < lines.len()
                    && !lines[offset].lazy
                    && !blank(src, lines[offset])
                    && !interrupts(src, lines[offset], true)
                    && indentation(src, lines[offset]).1 < 4
                {
                    self.table_row(src, lines[offset], columns, &mut visible, context);
                    offset += 1;
                }
                let table_end = lines[offset - 1].end;
                self.tables.push(Table {
                    range: table_start..table_end,
                    cells: visible,
                    line_breaks: Vec::new(),
                });
                end = Some(table_end);
                continue;
            }
            self.next_root(context, None);
            let last = lines[offset - 1];
            let content_end = if heading { offset - 1 } else { offset };
            let content = lines[first..content_end]
                .iter()
                .map(|&line| line.content_start(src)..line.end)
                .collect();
            if context.root() && !heading {
                self.last_root_paragraph = Some(self.blocks.len());
            }
            self.push(
                line.source_start()..last.end,
                content,
                if heading {
                    Kind::Heading
                } else {
                    Kind::Paragraph
                },
                context,
            );
            after_setext = heading;
            end = Some(last.end);
        }
        (end, offset)
    }

    fn push(
        &mut self,
        range: Range<usize>,
        content: Vec<Range<usize>>,
        kind: Kind,
        context: Context,
    ) {
        self.blocks.push(Block {
            range,
            content,
            kind,
            blockquote: context.blockquote,
            footnote: context.footnote,
            list_item: context.list_item,
            next_block: None,
        });
    }

    /// 引用か脚注の定義の範囲を、ほかの引用・脚注の定義の中になければ記録する
    fn push_container(&mut self, start: usize, end: Option<usize>, context: Context) {
        if let Some(end) = end
            && !context.blockquote
            && !context.footnote
        {
            self.containers.push(start..end);
        }
    }

    fn next_root(&mut self, context: Context, next: Option<BlockKind>) {
        if context.root()
            && let Some(index) = self.last_root_paragraph.take()
        {
            self.blocks[index].next_block = next;
        }
    }

    /// 行のセルをすべてブロックにし、見出しの列数までのセルの中身を `visible` に足す
    fn table_row(
        &mut self,
        src: &str,
        line: Line,
        columns: usize,
        visible: &mut Vec<Range<usize>>,
        context: Context,
    ) {
        for (i, (range, content)) in cells(src, line).into_iter().enumerate() {
            if i < columns {
                visible.push(content.clone());
            }
            self.push(range, vec![content], Kind::TableCell, context);
        }
    }
}

fn container_ends_after_eol(src: &str, lines: &[Line], offset: usize, inherited: bool) -> bool {
    // 新しいコンテナーの開始とEOFでは、閉じないフェンスが直前の改行を含める。
    lines.get(offset).map_or(inherited, |&line| {
        quote(src, line).is_some() || marker(src, line).is_some() || footnote(src, line).is_some()
    }) || offset > 0 && blank(src, lines[offset - 1])
}

fn after_eol(src: &str, end: usize) -> usize {
    match src.as_bytes().get(end) {
        Some(b'\r') => end + 1 + usize::from(src.as_bytes().get(end + 1) == Some(&b'\n')),
        Some(b'\n') => end + 1,
        _ => end,
    }
}

fn indentation(src: &str, line: Line) -> (usize, usize) {
    let bytes = src.as_bytes();
    let mut start = line.start;
    let mut column = line.column;
    let mut width = line.padding;
    while start < line.end {
        let n = match bytes[start] {
            b' ' => 1,
            b'\t' => 4 - column % 4,
            _ => break,
        };
        column += n;
        width += n;
        start += 1;
    }
    (start, width)
}

fn strip_indent(src: &str, mut line: Line, count: usize) -> Option<Line> {
    let mut remaining = count;
    if line.padding >= remaining {
        line.padding -= remaining;
        return Some(line);
    }
    remaining -= line.padding;
    line.padding = 0;
    while remaining > 0 && line.start < line.end {
        let n = match src.as_bytes()[line.start] {
            b' ' => 1,
            b'\t' => 4 - line.column % 4,
            _ => return None,
        };
        line.column += n;
        line.start += 1;
        if n >= remaining {
            line.padding = n - remaining;
            return Some(line);
        }
        remaining -= n;
    }
    (remaining == 0).then_some(line)
}

fn blank(src: &str, line: Line) -> bool {
    indentation(src, line).0 == line.end
}

fn heading(src: &str, line: Line) -> Option<Range<usize>> {
    if line.lazy {
        return None;
    }
    let bytes = src.as_bytes();
    let (start, indent) = indentation(src, line);
    if indent > 3 || bytes.get(start) != Some(&b'#') {
        return None;
    }
    let mut content = start;
    while content < line.end && bytes[content] == b'#' {
        content += 1;
    }
    if content - start > 6 || (content < line.end && !matches!(bytes[content], b' ' | b'\t')) {
        return None;
    }
    while content < line.end && matches!(bytes[content], b' ' | b'\t') {
        content += 1;
    }
    let mut end = line.end;
    while end > content && matches!(bytes[end - 1], b' ' | b'\t') {
        end -= 1;
    }
    let mut hashes = end;
    while hashes > content && bytes[hashes - 1] == b'#' {
        hashes -= 1;
    }
    if hashes == content || (hashes < end && matches!(bytes[hashes - 1], b' ' | b'\t')) {
        end = hashes;
        while end > content && matches!(bytes[end - 1], b' ' | b'\t') {
            end -= 1;
        }
    }
    Some(content..end)
}

fn fence(src: &str, line: Line) -> Option<(u8, usize)> {
    if line.lazy {
        return None;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 {
        return None;
    }
    let bytes = src.as_bytes();
    let mark = *bytes.get(start)?;
    if !matches!(mark, b'`' | b'~') {
        return None;
    }
    let count = bytes[start..line.end]
        .iter()
        .take_while(|&&b| b == mark)
        .count();
    if count < 3 || (mark == b'`' && bytes[start + count..line.end].contains(&b'`')) {
        return None;
    }
    Some((mark, count))
}

fn thematic(src: &str, line: Line) -> bool {
    if line.lazy {
        return false;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 {
        return false;
    }
    let bytes = src.as_bytes();
    let Some(&mark) = bytes.get(start) else {
        return false;
    };
    if !matches!(mark, b'*' | b'-' | b'_') {
        return false;
    }
    let mut count = 0;
    for &b in &bytes[start..line.end] {
        if b == mark {
            count += 1;
        } else if !matches!(b, b' ' | b'\t') {
            return false;
        }
    }
    count >= 3
}

fn setext(src: &str, line: Line) -> bool {
    if line.lazy {
        return false;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 {
        return false;
    }
    let bytes = src.as_bytes();
    let Some(&mark) = bytes.get(start) else {
        return false;
    };
    if !matches!(mark, b'=' | b'-') {
        return false;
    }
    let mut end = start;
    while end < line.end && bytes[end] == mark {
        end += 1;
    }
    src[end..line.end].trim_matches([' ', '\t']).is_empty()
}

fn quote(src: &str, line: Line) -> Option<Line> {
    if line.lazy || line.literal_containers {
        return None;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 || src.as_bytes().get(start) != Some(&b'>') {
        return None;
    }
    let mut content = Line {
        start: start + 1,
        end: line.end,
        column: line.column + indent - line.padding + 1,
        padding: 0,
        lazy: false,
        literal_containers: line.literal_containers,
    };
    if content.start < content.end && matches!(src.as_bytes()[content.start], b' ' | b'\t') {
        content = strip_indent(src, content, 1)?;
    }
    Some(content)
}

struct Marker {
    range: Range<usize>,
    content: Line,
    indent: usize,
    bullet: u8,
    interrupt: bool,
}

fn marker(src: &str, line: Line) -> Option<Marker> {
    if line.lazy || line.literal_containers {
        return None;
    }
    let bytes = src.as_bytes();
    let (start, indent) = indentation(src, line);
    if indent > 3 {
        return None;
    }
    let mut mark_end = start;
    let first = *bytes.get(start)?;
    let (bullet, interrupt) = if matches!(first, b'-' | b'*' | b'+') {
        mark_end += 1;
        (first, true)
    } else {
        while mark_end < line.end && bytes[mark_end].is_ascii_digit() {
            mark_end += 1;
        }
        if mark_end == start
            || mark_end - start > 9
            || !matches!(bytes.get(mark_end), Some(b'.' | b')'))
        {
            return None;
        }
        let bullet = bytes[mark_end];
        let interrupt = &src[start..mark_end] == "1";
        mark_end += 1;
        (bullet, interrupt)
    };
    if mark_end < line.end && !matches!(bytes[mark_end], b' ' | b'\t') {
        return None;
    }
    let mut content = Line {
        start: mark_end,
        end: line.end,
        column: line.column + indent - line.padding + mark_end - start,
        padding: 0,
        lazy: false,
        literal_containers: line.literal_containers,
    };
    let (nonblank, width) = indentation(src, content);
    let padding = if width == 0 || width > 4 || nonblank == line.end {
        1
    } else {
        width
    };
    if width > 0 {
        content = strip_indent(src, content, padding)?;
    }
    Some(Marker {
        range: start..mark_end,
        content,
        indent: indent + mark_end - start + padding,
        bullet,
        interrupt,
    })
}

#[derive(Default)]
struct Flow {
    paragraph: bool,
    fence: Option<(u8, usize)>,
    html: Option<Html>,
    list_column: Option<usize>,
}

impl Flow {
    fn advance(&mut self, src: &str, mut line: Line) {
        if line.lazy {
            self.paragraph = true;
            return;
        }
        if let Some((mark, count)) = self.fence {
            let (start, indent) = indentation(src, line);
            let run = src.as_bytes()[start..line.end]
                .iter()
                .take_while(|&&b| b == mark)
                .count();
            if indent < 4
                && run >= count
                && src[start + run..line.end]
                    .trim_matches([' ', '\t'])
                    .is_empty()
            {
                self.fence = None;
            }
            return;
        }
        if let Some(html) = self.html {
            if html
                .close
                .map_or_else(|| blank(src, line), |close| html_closed(src, line, close))
            {
                self.html = None;
            }
            return;
        }
        if blank(src, line) {
            self.paragraph = false;
            return;
        }
        if self.paragraph && !interrupts(src, line, true) && !setext(src, line) {
            return;
        }
        let mut paragraph_continuation = self.paragraph;
        self.paragraph = false;
        loop {
            if let Some(content) = quote(src, line) {
                line = content;
            } else if let Some(marker) = marker(src, line) {
                let column = line.column + indentation(src, line).1 - line.padding;
                if self.list_column.is_some_and(|previous| column <= previous) {
                    paragraph_continuation = false;
                }
                self.list_column = Some(column);
                line = marker.content;
            } else {
                break;
            }
        }
        if paragraph_continuation && !interrupts(src, line, true) && !setext(src, line) {
            self.paragraph = true;
            return;
        }
        if let Some(fence) = fence(src, line) {
            self.fence = Some(fence);
            return;
        }
        if let Some(html) = html_start(src, line) {
            if html
                .close
                .is_none_or(|close| !html_closed(src, line, close))
            {
                self.html = Some(html);
            }
            return;
        }
        self.paragraph = indentation(src, line).1 < 4
            && !blank(src, line)
            && heading(src, line).is_none()
            && !thematic(src, line)
            && !setext(src, line);
    }
}

fn interrupts(src: &str, line: Line, paragraph: bool) -> bool {
    heading(src, line).is_some()
        || fence(src, line).is_some()
        || thematic(src, line)
        || quote(src, line).is_some()
        || footnote(src, line).is_some()
        || marker(src, line)
            .is_some_and(|item| !paragraph || (item.interrupt && !blank(src, item.content)))
        || html_start(src, line).is_some_and(|html| !paragraph || html.interrupt)
}

pub(super) fn normalize_label(label: &str) -> String {
    label
        .split([' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .to_uppercase()
}

fn footnote(src: &str, line: Line) -> Option<(String, Line)> {
    if line.lazy || line.literal_containers {
        return None;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 || !src[start..line.end].starts_with("[^") {
        return None;
    }
    let bytes = src.as_bytes();
    let mut end = start + 2;
    while end < line.end {
        if bytes[end] == b'\\' && bytes.get(end + 1).is_some_and(u8::is_ascii_punctuation) {
            end += 2;
            continue;
        }
        if matches!(bytes[end], b'[' | b' ' | b'\t') {
            return None;
        }
        if bytes[end] == b']' {
            break;
        }
        end += 1;
    }
    if end == start + 2 || bytes.get(end..end + 2) != Some(b"]:") {
        return None;
    }
    let mut content = end + 2;
    while content < line.end && matches!(bytes[content], b' ' | b'\t') {
        content += 1;
    }
    Some((
        normalize_label(&src[start + 2..end]),
        Line {
            start: content,
            end: line.end,
            column: line.column + indent - line.padding + content - start,
            padding: 0,
            lazy: false,
            literal_containers: line.literal_containers,
        },
    ))
}

fn definition(src: &str, lines: &[Line]) -> Option<(String, Range<usize>, usize)> {
    let first = *lines.first()?;
    if first.lazy {
        return None;
    }
    let (start, indent) = indentation(src, first);
    if indent > 3 || src.as_bytes().get(start) != Some(&b'[') {
        return None;
    }
    let mut label = String::new();
    let mut row = 0;
    let mut at = start + 1;
    let bytes = src.as_bytes();
    loop {
        let line = lines[row];
        while at < line.end {
            if bytes[at] == b'\\' && at + 1 < line.end && bytes[at + 1].is_ascii_punctuation() {
                label.push_str(&src[at..at + 2]);
                at += 2;
                continue;
            }
            if bytes[at] == b'[' {
                return None;
            }
            if bytes[at] == b']' {
                break;
            }
            let c = src[at..].chars().next()?;
            label.push(c);
            at += c.len_utf8();
            if label.chars().count() > 999 {
                return None;
            }
        }
        if at < line.end {
            break;
        }
        row += 1;
        let line = *lines.get(row)?;
        if blank(src, line) {
            return None;
        }
        label.push('\n');
        at = indentation(src, line).0;
    }
    if bytes.get(at + 1) != Some(&b':') || normalize_label(&label).is_empty() {
        return None;
    }
    at += 2;
    skip_space(src, lines, &mut row, &mut at, true)?;
    let destination;
    if bytes.get(at) == Some(&b'<') {
        at += 1;
        let from = at;
        while at < lines[row].end && bytes[at] != b'>' {
            if bytes[at] == b'<' {
                return None;
            }
            if bytes[at] == b'\\' && at + 1 < lines[row].end && bytes[at + 1].is_ascii_punctuation()
            {
                at += 2;
            } else {
                at += src[at..].chars().next()?.len_utf8();
            }
        }
        if bytes.get(at) != Some(&b'>') {
            return None;
        }
        destination = from..at;
        at += 1;
    } else {
        let from = at;
        let mut depth = 0;
        while at < lines[row].end {
            let b = bytes[at];
            if matches!(b, b' ' | b'\t') {
                break;
            }
            if b < 0x20 || b == b'<' {
                return None;
            }
            if b == b'\\' && at + 1 < lines[row].end && bytes[at + 1].is_ascii_punctuation() {
                at += 2;
                continue;
            }
            if b == b'(' {
                depth += 1;
            }
            if b == b')' {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
            }
            at += src[at..].chars().next()?.len_utf8();
        }
        if at == from || depth != 0 {
            return None;
        }
        destination = from..at;
    }
    let destination_row = row;
    let after_destination = at;
    if at < lines[row].end && !matches!(bytes[at], b' ' | b'\t') {
        return None;
    }
    let mut title_row = row;
    let mut title_at = at;
    let whitespace = skip_space(src, lines, &mut title_row, &mut title_at, true).is_some();
    if whitespace
        && matches!(bytes.get(title_at), Some(b'\'' | b'"' | b'('))
        && title_at < lines[title_row].end
    {
        let open = bytes[title_at];
        let close = if open == b'(' { b')' } else { open };
        title_at += 1;
        loop {
            while title_at < lines[title_row].end && bytes[title_at] != close {
                if open == b'(' && bytes[title_at] == b'(' {
                    break;
                }
                if bytes[title_at] == b'\\'
                    && title_at + 1 < lines[title_row].end
                    && bytes[title_at + 1].is_ascii_punctuation()
                {
                    title_at += 2;
                } else {
                    title_at += src[title_at..].chars().next()?.len_utf8();
                }
            }
            if title_at < lines[title_row].end {
                if bytes[title_at] == close
                    && src[title_at + 1..lines[title_row].end]
                        .trim_matches([' ', '\t'])
                        .is_empty()
                {
                    return Some((normalize_label(&label), destination, title_row + 1));
                }
                break;
            }
            title_row += 1;
            let Some(line) = lines.get(title_row).copied() else {
                break;
            };
            if blank(src, line) {
                break;
            }
            title_at = indentation(src, line).0;
        }
    }
    if !src[after_destination..lines[destination_row].end]
        .trim_matches([' ', '\t'])
        .is_empty()
    {
        return None;
    }
    Some((normalize_label(&label), destination, destination_row + 1))
}

fn skip_space(
    src: &str,
    lines: &[Line],
    row: &mut usize,
    at: &mut usize,
    newline: bool,
) -> Option<()> {
    let line = lines.get(*row)?;
    while *at < line.end && matches!(src.as_bytes()[*at], b' ' | b'\t') {
        *at += 1;
    }
    if *at == line.end && newline {
        *row += 1;
        let line = lines.get(*row)?;
        *at = indentation(src, *line).0;
        if *at == line.end {
            return None;
        }
    }
    Some(())
}

#[derive(Clone, Copy)]
struct Html {
    close: Option<&'static str>,
    interrupt: bool,
}

fn html_start(src: &str, line: Line) -> Option<Html> {
    if line.lazy {
        return None;
    }
    let (start, indent) = indentation(src, line);
    if indent > 3 || src.as_bytes().get(start) != Some(&b'<') {
        return None;
    }
    let text = &src[start..line.end];
    if text.starts_with("<!--") {
        return Some(Html {
            close: Some("-->"),
            interrupt: true,
        });
    }
    if text.starts_with("<?") {
        return Some(Html {
            close: Some("?>"),
            interrupt: true,
        });
    }
    if text.starts_with("<![CDATA[") {
        return Some(Html {
            close: Some("]]>"),
            interrupt: true,
        });
    }
    if text.as_bytes().get(1) == Some(&b'!')
        && text.as_bytes().get(2).is_some_and(u8::is_ascii_alphabetic)
    {
        return Some(Html {
            close: Some(">"),
            interrupt: true,
        });
    }
    let rest = text.strip_prefix("</").or_else(|| text.strip_prefix('<'))?;
    let count = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-')
        .count();
    if count == 0 {
        return None;
    }
    let name = rest[..count].to_ascii_lowercase();
    let tail = &rest[count..];
    if !tail.is_empty() && !tail.starts_with([' ', '\t', '>', '/']) {
        return None;
    }
    if !text.starts_with("</")
        && matches!(name.as_str(), "script" | "pre" | "style" | "textarea")
        && (tail.is_empty() || tail.starts_with([' ', '\t', '>']))
    {
        return Some(Html {
            close: Some(match name.as_str() {
                "script" => "</script>",
                "pre" => "</pre>",
                "style" => "</style>",
                _ => "</textarea>",
            }),
            interrupt: true,
        });
    }
    if matches!(
        name.as_str(),
        "address"
            | "article"
            | "aside"
            | "base"
            | "basefont"
            | "blockquote"
            | "body"
            | "caption"
            | "center"
            | "col"
            | "colgroup"
            | "dd"
            | "details"
            | "dialog"
            | "dir"
            | "div"
            | "dl"
            | "dt"
            | "fieldset"
            | "figcaption"
            | "figure"
            | "footer"
            | "form"
            | "frame"
            | "frameset"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "head"
            | "header"
            | "hr"
            | "html"
            | "iframe"
            | "legend"
            | "li"
            | "link"
            | "main"
            | "menu"
            | "menuitem"
            | "nav"
            | "noframes"
            | "ol"
            | "optgroup"
            | "option"
            | "p"
            | "param"
            | "search"
            | "section"
            | "source"
            | "summary"
            | "table"
            | "tbody"
            | "td"
            | "tfoot"
            | "th"
            | "thead"
            | "title"
            | "tr"
            | "track"
            | "ul"
    ) && (tail.is_empty() || tail.starts_with([' ', '\t', '>']) || tail.starts_with("/>"))
    {
        return Some(Html {
            close: None,
            interrupt: true,
        });
    }
    html_tag_line(text).then_some(Html {
        close: None,
        interrupt: false,
    })
}

fn html_closed(src: &str, line: Line, close: &str) -> bool {
    let text = &src[line.start..line.end];
    if close.starts_with("</") {
        text.to_ascii_lowercase().contains(close)
    } else {
        text.contains(close)
    }
}

fn html_tag_line(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = if text.starts_with("</") { 2 } else { 1 };
    let closing = at == 2;
    if !bytes.get(at).is_some_and(u8::is_ascii_alphabetic) {
        return false;
    }
    at += 1;
    while bytes
        .get(at)
        .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'-')
    {
        at += 1;
    }
    loop {
        let space = at;
        while bytes.get(at).is_some_and(|b| matches!(b, b' ' | b'\t')) {
            at += 1;
        }
        if bytes.get(at) == Some(&b'>') || (!closing && bytes.get(at..at + 2) == Some(b"/>")) {
            at += if bytes[at] == b'/' { 2 } else { 1 };
            return text[at..].trim_matches([' ', '\t']).is_empty();
        }
        if closing
            || at == space
            || !bytes
                .get(at)
                .is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'_' | b':'))
        {
            return false;
        }
        at += 1;
        while bytes
            .get(at)
            .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b':' | b'.' | b'-'))
        {
            at += 1;
        }
        let name_end = at;
        while bytes.get(at).is_some_and(|b| matches!(b, b' ' | b'\t')) {
            at += 1;
        }
        if bytes.get(at) != Some(&b'=') {
            at = name_end;
            continue;
        }
        at += 1;
        while bytes.get(at).is_some_and(|b| matches!(b, b' ' | b'\t')) {
            at += 1;
        }
        if matches!(bytes.get(at), Some(b'\'' | b'"')) {
            let quote = bytes[at];
            at += 1;
            while at < bytes.len() && bytes[at] != quote {
                at += 1;
            }
            if at == bytes.len() {
                return false;
            }
            at += 1;
        } else {
            let from = at;
            while bytes.get(at).is_some_and(|b| {
                !matches!(b, b' ' | b'\t' | b'"' | b'\'' | b'=' | b'<' | b'>' | b'`')
            }) {
                at += 1;
            }
            if from == at {
                return false;
            }
        }
    }
}

fn cells(src: &str, line: Line) -> Vec<(Range<usize>, Range<usize>)> {
    let bytes = src.as_bytes();
    let (start, _) = indentation(src, line);
    let mut end = line.end;
    while end > start && matches!(bytes[end - 1], b' ' | b'\t') {
        end -= 1;
    }
    let mut separators = Vec::new();
    let mut at = start;
    while at < end {
        if bytes[at] == b'\\' && at + 1 < end {
            at += 2;
            continue;
        }
        if bytes[at] == b'|' {
            separators.push(at);
        }
        at += 1;
    }
    let leading = separators.first().copied() == Some(start);
    // `|` だけの行では、1つの `|` を先頭の区切りとだけ数える
    let trailing =
        separators.len() > usize::from(leading) && separators.last().copied() == end.checked_sub(1);
    let from = usize::from(leading);
    let until = separators.len() - usize::from(trailing);
    let mut ranges = Vec::new();
    let mut wrapper = line.source_start();
    let mut content_start = start + usize::from(leading);
    for separator in separators
        .iter()
        .take(until)
        .skip(from)
        .copied()
        .chain(std::iter::once(line.end))
    {
        let content_end = if separator == line.end && trailing {
            end - 1
        } else {
            separator
        };
        let raw = &src[content_start..content_end];
        let left = raw.len() - raw.trim_start_matches([' ', '\t']).len();
        let right = raw.trim_end_matches([' ', '\t']).len().max(left);
        ranges.push((
            wrapper..separator,
            content_start + left..content_start + right,
        ));
        wrapper = separator;
        content_start = separator + 1;
    }
    ranges
}

fn table_delimiter(src: &str, line: Line) -> Option<usize> {
    let (_, indent) = indentation(src, line);
    if indent > 3 {
        return None;
    }
    let cells = cells(src, line);
    if cells.is_empty() {
        return None;
    }
    for (_, range) in &cells {
        let value = src[range.clone()].trim_matches(':');
        if value.is_empty() || !value.bytes().all(|b| b == b'-') {
            return None;
        }
    }
    Some(cells.len())
}
