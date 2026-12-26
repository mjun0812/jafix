//! noslop由来のルール (曖昧な権威付け、文書全体のコードフェンス包み)

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::prose::{Document, Inline, InlineKind};
use crate::sentence;

use super::builtin::Builtin;
use super::{Report, RuleId};

/// 有効なルールの指摘を返す
pub fn report(src: &str, document: &Document, builtin: &Builtin) -> Vec<Report> {
    let mut reports = Vec::new();
    if builtin.noslop_vague_attribution {
        reports.extend(vague_attribution(src, document));
    }
    if builtin.noslop_wrapped_document {
        reports.extend(wrapped_document(src));
    }
    reports
}

fn finding(range: Range<usize>, rule: RuleId, message: impl Into<Cow<'static, str>>) -> Report {
    Report {
        range,
        rule: rule.name(),
        message: message.into(),
    }
}

/// 出典をぼかした権威付け (noslop P21相当)
fn vague_attribution(src: &str, document: &Document) -> Vec<Report> {
    static ATTRIBUTION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?:多く|一部|数々|複数)の(?:専門家|研究者|識者|業界関係者|関係者|ユーザー|開発者|企業|人々|人|調査|研究|報告)",
            r"|(?:専門家|研究者|識者|業界関係者|関係者)(?:たち|ら)?(?:の間では|からは|によると|によれば|[はもが])",
            r"|(?:ある|とある)(?:専門家|研究者|調査|研究|報告)",
            r"|(?:最近|近頃|近年|様々|さまざま|いろいろ|色々)な?(?:の)?(?:研究|調査|報告|データ|分析)(?:では|によると|によれば|が示す|は示す|で明らか)",
            r"|(?:研究|調査|報告|データ|分析)(?:では|によると|によれば|結果によると|結果によれば)",
            r"|(?:業界|市場|現場|世間)(?:では|の一部では|関係者によると)",
            r"|(?:一般的|広く|よく)に?(?:言われて|知られて|指摘されて|議論されて|考えられて)(?:いる|います|おり)"
        ))
        .unwrap()
    });
    static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"https?://",
            r"|\[\^[^\]]+\]",
            r"|(?:19|20)\d{2}\s*年",
            r"|\([A-Z][A-Za-z]+(?: et al\.)?,?\s*(?:19|20)\d{2}[a-z]?\)",
            r"|『[^』]+』",
            r"|「[^」]+(?:調査|白書|報告|レポート|論文|統計)」",
            r"|(?:厚生労働省|経済産業省|総務省|内閣府|文部科学省|国土交通省|環境省|農林水産省|デジタル庁|IPA|OECD|WHO|UNESCO|IDC|Gartner|McKinsey|GitHub|Stack Overflow)"
        ))
        .unwrap()
    });

    let mut reports = Vec::new();
    for paragraph in document.paragraphs.iter().filter(|p| !p.blockquote) {
        let sentences = sentence::list_sentences(src, paragraph);
        let prepared: Vec<(String, Vec<Range<usize>>, bool)> = sentences
            .iter()
            .map(|s| {
                let (text, sources) = visible_with_sources(src, &s.range, document);
                let has_ref = has_link(&s.children) || REFERENCE.is_match(&text);
                (text, sources, has_ref)
            })
            .collect();
        for (i, (text, sources, has_ref)) in prepared.iter().enumerate() {
            if *has_ref {
                continue;
            }
            let prev_has_ref = i > 0 && prepared[i - 1].2;
            let next_has_ref = i + 1 < prepared.len() && prepared[i + 1].2;
            if prev_has_ref || next_has_ref {
                continue;
            }
            let unquoted = blank_quotes(text);
            for hit in ATTRIBUTION.find_iter(&unquoted) {
                let first = unquoted[..hit.start()].chars().count();
                let last = first + unquoted[hit.range()].chars().count() - 1;
                if let (Some(start), Some(end)) = (sources.get(first), sources.get(last)) {
                    reports.push(finding(
                        start.start..end.end,
                        RuleId::NoslopVagueAttribution,
                        "出典が曖昧な権威付けがある。具体的な出典を示すか主語を書き直す",
                    ));
                }
            }
        }
    }
    reports
}

