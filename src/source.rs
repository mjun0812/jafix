//! ソースコードを構文木で読み、校正する本文の範囲を原文のバイト位置で返す。

use std::ops::Range;
use std::path::Path;

use tree_sitter::{Node, Parser};

use crate::lang;
use crate::prose::{Context, Document, HtmlComment, Inline, InlineKind, Paragraph, Prose};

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
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::Html => tree_sitter_html::LANGUAGE.into(),
            Self::Yaml => tree_sitter_yaml::LANGUAGE.into(),
            Self::Toml => tree_sitter_toml_ng::LANGUAGE.into(),
        }
    }
}

pub fn parse(src: &str, language: Language, all_languages: bool) -> Document {
    let mut parser = Parser::new();
    parser
        .set_language(&language.grammar())
        .expect("bundled tree-sitter grammar");
    let tree = parser
        .parse(src, None)
        .expect("parser with no cancellation");
    let mut collected = Extracted {
        src,
        all_languages,
        ranges: Vec::new(),
        html_comments: Vec::new(),
    };
    // 深く入れ子になった構文木でも呼び出しスタックを消費しない。
    let mut cursor = tree.walk();
    'walk: loop {
        if collected.visit(language, cursor.node()) && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    // YAMLのブロックの見出しにあるコメントは、先に集めたブロック本文より前にある。
    collected.ranges.sort_unstable_by_key(|range| range.start);
    let mut document = Document {
        comments: collected.html_comments,
        ..Document::default()
    };
    for range in collected.ranges {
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
                text: src[range.clone()].to_owned(),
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
    /// 子もたどるときだけ `true` を返す。
    fn visit(&mut self, language: Language, node: Node<'_>) -> bool {
        use Language::*;
        match (language, node.kind()) {
            (_, "comment" | "line_comment" | "block_comment") => self.comment(language, node),
            (Rust, "string_literal" | "raw_string_literal") => {
                let raw = &self.src[node.byte_range()];
                if !node.has_error() && raw.starts_with(['"', 'r']) {
                    self.literal_children(node, "string_content");
                }
            }
            (JavaScript | TypeScript | Tsx, "string" | "template_string") => {
                self.javascript_string(node);
            }
            (JavaScript | Tsx, "jsx_attribute") => {
                return node
                    .named_child(0)
                    .is_some_and(|name| display_attribute(&self.src[name.byte_range()], false));
            }
            (JavaScript | Tsx, "jsx_text") | (Html, "text") => {
                self.lines(node.byte_range(), false, false);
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
            (Html, "attribute") => {
                return node
                    .named_child(0)
                    .is_some_and(|name| display_attribute(&self.src[name.byte_range()], true));
            }
            (Html, "attribute_value") => self.html_attribute_value(node.byte_range()),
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
                return true;
            }
            (Yaml, "double_quote_scalar" | "single_quote_scalar") | (Toml, "string") => {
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
            && ["//go:", "//line ", "/*line ", "// +build "]
                .iter()
                .any(|prefix| raw.starts_with(prefix))
        {
            return;
        }
        if matches!(language, Language::Html) {
            if let Some(body) = raw
                .strip_prefix("<!--")
                .and_then(|raw| raw.strip_suffix("-->"))
            {
                let start = range.start + 4;
                let content = start..start + body.len();
                self.html_comments.push(HtmlComment {
                    start: range.start,
                    content: content.clone(),
                });
                self.lines(content, true, false);
            }
            return;
        }
        if raw.starts_with("#!") {
            return;
        }
        let block = raw.starts_with("/*");
        let start = if let Some(doc) = node.child_by_field_name("doc") {
            doc.start_byte()
        } else if raw.starts_with('#') {
            range.start + 1
        } else {
            range.start + 2
        };
        let end = if block && raw.ends_with("*/") {
            range.end - 2
        } else {
            range.end
        };
        self.lines(start..end, true, block);
    }

    fn javascript_string(&mut self, node: Node<'_>) {
        if node.has_error()
            || is_field(node, "key")
            || is_field(node, "name")
            || is_field(node, "property")
            || is_field(node, "index")
            || is_field(node, "source")
            || node.kind() == "template_string"
                && (is_field(node, "arguments")
                    || node
                        .named_children(&mut node.walk())
                        .any(|child| child.kind() == "template_substitution"))
        {
            return;
        }
        self.literal_children(node, "string_fragment");
    }

    fn python_string(&mut self, node: Node<'_>) {
        if node.has_error() {
            return;
        }
        let Some(start) = node.named_child(0) else {
            return;
        };
        let prefix = self.src[start.byte_range()].trim_end_matches(['\'', '"']);
        if prefix.contains(['b', 'B', 'f', 'F', 't', 'T']) {
            return;
        }
        let docstring = is_python_docstring(node);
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

    fn html_attribute_value(&mut self, range: Range<usize>) {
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
        for raw in self.src[range].split_inclusive('\n') {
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

fn display_attribute(name: &str, html: bool) -> bool {
    [
        "alt",
        "aria-description",
        "aria-label",
        "placeholder",
        "title",
    ]
    .into_iter()
    .any(|attribute| name == attribute || html && name.eq_ignore_ascii_case(attribute))
}

fn is_python_docstring(mut node: Node<'_>) -> bool {
    while let Some(parent) = node.parent() {
        if !matches!(
            parent.kind(),
            "parenthesized_expression" | "concatenated_string"
        ) {
            break;
        }
        node = parent;
    }
    let Some(statement) = node
        .parent()
        .filter(|parent| parent.kind() == "expression_statement")
    else {
        return false;
    };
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
