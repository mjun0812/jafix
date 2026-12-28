//! ソースコードを解析し、校正する本文の範囲を原文のバイト位置で返す。

mod html;
mod javascript;
mod toml;

use std::borrow::Cow;

use std::ops::Range;
use std::path::Path;

use tree_sitter::{Node, Parser};

use crate::lang;
use crate::prose::{
    Context, Document, HtmlComment, Inline, InlineKind, Paragraph, Prose, RenderedProse,
};

#[derive(Clone, Copy)]
pub enum Language {
    Rust,
    JavaScript,
    TypeScript,
    Tsx,
    Python,
    Go,
    Html,
    Yaml,
    Toml,
}

impl Language {
    pub fn from_path(path: &Path) -> Option<Self> {
        Some(
            match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
                "rs" => Self::Rust,
                "js" | "mjs" | "cjs" | "jsx" => Self::JavaScript,
                "ts" | "mts" | "cts" => Self::TypeScript,
                "tsx" => Self::Tsx,
                "py" | "pyw" => Self::Python,
                "go" => Self::Go,
                "html" | "htm" => Self::Html,
                "yaml" | "yml" => Self::Yaml,
                "toml" => Self::Toml,
                _ => return None,
            },
        )
    }

    fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::Yaml => tree_sitter_yaml::LANGUAGE.into(),
            Self::JavaScript | Self::TypeScript | Self::Tsx | Self::Html | Self::Toml => {
                unreachable!("parsed without tree-sitter")
            }
        }
    }
}

pub fn parse(src: &str, language: Language, all_languages: bool, render: bool) -> Document {
    let mut collected = Extracted {
        src,
        all_languages,
        ranges: Vec::new(),
        html_comments: Vec::new(),
    };
    match language {
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            javascript::extract(&mut collected, language);
        }
        Language::Html => html::extract(&mut collected),
        Language::Toml => toml::extract(&mut collected),
        _ => collected.tree_sitter(language),
    }
    collected.ranges.sort_unstable_by_key(|range| range.start);
    let mut document = Document {
        comments: collected.html_comments,
        ..Document::default()
    };
    for range in collected.ranges {
        let text = &src[range.clone()];
        if render {
            document
                .rendered
                .push(RenderedProse::from_plain(text, range.start));
        }
        document.texts.push(Prose {
            range: range.clone(),
            context: Context {
                plain: true,
                paragraph: true,
                ..Context::default()
            },
        });
        document.paragraphs.push(Paragraph {
            range: range.clone(),
            blockquote: false,
            footnote: false,
            list_item_index: None,
            next_block: None,
            children: vec![Inline {
                kind: InlineKind::Text,
                text: text.to_owned(),
                range,
                children: Vec::new(),
            }],
            lines: Vec::new(),
            list_sentences: Default::default(),
        });
    }
    document
}

struct Extracted<'a> {
    src: &'a str,
    all_languages: bool,
    ranges: Vec<Range<usize>>,
    html_comments: Vec<HtmlComment>,
}

