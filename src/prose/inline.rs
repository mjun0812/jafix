use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::{
    Context, Document, Inline, InlineKind, InlineNode, InlineNodeKind, LinkDestination, Prose,
    RenderedProse,
};

pub(super) fn parse(
    src: &str,
    lines: &[Range<usize>],
    context: Context,
    references: &HashSet<String>,
    footnotes: &HashSet<String>,
    document: &mut Document,
    render: bool,
) -> Vec<Inline> {
    let mut source = Source::new(src, lines);
    source
        .value
        .truncate(source.value.trim_end_matches([' ', '\t']).len());
    let nodes = scan(&source.value, references, footnotes, context.table);
    if render {
        let mut rendered = RenderedProse::default();
        if context.table {
            rendered.table_cell = Some(lines[0].start);
        }
        render_nodes(&source, &nodes, &mut rendered);
        document.rendered.push(rendered);
    }
    emit(&source, &nodes, context, true, true, document)
}

fn render_nodes(source: &Source<'_>, nodes: &[Node], rendered: &mut RenderedProse) {
    for node in nodes {
        let raw = &source.value[node.range.clone()];
        match &node.kind {
            Kind::Text => {
                for_each_decoded_char(raw, |piece, range| {
                    let range = node.range.start + range.start..node.range.start + range.end;
                    rendered.push(piece, source.range(range));
                });
            }
            Kind::Link { bare: true, .. } => {
                rendered.push(' ', source.range(node.range.clone()));
                let offset = source.offset(node.range.start);
                if let Some(after) = super::after_unmatched_closing_paren(raw, offset) {
                    for_each_decoded_char(&source.original[after.clone()], |piece, range| {
                        rendered.push(piece, after.start + range.start..after.start + range.end);
                    });
                }
            }
            Kind::Link { .. } if raw.starts_with('<') => {
                rendered.push(' ', source.range(node.range.clone()));
            }
            Kind::Link { .. }
            | Kind::Reference { full: true }
            | Kind::Emphasis
            | Kind::Strong
            | Kind::Delete => render_nodes(source, &node.children, rendered),
            Kind::Html if !super::is_html_break(raw) => {}
            Kind::Break => {
                rendered.hard_breaks.push(rendered.text.len());
                rendered.push(' ', source.range(node.range.clone()));
            }
            Kind::Code(_)
            | Kind::Html
            | Kind::Image { .. }
            | Kind::Reference { full: false }
            | Kind::Footnote => rendered.push(' ', source.range(node.range.clone())),
            Kind::Delimiter { .. } => unreachable!(),
        }
    }
}

pub(crate) struct Source<'a> {
    original: &'a str,
    pub(crate) value: String,
    segments: Vec<(usize, Range<usize>)>,
}

impl<'a> Source<'a> {
    pub(crate) fn new(original: &'a str, lines: &[Range<usize>]) -> Self {
        let mut source = Self {
            original,
            value: String::new(),
            segments: Vec::with_capacity(lines.len()),
        };
        for (index, line) in lines.iter().enumerate() {
            if index > 0 {
                let previous = lines[index - 1].end;
                let eol = if original.as_bytes().get(previous) == Some(&b'\r')
                    && original.as_bytes().get(previous + 1) == Some(&b'\n')
                {
                    "\r\n"
                } else if original.as_bytes().get(previous) == Some(&b'\r') {
                    "\r"
                } else {
                    "\n"
                };
                source
                    .segments
                    .push((source.value.len(), previous..previous + eol.len()));
                source.value.push_str(eol);
            }
            source.push(line.clone());
        }
        source
    }

    /// 元のソースの範囲を、区切り文字を挟まずにつなぐ。
    pub(crate) fn join(original: &'a str, ranges: impl IntoIterator<Item = Range<usize>>) -> Self {
        let ranges = ranges.into_iter();
        let mut source = Self {
            original,
            value: String::new(),
            segments: Vec::with_capacity(ranges.size_hint().0),
        };
        for range in ranges {
            source.push(range);
        }
        source
    }

    fn push(&mut self, range: Range<usize>) {
        self.segments.push((self.value.len(), range.clone()));
        self.value.push_str(&self.original[range]);
    }

    fn offset(&self, offset: usize) -> usize {
        let index = self.segments.partition_point(|(start, _)| *start <= offset);
        let (start, range) = &self.segments[index - 1];
        range.start + offset - start
    }

    pub(crate) fn range(&self, range: Range<usize>) -> Range<usize> {
        if range.is_empty() {
            let start = self.offset(range.start);
            return start..start;
        }
        self.offset(range.start)..self.offset(range.end - 1) + 1
    }
}