/// 文書全体のコードフェンス包み残骸 (noslop S13相当)
fn wrapped_document(src: &str) -> Vec<Report> {
    let mut offset = skip_frontmatter(src);
    let rest = &src[offset..];
    let mut lines: Vec<(usize, &str)> = Vec::new();
    for raw in rest.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        lines.push((offset, line));
        offset += raw.len() + 1;
    }

    let first_idx = match lines.iter().position(|(_, l)| !l.trim().is_empty()) {
        Some(i) => i,
        None => return Vec::new(),
    };
    let last_idx = match lines.iter().rposition(|(_, l)| !l.trim().is_empty()) {
        Some(i) if i > first_idx => i,
        _ => return Vec::new(),
    };

    let (first_offset, first_line) = lines[first_idx];
    let Some((fence_char, fence_len, info)) = parse_opening_fence(first_line) else {
        return Vec::new();
    };
    let info_lower = info.trim().to_ascii_lowercase();
    let explicit_markdown = matches!(
        info_lower.as_str(),
        "markdown" | "md" | "gfm" | "markdown-it"
    );
    let generic_fence = matches!(
        info_lower.as_str(),
        "" | "text" | "txt" | "plain" | "plaintext"
    );
    if !explicit_markdown && !generic_fence {
        return Vec::new();
    }

    let (_, last_line) = lines[last_idx];
    if !is_closing_fence(last_line, fence_char, fence_len) {
        return Vec::new();
    }

    // 途中でフェンスが閉じられていれば、文書全体が1つのフェンスで包まれているわけではない
    let inner = &lines[first_idx + 1..last_idx];
    if inner
        .iter()
        .any(|(_, line)| is_closing_fence(line, fence_char, fence_len))
    {
        return Vec::new();
    }
    if inner.iter().all(|(_, line)| line.trim().is_empty()) {
        return Vec::new();
    }

    if generic_fence {
        let has_japanese = inner.iter().any(|(_, line)| {
            line.chars()
                .any(|c| matches!(c, '\u{3040}'..='\u{30FF}' | '\u{4E00}'..='\u{9FFF}'))
        });
        let has_prose_or_md = inner.iter().any(|(_, line)| {
            let trimmed = line.trim_start();
            line.contains('。')
                || trimmed.starts_with("# ")
                || trimmed.starts_with("## ")
                || trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
        });
        if !has_japanese || !has_prose_or_md {
            return Vec::new();
        }
    }

    vec![finding(
        first_offset..first_offset + first_line.len(),
        RuleId::NoslopWrappedDocument,
        "文書全体がコードフェンスで包まれている。貼り付け時の囲みを取り除く",
    )]
}

fn has_link(children: &[Inline]) -> bool {
    children
        .iter()
        .any(|child| matches!(child.kind, InlineKind::Link { .. }) || has_link(&child.children))
}

/// かぎ括弧「…」『…』の中を、元の文字数と同じ数のASCII空白で伏せる
fn blank_quotes(text: &str) -> String {
    let mut quotes = Vec::new();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    for (i, c) in text.char_indices() {
        if let Some(close) = match c {
            '「' => Some('」'),
            '『' => Some('』'),
            _ => None,
        } {
            quotes.push((i, close));
        } else if quotes.last().is_some_and(|&(_, close)| c == close) {
            let (start, _) = quotes.pop().unwrap();
            if quotes.is_empty() {
                out.push_str(&text[cursor..start]);
                let end = i + c.len_utf8();
                for _ in text[start..end].chars() {
                    out.push(' ');
                }
                cursor = end;
            }
        }
    }
    if cursor == 0 {
        return text.to_owned();
    }
    out.push_str(&text[cursor..]);
    out
}

fn visible_with_sources(
    src: &str,
    range: &Range<usize>,
    document: &Document,
) -> (String, Vec<Range<usize>>) {
    let first = document
        .texts
        .partition_point(|part| part.range.end <= range.start);
    let last = document
        .texts
        .partition_point(|part| part.range.start < range.end);
    let mut text = String::new();
    let mut sources = Vec::new();
    let mut previous = range.start;
    for part in &document.texts[first..last] {
        let start = part.range.start.max(range.start);
        let end = part.range.end.min(range.end);
        let gap = src[previous..start]
            .bytes()
            .any(|b| !matches!(b, b'*' | b'_' | b'~'));
        previous = end;
        if gap {
            text.push(' ');
            sources.push(start..start);
        }
        let piece = &src[start..end];
        text.push_str(piece);
        sources.extend(
            piece
                .char_indices()
                .map(|(i, c)| start + i..start + i + c.len_utf8()),
        );
    }
    (text, sources)
}

fn skip_frontmatter(src: &str) -> usize {
    let after_open = if let Some(rest) = src.strip_prefix("---\n") {
        rest
    } else if let Some(rest) = src.strip_prefix("---\r\n") {
        rest
    } else {
        return 0;
    };
    let open_len = src.len() - after_open.len();
    let mut offset = open_len;
    for raw in after_open.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        offset += raw.len() + 1;
        if line == "---" || line == "..." {
            return offset.min(src.len());
        }
    }
    0
}

fn parse_opening_fence(line: &str) -> Option<(char, usize, &str)> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let fence_char = rest.chars().next()?;
    if fence_char != '`' && fence_char != '~' {
        return None;
    }
    let fence_len = rest.chars().take_while(|&c| c == fence_char).count();
    if fence_len < 3 {
        return None;
    }
    let info = &rest[fence_len..];
    if fence_char == '`' && info.contains('`') {
        return None;
    }
    Some((fence_char, fence_len, info))
}

fn is_closing_fence(line: &str, fence_char: char, min_len: usize) -> bool {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let count = rest.chars().take_while(|&c| c == fence_char).count();
    count >= min_len && rest[count..].trim().is_empty()
}
