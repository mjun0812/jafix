use std::ops::Range;
use std::sync::LazyLock;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    ComputedMemberExpression, ExportAllDeclaration, ExportFromDeclaration, Expression,
    ImportDeclaration, ImportExpression, JSXAttribute, JSXAttributeName, JSXAttributeValue,
    JSXText, ModuleExportName, PropertyKey, StringLiteral, TSEnumMemberName,
    TSExternalModuleReference, TSImportType, TaggedTemplateExpression, TemplateLiteral,
};
use oxc_ast_visit::Visit;
use oxc_span::SourceType;
use regex::Regex;

use super::{Extracted, Language, display_attribute};

pub(super) fn extract(out: &mut Extracted<'_>, language: Language) {
    let source_type = match language {
        Language::JavaScript => SourceType::unambiguous().with_jsx(true),
        Language::TypeScript => SourceType::ts(),
        Language::Tsx => SourceType::tsx(),
        _ => unreachable!("JavaScript-family language"),
    };
    let allocator = Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, out.src, source_type).parse();
    // 補間や対象外の属性などに含まれるコメントも、式の走査と独立して集める。
    for comment in &parsed.program.comments {
        let span = comment.content_span();
        out.lines(
            span.start as usize..span.end as usize,
            true,
            comment.is_block(),
        );
    }
    Strings(out).visit_program(&parsed.program);
}

struct Strings<'a, 'src>(&'a mut Extracted<'src>);

impl<'ast> Visit<'ast> for Strings<'_, '_> {
    fn visit_string_literal(&mut self, literal: &StringLiteral<'ast>) {
        self.literal(literal.span.start as usize + 1..literal.span.end as usize - 1);
    }

    fn visit_template_literal(&mut self, literal: &TemplateLiteral<'ast>) {
        if literal.expressions.is_empty() {
            self.literal(literal.span.start as usize + 1..literal.span.end as usize - 1);
        }
    }

    fn visit_tagged_template_expression(&mut self, expression: &TaggedTemplateExpression<'ast>) {
        self.visit_expression(&expression.tag);
    }

    fn visit_property_key(&mut self, key: &PropertyKey<'ast>) {
        if let Some(expression) = key.as_expression() {
            self.visit_expression_except_static_string(expression);
        }
    }

    fn visit_computed_member_expression(&mut self, member: &ComputedMemberExpression<'ast>) {
        self.visit_expression(&member.object);
        self.visit_expression_except_static_string(&member.expression);
    }

    fn visit_import_declaration(&mut self, _: &ImportDeclaration<'ast>) {}

    fn visit_import_expression(&mut self, import: &ImportExpression<'ast>) {
        self.visit_expression_except_static_string(&import.source);
        if let Some(options) = &import.options {
            self.visit_expression(options);
        }
    }

    fn visit_export_all_declaration(&mut self, _: &ExportAllDeclaration<'ast>) {}

    fn visit_export_from_declaration(&mut self, _: &ExportFromDeclaration<'ast>) {}

    fn visit_module_export_name(&mut self, _: &ModuleExportName<'ast>) {}

    fn visit_ts_enum_member_name(&mut self, _: &TSEnumMemberName<'ast>) {}

    fn visit_ts_external_module_reference(&mut self, _: &TSExternalModuleReference<'ast>) {}

    fn visit_ts_import_type(&mut self, import: &TSImportType<'ast>) {
        if let Some(arguments) = &import.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }
    }

    fn visit_jsx_attribute(&mut self, attribute: &JSXAttribute<'ast>) {
        if !matches!(&attribute.name, JSXAttributeName::Identifier(name) if display_attribute(name.name.as_bytes()))
        {
            return;
        }
        match &attribute.value {
            Some(JSXAttributeValue::StringLiteral(value)) => {
                self.0
                    .markup_text(value.span.start as usize + 1..value.span.end as usize - 1);
            }
            Some(value) => self.visit_jsx_attribute_value(value),
            None => {}
        }
    }

    fn visit_jsx_text(&mut self, text: &JSXText<'ast>) {
        self.0
            .markup_text(text.span.start as usize..text.span.end as usize);
    }
}

impl Strings<'_, '_> {
    fn visit_expression_except_static_string<'ast>(&mut self, expression: &Expression<'ast>) {
        match expression.get_inner_expression() {
            Expression::StringLiteral(_) => {}
            Expression::TemplateLiteral(literal) if literal.expressions.is_empty() => {}
            _ => self.visit_expression(expression),
        }
    }

    fn literal(&mut self, range: Range<usize>) {
        static ESCAPE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\\(?:u\{[0-9a-fA-F]+\}|u[0-9a-fA-F]{4}|x[0-9a-fA-F]{2}|[0-3][0-7]{1,2}|[4-7][0-7]?|\r\n|(?s:.))")
                .expect("JavaScript escape sequence")
        });
        let mut start = range.start;
        for escape in ESCAPE.find_iter(&self.0.src[range.clone()]) {
            self.0
                .lines(start..range.start + escape.start(), false, false);
            start = range.start + escape.end();
        }
        self.0.lines(start..range.end, false, false);
    }
}