struct Node {
    range: Range<usize>,
    kind: Kind,
    children: Vec<Node>,
}

enum Kind {
    Text,
    Code(String),
    Html,
    Break,
    Footnote,
    Image {
        resource: bool,
    },
    Link {
        url: String,
        destination: Range<usize>,
        bare: bool,
    },
    Reference {
        full: bool,
    },
    Emphasis,
    Strong,
    Delete,
    Delimiter {
        marker: u8,
        opens: bool,
        closes: bool,
    },
}

impl Node {
    fn leaf(range: Range<usize>, kind: Kind) -> Self {
        Self {
            range,
            kind,
            children: Vec::new(),
        }
    }
}

struct Bracket {
    node: usize,
    content: usize,
    image: bool,
    active: bool,
    nested: bool,
}

fn scan(
    value: &str,
    references: &HashSet<String>,
    footnotes: &HashSet<String>,
    table: bool,
) -> Vec<Node> {
    let bytes = value.as_bytes();
    let mut nodes = Vec::new();
    let mut brackets: Vec<Bracket> = Vec::new();
    let mut start = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        if bytes[pos] == b'\\' {
            if bytes.get(pos + 1).is_some_and(u8::is_ascii_punctuation) {
                pos += 2;
                continue;
            }
            if matches!(bytes.get(pos + 1), Some(b'\r' | b'\n')) {
                push_text(&mut nodes, start..pos);
                let end = eol_end(bytes, pos + 1);
                nodes.push(Node::leaf(pos..end, Kind::Break));
                pos = skip_indent(bytes, end);
                start = pos;
                continue;
            }
        }
        if matches!(bytes[pos], b'\r' | b'\n') {
            let mut spaces = pos;
            while spaces > start && bytes[spaces - 1] == b' ' {
                spaces -= 1;
            }
            if pos - spaces >= 2 && !table {
                push_text(&mut nodes, start..spaces);
                let end = eol_end(bytes, pos);
                nodes.push(Node::leaf(spaces..end, Kind::Break));
                pos = skip_indent(bytes, end);
                start = pos;
                continue;
            }
        }
        if bytes[pos] == b'`' {
            let run = bytes[pos..].iter().take_while(|&&b| b == b'`').count();
            if let Some(end) = code_end(bytes, pos + run, run) {
                push_text(&mut nodes, start..pos);
                let raw = &value[pos + run..end - run];
                let mut code = raw.replace('\0', "\u{fffd}");
                if table {
                    code = code.replace("\\|", "|");
                }
                if code.starts_with(' ') && code.ends_with(' ') && code.chars().any(|c| c != ' ') {
                    code = code[1..code.len() - 1].to_owned();
                }
                nodes.push(Node::leaf(pos..end, Kind::Code(code)));
                pos = end;
                start = pos;
                continue;
            }
            pos += run;
            continue;
        }
        if bytes[pos] == b'<' {
            if let Some((end, url)) = autolink(value, pos) {
                push_text(&mut nodes, start..pos);
                nodes.push(Node {
                    range: pos..end,
                    kind: Kind::Link {
                        url,
                        destination: pos + 1..end - 1,
                        bare: false,
                    },
                    children: vec![Node::leaf(pos + 1..end - 1, Kind::Text)],
                });
                for bracket in &mut brackets {
                    if !bracket.image {
                        bracket.active = false;
                    }
                }
                pos = end;
                start = pos;
                continue;
            }
            if let Some(end) = html_end(value, pos) {
                push_text(&mut nodes, start..pos);
                nodes.push(Node::leaf(pos..end, Kind::Html));
                pos = end;
                start = pos;
                continue;
            }
        }
        let image = bytes[pos] == b'!' && bytes.get(pos + 1) == Some(&b'[');
        if image || bytes[pos] == b'[' {
            if !image
                && bytes.get(pos + 1) == Some(&b'^')
                && let Some(close) = label_end(value, pos + 2)
            {
                let label = &value[pos + 2..close];
                if footnotes.contains(&super::blocks::normalize_label(label)) {
                    push_text(&mut nodes, start..pos);
                    nodes.push(Node::leaf(pos..close + 1, Kind::Footnote));
                    pos = close + 1;
                    start = pos;
                    continue;
                }
            }
            push_text(&mut nodes, start..pos);
            if let Some(last) = brackets.last_mut() {
                last.nested = true;
            }
            let end = pos + if image { 2 } else { 1 };
            brackets.push(Bracket {
                node: nodes.len(),
                content: end,
                image,
                active: true,
                nested: false,
            });
            nodes.push(Node::leaf(pos..end, Kind::Text));
            pos = end;
            start = pos;
            continue;
        }
        if bytes[pos] == b']'
            && let Some(bracket) = brackets.pop()
            && bracket.active
        {
            let mut result = inline_resource(value, pos + 1).map(|(end, destination)| {
                let url = decode_text(&value[destination.clone()]);
                (
                    end,
                    if bracket.image {
                        Kind::Image { resource: true }
                    } else {
                        Kind::Link {
                            url,
                            destination,
                            bare: false,
                        }
                    },
                )
            });
            if result.is_none() {
                let explicit = if bytes.get(pos + 1) == Some(&b'[') {
                    label_end(value, pos + 2).map(|end| (pos + 2..end, end + 1))
                } else {
                    None
                };
                let label = explicit.as_ref().filter(|(label, _)| !label.is_empty());
                let candidate = label.map_or(bracket.content..pos, |(label, _)| label.clone());
                let full = label.is_some();
                if (full || !bracket.nested)
                    && candidate.len() <= 999 * 4
                    && value[candidate.clone()].chars().count() <= 999
                    && references.contains(&super::blocks::normalize_label(&value[candidate]))
                {
                    let end = explicit.map_or(pos + 1, |(_, end)| end);
                    result = Some((
                        end,
                        if bracket.image {
                            Kind::Image { resource: false }
                        } else {
                            Kind::Reference { full }
                        },
                    ));
                }
            }
            if let Some((end, kind)) = result {
                push_text(&mut nodes, start..pos);
                let children = pair_delimiters(nodes.drain(bracket.node + 1..).collect(), value);
                let open = nodes.pop().unwrap().range.start;
                nodes.push(Node {
                    range: open..end,
                    kind,
                    children,
                });
                if !bracket.image {
                    for open in &mut brackets {
                        if !open.image {
                            open.active = false;
                        }
                    }
                }
                pos = end;
                start = pos;
                continue;
            }
        }
        if matches!(bytes[pos], b'*' | b'_' | b'~') {
            let marker = bytes[pos];
            let end = pos + bytes[pos..].iter().take_while(|&&b| b == marker).count();
            if marker != b'~' || end - pos <= 2 {
                push_text(&mut nodes, start..pos);
                let before = value[..pos].chars().next_back();
                let after = value[end..].chars().next();
                let before_space = before.is_none_or(char::is_whitespace);
                let after_space = after.is_none_or(char::is_whitespace);
                let before_punctuation = before.is_some_and(punctuation);
                let after_punctuation = after.is_some_and(punctuation);
                let left = !after_space
                    && (!after_punctuation || before_space || before_punctuation)
                    || after.is_some_and(|c| matches!(c, '*' | '_' | '~'));
                let right = !before_space
                    && (!before_punctuation || after_space || after_punctuation)
                    || before.is_some_and(|c| matches!(c, '*' | '_' | '~'));
                let opens = left && (marker != b'_' || !right || before_punctuation);
                let closes = right && (marker != b'_' || !left || after_punctuation);
                nodes.push(Node::leaf(
                    pos..end,
                    Kind::Delimiter {
                        marker,
                        opens,
                        closes,
                    },
                ));
                pos = end;
                start = pos;
                continue;
            }
            pos = end;
            continue;
        }
        pos += value[pos..].chars().next().unwrap().len_utf8();
    }
    push_text(&mut nodes, start..pos);
    pair_delimiters(nodes, value)
}

