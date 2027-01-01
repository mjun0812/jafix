use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{Target, Targets};
use crate::apply::TargetLines;

#[derive(Deserialize)]
struct Input {
    cwd: PathBuf,
    tool: String,
    status: String,
    result: Option<Output>,
}

#[derive(Deserialize)]
struct Output {
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Metadata {
    files: Vec<FileDiff>,
}

#[derive(Deserialize)]
struct FileDiff {
    file: PathBuf,
    status: String,
    patch: String,
}

/// OpenCode v2のexecute.afterイベントにセッションのcwdを付けたものを読む。
/// 移動やフォーマット後のファイル名と差分はツールの結果に入っている。
pub fn targets(input: &str, mut is_excluded: impl FnMut(&Path) -> Result<bool, String>) -> Targets {
    let mut targets = Targets::default();
    let input: Input = match serde_json::from_str(input) {
        Ok(input) => input,
        Err(e) => {
            targets
                .errors
                .push(format!("hookの入力JSONを読めない: {e}"));
            return targets;
        }
    };
    if input.status != "completed" || !matches!(input.tool.as_str(), "edit" | "write" | "patch") {
        return targets;
    }
    targets.cwd = input.cwd;
    let Some(metadata) = input.result.and_then(|result| result.metadata) else {
        targets
            .errors
            .push("OpenCodeの結果に `metadata.files` が無い".into());
        return targets;
    };
    for file in metadata.files {
        if file.status == "deleted" {
            continue;
        }
        let path = targets.cwd.join(file.file);
        if !targets.includes(&path, &mut is_excluded) {
            continue;
        }
        match added_lines(&file.patch) {
            Some(lines) if lines.is_empty() => {}
            Some(lines) => targets.files.push(Target {
                path,
                lines: TargetLines::Lines(lines),
            }),
            None => targets
                .errors
                .push(format!("{}: OpenCodeの差分を読めない", path.display())),
        }
    }
    targets
}

fn added_lines(patch: &str) -> Option<BTreeSet<usize>> {
    let mut lines = BTreeSet::new();
    let mut next = None;
    for line in patch.lines() {
        if let Some(header) = line.strip_prefix("@@ -") {
            next = Some(crate::git_diff::new_lines(header.as_bytes())?);
            continue;
        }
        let Some(range) = &mut next else {
            continue;
        };
        match line.as_bytes().first() {
            Some(b'+') => {
                lines.insert(range.next()?);
            }
            Some(b' ') => {
                range.next()?;
            }
            Some(b'-' | b'\\') => {}
            _ => return None,
        }
    }
    Some(lines)
}