impl Extracted<'_> {
    fn tree_sitter(&mut self, language: Language) {
        let mut input = Cow::Borrowed(self.src);
        if matches!(language, Language::Python) {
            // Pythonの単独CRを、バイト位置を保ったまま文法が認識する改行にする。
            for (at, _) in self.src.match_indices('\r') {
                if self.src.as_bytes().get(at + 1) != Some(&b'\n') {
                    input.to_mut().replace_range(at..at + 1, "\n");
                }
            }
        }
        let mut parser = Parser::new();
        parser
            .set_language(&language.grammar())
            .expect("bundled tree-sitter grammar");
        let tree = parser
            .parse(input.as_ref(), None)
            .expect("parser with no cancellation");
        // 本文から除外する構文の中にあるコメントも集める。
        let mut comments_only_until = 0;
        let mut cursor = tree.walk();
        'walk: loop {
            let node = cursor.node();
            if matches!(node.kind(), "comment" | "line_comment" | "block_comment") {
                self.comment(language, node);
            } else {
                if node.start_byte() >= comments_only_until && !self.visit(language, node) {
                    comments_only_until = node.end_byte();
                }
                if cursor.goto_first_child() {
                    continue;
                }
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break 'walk;
                }
            }
        }
    }

    /// 子孫の本文も抽出するときだけ `true` を返す。
    fn visit(&mut self, language: Language, node: Node<'_>) -> bool {
        use Language::*;
        match (language, node.kind()) {
            (Rust, "string_literal" | "raw_string_literal") => {
                let raw = &self.src[node.byte_range()];
                if !node.has_error() && raw.starts_with(['"', 'r']) {
                    self.literal_children(node, "string_content");
                }
            }
            (Python, "string") => self.python_string(node),
            (Go, "raw_string_literal" | "interpreted_string_literal") => {
                if !node.has_error() && !is_field(node, "tag") && !is_field(node, "path") {
                    let content = if node.kind() == "raw_string_literal" {
                        "raw_string_literal_content"
                    } else {
                        "interpreted_string_literal_content"
                    };
                    self.literal_children(node, content);
                }
            }
            (Yaml, "flow_node" | "block_node") => {
                return !is_field(node, "key")
                    && node
                        .parent()
                        .is_none_or(|parent| parent.kind() != "flow_mapping");
            }
            (Yaml, "string_scalar") => self.lines(node.byte_range(), false, false),
            (Yaml, "block_scalar") => {
                let range = node.byte_range();
                if let Some(newline) = self.src[range.clone()].find('\n') {
                    self.lines(range.start + newline + 1..range.end, false, false);
                }
            }
            (Yaml, "double_quote_scalar" | "single_quote_scalar") => {
                if !node.has_error()
                    && let Some(open) = node.child(0)
                {
                    let delimiter = &self.src[open.byte_range()];
                    let end = node.end_byte() - delimiter.len();
                    self.without_escapes(node, open.end_byte()..end, false);
                }
            }
            _ => return true,
        }
        false
    }

    fn comment(&mut self, language: Language, node: Node<'_>) {
        let range = node.byte_range();
        let raw = &self.src[range.clone()];
        if matches!(language, Language::Go)
            && (["//go:", "//line ", "/*line "]
                .iter()
                .any(|prefix| raw.starts_with(prefix))
                || raw
                    .strip_prefix("//")
                    .and_then(|text| text.trim().strip_prefix("+build"))
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace)))
        {
            return;
        }
        if matches!(language, Language::Python) && range.start == 0 && raw.starts_with("#!") {
            return;
        }
        if raw.starts_with('#') {
            self.lines(range.start + 1..range.end, true, false);
            return;
        }
        let start = node
            .child_by_field_name("doc")
            .map_or(range.start + 2, |doc| doc.start_byte());
        self.c_comment(start, range);
    }

    fn c_comment(&mut self, start: usize, range: Range<usize>) {
        let raw = &self.src[range.clone()];
        let block = raw.starts_with("/*");
        let end = if block && raw.ends_with("*/") {
            range.end - 2
        } else {
            range.end
        };
        self.lines(start..end, true, block);
    }

    fn python_string(&mut self, node: Node<'_>) {
        if node.has_error() || !is_python_text_string(self.src, node) {
            return;
        }
        let docstring = is_python_docstring(self.src, node);
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "string_content" {
                self.without_escapes(child, child.byte_range(), docstring);
            }
        }
    }

    fn literal_children(&mut self, node: Node<'_>, kind: &str) {
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == kind {
                self.lines(child.byte_range(), false, false);
            }
        }
    }

    fn without_escapes(&mut self, node: Node<'_>, range: Range<usize>, docstring: bool) {
        let mut start = range.start;
        for escape in node
            .named_children(&mut node.walk())
            .filter(|child| child.kind() == "escape_sequence")
        {
            self.lines(start..escape.start_byte(), docstring, false);
            start = escape.end_byte();
        }
        self.lines(start..range.end, docstring, false);
    }

    fn markup_text(&mut self, range: Range<usize>) {
        let mut start = range.start;
        for (offset, _) in self.src[range.clone()].match_indices('&') {
            let at = range.start + offset;
            if let Some((len, _)) =
                crate::prose::character_reference::decode(&self.src[at..range.end])
            {
                self.lines(start..at, false, false);
                start = at + len;
            }
        }
        self.lines(start..range.end, false, false);
    }

    fn lines(&mut self, range: Range<usize>, comment: bool, c_block: bool) {
        let mut start = range.start;
        for raw in self.src[range].split_inclusive(['\r', '\n']) {
            let mut body = raw.trim_start_matches([' ', '\t', '\r', '\n']);
            if c_block {
                // JSDocの先頭と、ブロックコメントの各行の飾りを取り除く。
                body = body.trim_start_matches('*').trim_start_matches([' ', '\t']);
            }
            let text = body.trim_end_matches([' ', '\t', '\r', '\n']);
            if !text.is_empty() && lang::is_source_text(text, comment, self.all_languages) {
                let body_start = start + raw.len() - body.len();
                self.ranges.push(body_start..body_start + text.len());
            }
            start += raw.len();
        }
    }
}

fn is_field(node: Node<'_>, field: &str) -> bool {
    node.parent()
        .and_then(|parent| parent.child_by_field_name(field))
        == Some(node)
}

fn display_attribute(name: &[u8]) -> bool {
    matches!(
        name,
        b"alt" | b"aria-description" | b"aria-label" | b"placeholder" | b"title"
    )
}

fn is_python_text_string(src: &str, node: Node<'_>) -> bool {
    node.named_child(0).is_some_and(|start| {
        let prefix = src[start.byte_range()].trim_end_matches(['\'', '"']);
        !prefix.contains(['b', 'B', 'f', 'F', 't', 'T'])
    })
}

fn is_python_docstring(src: &str, mut node: Node<'_>) -> bool {
    while let Some(parent) = node.parent() {
        match parent.kind() {
            "parenthesized_expression" => {}
            "concatenated_string" => {
                if parent
                    .named_children(&mut parent.walk())
                    .filter(|child| child.kind() == "string")
                    .any(|child| !is_python_text_string(src, child))
                {
                    return false;
                }
            }
            _ => break,
        }
        node = parent;
    }
    let Some(statement) = node
        .parent()
        .filter(|parent| parent.kind() == "expression_statement")
    else {
        return false;
    };
    // 末尾にコンマがある式文は、構文木にtupleノードがなくてもタプルになる。
    if statement
        .children(&mut statement.walk())
        .any(|child| child.kind() == ",")
    {
        return false;
    }
    let Some(body) = statement.parent() else {
        return false;
    };
    (body.kind() == "module"
        || body.kind() == "block"
            && body.parent().is_some_and(|owner| {
                matches!(owner.kind(), "class_definition" | "function_definition")
            }))
        && body
            .named_children(&mut body.walk())
            .find(|child| child.kind() != "comment")
            == Some(statement)
}