fn push_text(nodes: &mut Vec<Node>, range: Range<usize>) {
    if !range.is_empty() {
        nodes.push(Node::leaf(range, Kind::Text));
    }
}

fn eol_end(bytes: &[u8], pos: usize) -> usize {
    pos + if bytes[pos] == b'\r' && bytes.get(pos + 1) == Some(&b'\n') {
        2
    } else {
        1
    }
}

fn skip_indent(bytes: &[u8], mut pos: usize) -> usize {
    while matches!(bytes.get(pos), Some(b' ' | b'\t')) {
        pos += 1;
    }
    pos
}

fn code_end(bytes: &[u8], mut pos: usize, run: usize) -> Option<usize> {
    while pos < bytes.len() {
        if bytes[pos] == b'`' {
            let size = bytes[pos..].iter().take_while(|&&b| b == b'`').count();
            if size == run {
                return Some(pos + size);
            }
            pos += size;
            continue;
        }
        pos += 1;
    }
    None
}

fn label_end(value: &str, mut pos: usize) -> Option<usize> {
    let bytes = value.as_bytes();
    while pos < bytes.len() {
        match bytes[pos] {
            b'\\' if bytes.get(pos + 1).is_some_and(u8::is_ascii_punctuation) => pos += 2,
            b'[' => return None,
            b']' => return Some(pos),
            _ => pos += 1,
        }
    }
    None
}

