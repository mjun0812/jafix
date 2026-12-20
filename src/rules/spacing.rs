//! `preset-ja-spacing` の本文とインライン要素の空白。JTFと共通の空白の判定もここで行う。

mod around;
mod texts;

use crate::prose::Document;

use super::builtin::Builtin;
use super::{FixRuleFinding, Report};

/// 修正ルールになる側の箇所を、見出しの中のものも含めて返す。重なりは解かない
pub fn find(src: &str, document: &Document, builtin: &Builtin) -> Vec<FixRuleFinding> {
    let mut findings = texts::find(src, &document.texts, builtin);
    findings.extend(around::find(src, &document.inline_nodes, builtin));
    findings
}

/// 指摘ルールになる側 (空白を求める `ja-space-between-half-and-full-width`、
/// 4つの `ja-space-around-*` の `true` の側、`ja-space-after-exclamation`、`ja-space-after-question`、
/// `ja-nakaguro-or-halfwidth-space-between-katakana`) の指摘を返す。見出しの中でも、アンカーの補足を付けない
pub fn report(src: &str, document: &Document, builtin: &Builtin) -> Vec<Report> {
    let mut reports = texts::report(src, &document.texts, builtin);
    reports.extend(around::report(src, &document.inline_nodes, builtin));
    reports
}