fn inline_resource(value: &str, open: usize) -> Option<(usize, Range<usize>)> {
    let bytes = value.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let start = skip_space(bytes, open + 1);
    let destination;
    let mut pos;
    if bytes.get(start) == Some(&b'<') {
        pos = start + 1;
        loop {
            match *bytes.get(pos)? {
                b'>' => break,
                b'<' | b'\r' | b'\n' => return None,
                b'\\' if bytes.get(pos + 1).is_some_and(u8::is_ascii_punctuation) => pos += 2,
                _ => pos += 1,
            }
        }
        destination = start + 1..pos;
        pos += 1;
    } else {
        pos = start;
        let mut depth = 0;
        while let Some(&byte) = bytes.get(pos) {
            match byte {
                b'\\' if bytes.get(pos + 1).is_some_and(u8::is_ascii_punctuation) => pos += 2,
                b'(' => {
                    depth += 1;
                    if depth > 32 {
                        return None;
                    }
                    pos += 1;
                }
                b')' if depth == 0 => break,
                b')' => {
                    depth -= 1;
                    pos += 1;
                }
                0..=32 | 127 => break,
                _ => pos += 1,
            }
        }
        if depth != 0 {
            return None;
        }
        destination = start..pos;
    }
    let after = skip_space(bytes, pos);
    if bytes.get(after) == Some(&b')') {
        return Some((after + 1, destination));
    }
    // A title can replace an empty destination, but requires whitespace after a nonempty one.
    if !destination.is_empty() && after == pos {
        return None;
    }
    let title_start = after;
    let quote = *bytes.get(title_start)?;
    if !matches!(quote, b'\'' | b'"' | b'(') {
        return None;
    }
    let close = if quote == b'(' { b')' } else { quote };
    pos = title_start + 1;
    loop {
        match *bytes.get(pos)? {
            byte if byte == close => break,
            b'(' if quote == b'(' => return None,
            b'\\' if bytes.get(pos + 1).is_some_and(u8::is_ascii_punctuation) => pos += 2,
            _ => pos += 1,
        }
    }
    let end = skip_space(bytes, pos + 1);
    (bytes.get(end) == Some(&b')')).then_some((end + 1, destination))
}

fn skip_space(bytes: &[u8], mut pos: usize) -> usize {
    while matches!(bytes.get(pos), Some(b' ' | b'\t' | b'\r' | b'\n')) {
        pos += 1;
    }
    pos
}

fn punctuation(c: char) -> bool {
    static PUNCTUATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{P}\p{S}]$").unwrap());
    c.is_ascii_punctuation() || (!c.is_ascii() && PUNCTUATION.is_match(c.encode_utf8(&mut [0; 4])))
}

fn linkify(nodes: Vec<Node>, value: &str) -> Vec<Node> {
    let mut output = Vec::with_capacity(nodes.len());
    let mut nodes = nodes.into_iter().peekable();
    while let Some(node) = nodes.next() {
        if !matches!(node.kind, Kind::Text | Kind::Delimiter { .. }) {
            output.push(node);
            continue;
        }
        let start = node.range.start;
        let mut end = node.range.end;
        let mut run = vec![node];
        while nodes.peek().is_some_and(|node| {
            node.range.start == end && matches!(node.kind, Kind::Text | Kind::Delimiter { .. })
        }) {
            let node = nodes.next().unwrap();
            end = node.range.end;
            run.push(node);
        }
        let mut run = run.into_iter().peekable();
        let mut pos = start;
        while pos < end {
            if value.as_bytes()[pos].is_ascii_alphanumeric()
                && let Some((link_end, url)) = bare_link(&value[..end], pos)
            {
                while run.peek().is_some_and(|node| node.range.start < pos) {
                    let mut node = run.next().unwrap();
                    if node.range.end > pos {
                        let suffix = Node::leaf(
                            pos..node.range.end,
                            match node.kind {
                                Kind::Delimiter {
                                    marker,
                                    opens,
                                    closes,
                                } => Kind::Delimiter {
                                    marker,
                                    opens,
                                    closes,
                                },
                                _ => Kind::Text,
                            },
                        );
                        node.range.end = pos;
                        output.push(node);
                        run = std::iter::once(suffix)
                            .chain(run)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .peekable();
                        break;
                    }
                    output.push(node);
                }
                while run.peek().is_some_and(|node| node.range.start < link_end) {
                    let mut node = run.next().unwrap();
                    if node.range.end > link_end {
                        node.range.start = link_end;
                        run = std::iter::once(node)
                            .chain(run)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .peekable();
                        break;
                    }
                }
                output.push(Node {
                    range: pos..link_end,
                    kind: Kind::Link {
                        url,
                        destination: pos..link_end,
                        bare: true,
                    },
                    children: vec![Node::leaf(pos..link_end, Kind::Text)],
                });
                pos = link_end;
                continue;
            }
            pos += value[pos..].chars().next().unwrap().len_utf8();
        }
        output.extend(run);
    }
    output
}

struct Pair {
    open: Range<usize>,
    close: Range<usize>,
    marker: u8,
}

fn pair_delimiters(nodes: Vec<Node>, value: &str) -> Vec<Node> {
    let mut nodes = linkify(nodes, value);
    let mut active: Vec<usize> = Vec::new();
    let mut pairs = Vec::new();
    for index in 0..nodes.len() {
        let Kind::Delimiter {
            marker,
            opens,
            closes,
        } = nodes[index].kind
        else {
            continue;
        };
        if closes {
            while !nodes[index].range.is_empty() {
                let Some(found) = active.iter().rposition(|&open| {
                    let Kind::Delimiter {
                        marker: open_marker,
                        closes: open_closes,
                        ..
                    } = nodes[open].kind
                    else {
                        unreachable!();
                    };
                    open_marker == marker
                        && if marker == b'~' {
                            nodes[open].range.len() == nodes[index].range.len()
                        } else {
                            !((open_closes || opens)
                                && (nodes[open].range.len() + nodes[index].range.len())
                                    .is_multiple_of(3)
                                && !(nodes[open].range.len().is_multiple_of(3)
                                    && nodes[index].range.len().is_multiple_of(3)))
                        }
                }) else {
                    break;
                };
                let opener = active[found];
                let count = if nodes[opener].range.len() >= 2 && nodes[index].range.len() >= 2 {
                    2
                } else {
                    1
                };
                let open = nodes[opener].range.end - count..nodes[opener].range.end;
                let close = nodes[index].range.start..nodes[index].range.start + count;
                nodes[opener].range.end -= count;
                nodes[index].range.start += count;
                pairs.push(Pair {
                    open,
                    close,
                    marker,
                });
                active.truncate(found + 1);
                if nodes[opener].range.is_empty() {
                    active.pop();
                }
            }
        }
        if opens && !nodes[index].range.is_empty() {
            active.push(index);
        }
    }
    if pairs.is_empty() {
        for node in &mut nodes {
            if matches!(node.kind, Kind::Delimiter { .. }) {
                node.kind = Kind::Text;
            }
        }
        return merge_text(nodes);
    }
    pairs.sort_unstable_by_key(|pair| (pair.open.start, std::cmp::Reverse(pair.close.end)));
    let mut leaves = nodes
        .into_iter()
        .filter(|node| !node.range.is_empty())
        .peekable();
    let mut next = 0;
    let end = value.len();
    paired_children(0..end, &pairs, &mut next, &mut leaves)
}

fn paired_children(
    range: Range<usize>,
    pairs: &[Pair],
    next: &mut usize,
    leaves: &mut std::iter::Peekable<impl Iterator<Item = Node>>,
) -> Vec<Node> {
    let mut nodes = Vec::new();
    while let Some(pair) = pairs.get(*next).filter(|pair| pair.open.start < range.end) {
        while leaves
            .peek()
            .is_some_and(|node| node.range.start < pair.open.start)
        {
            let mut node = leaves.next().unwrap();
            if matches!(node.kind, Kind::Delimiter { .. }) {
                node.kind = Kind::Text;
            }
            nodes.push(node);
        }
        let node_range = pair.open.start..pair.close.end;
        let kind = if pair.marker == b'~' {
            Kind::Delete
        } else if pair.open.len() == 2 {
            Kind::Strong
        } else {
            Kind::Emphasis
        };
        let content = pair.open.end..pair.close.start;
        *next += 1;
        let children = paired_children(content, pairs, next, leaves);
        nodes.push(Node {
            range: node_range,
            kind,
            children,
        });
    }
    while leaves
        .peek()
        .is_some_and(|node| node.range.start < range.end)
    {
        let mut node = leaves.next().unwrap();
        if matches!(node.kind, Kind::Delimiter { .. }) {
            node.kind = Kind::Text;
        }
        nodes.push(node);
    }
    merge_text(nodes)
}

fn merge_text(nodes: Vec<Node>) -> Vec<Node> {
    let mut merged: Vec<Node> = Vec::with_capacity(nodes.len());
    for node in nodes {
        if matches!(node.kind, Kind::Text)
            && let Some(previous) = merged.last_mut().filter(|previous| {
                matches!(previous.kind, Kind::Text) && previous.range.end == node.range.start
            })
        {
            previous.range.end = node.range.end;
            continue;
        }
        merged.push(node);
    }
    merged
}

fn autolink(value: &str, start: usize) -> Option<(usize, String)> {
    static URI: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]{1,31}:[^<>\x00-\x20]*$").unwrap());
    static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?)*$").unwrap()
    });
    let end = start + value[start..].find('>')?;
    let content = &value[start + 1..end];
    if URI.is_match(content) {
        return Some((end + 1, content.to_owned()));
    }
    EMAIL
        .is_match(content)
        .then(|| (end + 1, format!("mailto:{content}")))
}

fn html_end(value: &str, start: usize) -> Option<usize> {
    let tail = &value[start..];
    if let Some(rest) = tail.strip_prefix("<!--") {
        if tail.starts_with("<!-->") {
            return Some(start + 5);
        }
        if tail.starts_with("<!--->") {
            return Some(start + 6);
        }
        return rest.find("-->").map(|end| start + 4 + end + 3);
    }
    for (open, close) in [("<?", "?>"), ("<![CDATA[", "]]>")] {
        if let Some(rest) = tail.strip_prefix(open) {
            return rest
                .find(close)
                .map(|end| start + open.len() + end + close.len());
        }
    }
    static HTML: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r#"^(?:</[A-Za-z][A-Za-z0-9-]*[ \t\r\n]*>|"#,
        r#"<[A-Za-z][A-Za-z0-9-]*(?:[ \t\r\n]+[A-Za-z_:][A-Za-z0-9_.:-]*(?:[ \t\r\n]*=[ \t\r\n]*(?:[^ \t\r\n\x0C=<>`'\"]+|'[^']*'|\"[^\"]*\"))?)*[ \t\r\n]*/?>|"#,
        r#"<![A-Za-z]+[ \t\r\n]+[^>]*>)"#
    )).unwrap()
    });
    HTML.find(tail).map(|matched| start + matched.end())
}

fn bare_link(value: &str, start: usize) -> Option<(usize, String)> {
    let tail = &value[start..];
    let before = value[..start].chars().next_back();
    let protocol = tail.starts_with("https://") || tail.starts_with("http://");
    let www = tail.starts_with("www.");
    let mailto = tail.starts_with("mailto:");
    let xmpp = tail.starts_with("xmpp:");
    if mailto || xmpp {
        let prefix = if mailto { 7 } else { 5 };
        if let Some((end, url)) = bare_link(value, start + prefix) {
            let end = if xmpp {
                value[end..].strip_prefix('/').map_or(end, |rest| {
                    end + 1
                        + rest
                            .find(|c: char| c.is_whitespace() || c == '<')
                            .unwrap_or(rest.len())
                })
            } else {
                end
            };
            return Some((
                end,
                if mailto {
                    url
                } else {
                    value[start..end].to_owned()
                },
            ));
        }
    }
    if protocol || www {
        if before.is_some_and(|c| {
            if www {
                !matches!(
                    c,
                    ' ' | '\t' | '\r' | '\n' | '(' | '*' | '_' | '[' | ']' | '~'
                )
            } else {
                c.is_ascii_alphabetic()
            }
        }) {
            return None;
        }
        let mut end = start
            + tail
                .find(|c: char| c.is_whitespace() || c == '<')
                .unwrap_or(tail.len());
        end = trim_link_end(value, start, end);
        let domain_start = start
            + if www {
                0
            } else if tail.starts_with("https://") {
                8
            } else {
                7
            };
        let domain_end = value[domain_start..end]
            .find(|c| punctuation(c) && !matches!(c, '.' | '_' | '-'))
            .map_or(end, |offset| domain_start + offset);
        let domain = &value[domain_start..domain_end];
        let segments: Vec<&str> = domain.split('.').collect();
        // GFMは`@`などの記号より前をドメインとして検査し、記号から後ろをパスとして読む。
        if (www && segments.len() < 2)
            || !domain.chars().any(|c| !matches!(c, '.' | '_' | '-'))
            || segments.iter().rev().take(2).any(|part| part.contains('_'))
        {
            return None;
        }
        end = trim_link_end(value, start, end);
        if end <= domain_start {
            return None;
        }
        return Some((
            end,
            if www {
                format!("http://{}", &value[start..end])
            } else {
                value[start..end].to_owned()
            },
        ));
    }
    if before.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | '/'))
    {
        return None;
    }
    static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[A-Za-z0-9._+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+").unwrap()
    });
    let email = EMAIL.find(tail)?;
    let mut end = start + email.end();
    while value.as_bytes().get(end - 1) == Some(&b'.') {
        end -= 1;
    }
    if !value.as_bytes()[end - 1].is_ascii_alphabetic() {
        return None;
    }
    if value
        .as_bytes()
        .get(end)
        .is_some_and(|b| matches!(b, b'_' | b'-'))
    {
        return None;
    }
    Some((end, format!("mailto:{}", &value[start..end])))
}

fn trim_link_end(value: &str, start: usize, mut end: usize) -> usize {
    loop {
        let old = end;
        while end > start
            && matches!(
                value.as_bytes()[end - 1],
                b'?' | b'!' | b'.' | b',' | b':' | b'*' | b'_' | b'~' | b']'
            )
        {
            end -= 1;
        }
        if value.as_bytes().get(end.wrapping_sub(1)) == Some(&b';') {
            let mut pos = end - 1;
            while pos > start && value.as_bytes()[pos - 1].is_ascii_alphanumeric() {
                pos -= 1;
            }
            if pos > start && value.as_bytes()[pos - 1] == b'&' {
                end = pos - 1;
            }
        }
        if end > start && value.as_bytes()[end - 1] == b')' {
            let part = &value[start..end];
            if part.bytes().filter(|&b| b == b')').count()
                > part.bytes().filter(|&b| b == b'(').count()
            {
                end -= 1;
            }
        }
        if old == end {
            return end;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit(
    source: &Source<'_>,
    nodes: &[Node],
    context: Context,
    direct: bool,
    collect: bool,
    document: &mut Document,
) -> Vec<Inline> {
    let mut output = Vec::with_capacity(nodes.len());
    for node in nodes {
        let mut node_range = node.range.clone();
        if matches!(node.kind, Kind::Text) {
            let indent = skip_indent(source.value.as_bytes(), node_range.start);
            if matches!(source.value.as_bytes().get(indent), Some(b'\r' | b'\n')) {
                node_range.start = indent.min(node_range.end);
            }
        }
        if node_range.is_empty() {
            continue;
        }
        let mut range = source.range(node_range.clone());
        let raw = &source.value[node_range];
        let mut children_context = Context {
            plain: false,
            ..context
        };
        let mut child_collect = collect;
        let mut literal_link = false;
        let kind = match &node.kind {
            Kind::Text => {
                if raw.starts_with('\\')
                    && raw.as_bytes().get(1).is_some_and(u8::is_ascii_punctuation)
                {
                    range.start += 1;
                }
                if collect {
                    document.texts.push(Prose {
                        range: range.clone(),
                        context,
                    });
                }
                output.push(Inline {
                    kind: InlineKind::Text,
                    range: range.clone(),
                    text: if direct {
                        source.original[range].to_owned()
                    } else {
                        decode_inline_text(raw)
                    },
                    children: Vec::new(),
                });
                continue;
            }
            Kind::Code(code) => {
                document.inline_nodes.push(InlineNode {
                    kind: InlineNodeKind::Code,
                    range: range.clone(),
                    heading: context.heading,
                });
                output.push(Inline {
                    kind: InlineKind::Code,
                    range,
                    text: code.clone(),
                    children: Vec::new(),
                });
                continue;
            }
            Kind::Html => {
                super::collect_html_comments(
                    source.original,
                    range.clone(),
                    &mut document.comments,
                );
                output.push(Inline {
                    kind: InlineKind::Html,
                    range,
                    text: String::new(),
                    children: Vec::new(),
                });
                continue;
            }
            Kind::Break => InlineKind::Break,
            Kind::Footnote => InlineKind::FootnoteReference,
            Kind::Image { resource } => {
                if *resource {
                    let alt_start = range.start + 2;
                    document.inline_nodes.push(InlineNode {
                        kind: InlineNodeKind::Image {
                            alt: super::alt_pieces(
                                source.original,
                                alt_start..super::alt_end(&source.original[..range.end], alt_start),
                            ),
                        },
                        range: range.clone(),
                        heading: context.heading,
                    });
                }
                output.push(Inline {
                    kind: InlineKind::Image,
                    range,
                    text: image_text(source, &node.children),
                    children: Vec::new(),
                });
                continue;
            }
            Kind::Link {
                url,
                destination,
                bare,
            } => {
                let auto = !*bare && raw.starts_with('<');
                literal_link = *bare || auto;
                {
                    if !bare {
                        document.inline_nodes.push(InlineNode {
                            kind: InlineNodeKind::Link,
                            range: range.clone(),
                            heading: context.heading,
                        });
                    }
                    let destination = source.range(destination.clone());
                    let (destination, link_url) = if *bare {
                        let end = super::after_unmatched_closing_paren(
                            &source.original[range.clone()],
                            range.start,
                        )
                        .map_or(range.end, |after| {
                            if collect {
                                document.texts.push(Prose {
                                    range: after.clone(),
                                    context,
                                });
                            }
                            after.start
                        });
                        let text = &source.original[range.start..end];
                        (
                            range.start..end,
                            if url.starts_with("http://") || url.starts_with("https://") {
                                if text.starts_with("www.") {
                                    format!("http://{text}")
                                } else {
                                    text.to_owned()
                                }
                            } else {
                                url.clone()
                            },
                        )
                    } else {
                        (destination, url.clone())
                    };
                    document.links.push(LinkDestination {
                        url: link_url,
                        range: destination,
                        blockquote: context.blockquote,
                    });
                }
                child_collect &= !literal_link;
                children_context.link = true;
                InlineKind::Link {
                    url: url.clone(),
                    literal: literal_link,
                }
            }
            Kind::Reference { full } => {
                child_collect &= *full;
                children_context.link_reference = true;
                InlineKind::LinkReference { full: *full }
            }
            Kind::Emphasis => {
                children_context.emphasis = true;
                document.inline_nodes.push(InlineNode {
                    kind: InlineNodeKind::Emphasis,
                    range: range.clone(),
                    heading: context.heading,
                });
                InlineKind::Emphasis
            }
            Kind::Strong => {
                children_context.strong = true;
                document.inline_nodes.push(InlineNode {
                    kind: InlineNodeKind::Strong,
                    range: range.clone(),
                    heading: context.heading,
                });
                InlineKind::Strong
            }
            Kind::Delete => {
                children_context.delete = true;
                InlineKind::Delete
            }
            Kind::Delimiter { .. } => unreachable!(),
        };
        let children = if literal_link {
            node.children
                .iter()
                .map(|child| Inline {
                    kind: InlineKind::Text,
                    range: source.range(child.range.clone()),
                    text: source.value[child.range.clone()].to_owned(),
                    children: Vec::new(),
                })
                .collect()
        } else {
            emit(
                source,
                &node.children,
                children_context,
                false,
                child_collect,
                document,
            )
        };
        output.push(Inline {
            kind,
            range,
            text: children.iter().map(|child| child.text.as_str()).collect(),
            children,
        });
    }
    output
}

fn image_text(source: &Source<'_>, nodes: &[Node]) -> String {
    let mut output = String::new();
    for node in nodes {
        match &node.kind {
            Kind::Text | Kind::Html => {
                output.push_str(&decode_text(&source.value[node.range.clone()]))
            }
            Kind::Code(code) => output.push_str(code),
            Kind::Break | Kind::Footnote | Kind::Image { .. } => {}
            _ => output.push_str(&image_text(source, &node.children)),
        }
    }
    output
}

fn decode_inline_text(source: &str) -> String {
    let mut value = String::with_capacity(source.len());
    let bytes = source.as_bytes();
    let mut start = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        if matches!(bytes[pos], b'\r' | b'\n') {
            value.push_str(source[start..pos].trim_end_matches([' ', '\t']));
            let end = eol_end(bytes, pos);
            value.push_str(&source[pos..end]);
            pos = skip_indent(bytes, end);
            start = pos;
            continue;
        }
        pos += 1;
    }
    value.push_str(&source[start..]);
    decode_text(&value)
}

pub(super) fn decode_text(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    for_each_decoded_char(source, |character, _| output.push(character));
    output
}

/// Markdownの文字をエスケープと文字参照を解いて渡す。範囲は変換前のバイト位置。
pub(crate) fn for_each_decoded_char(source: &str, mut emit: impl FnMut(char, Range<usize>)) {
    use super::character_reference::{Decoded, decode};

    let mut pos = 0;
    while pos < source.len() {
        let tail = &source[pos..];
        if tail.starts_with('\\') && tail.as_bytes().get(1).is_some_and(u8::is_ascii_punctuation) {
            emit(tail.as_bytes()[1] as char, pos..pos + 2);
            pos += 2;
            continue;
        }
        if tail.starts_with('&')
            && let Some((len, decoded)) = decode(tail)
        {
            match decoded {
                Decoded::Named(text) => {
                    for character in text.chars() {
                        emit(character, pos..pos + len);
                    }
                }
                Decoded::Numeric(character) => emit(character, pos..pos + len),
            }
            pos += len;
            continue;
        }
        let character = tail.chars().next().unwrap();
        let end = pos + character.len_utf8();
        emit(
            if character == '\0' {
                '\u{fffd}'
            } else {
                character
            },
            pos..end,
        );
        pos = end;
    }
}
