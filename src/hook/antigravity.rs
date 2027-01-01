use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use similar::{Algorithm, DiffTag, capture_diff_slices};

use super::{Target, Targets};
use crate::apply::TargetLines;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    cwd: PathBuf,
    hook_event_name: String,
    conversation_id: String,
    tool_call: ToolCall,
    #[serde(default)]
    error: String,
    #[serde(default)]
    result: String,
}

#[derive(Deserialize)]
struct ToolCall {
    id: String,
    name: String,
    args: Args,
}

#[derive(Deserialize)]
struct Args {
    #[serde(rename = "Path")]
    path: PathBuf,
}

/// Antigravityは編集結果に行単位の差分を含まない。同じ呼び出しの前後を比較する。
pub fn targets(
    input: &str,
    mut is_excluded: impl FnMut(&Path) -> Result<bool, String>,
) -> Result<(Targets, Option<String>), String> {
    let input: Input =
        serde_json::from_str(input).map_err(|e| format!("hookの入力JSONを読めない: {e}"))?;
    let mut targets = Targets {
        cwd: input.cwd,
        ..Targets::default()
    };
    let call = input.tool_call;
    let path = targets.cwd.join(call.args.path);
    let pre = input.hook_event_name == "PreToolUse";
    let result = (!pre).then_some(input.result);
    if !matches!(call.name.as_str(), "edit_file" | "write_file")
        || path.extension().is_none_or(|ext| ext != "md")
    {
        return Ok((targets, result));
    }
    let key = Sha256::digest(format!(
        "{}\0{}\0{}",
        input.conversation_id,
        call.id,
        path.display()
    ));
    let mut name = String::from("jafix-");
    for byte in key {
        let _ = write!(name, "{byte:02x}");
    }
    let snapshot = std::env::temp_dir().join(name);
    if pre {
        if targets.includes(&path, &mut is_excluded) {
            save(&path, &snapshot).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        return Ok((targets, result));
    }
    let before = fs::read(&snapshot);
    if before.is_ok() {
        fs::remove_file(&snapshot).map_err(|e| e.to_string())?;
    }
    if !input.error.is_empty() || !targets.includes(&path, &mut is_excluded) {
        return Ok((targets, result));
    }
    let before =
        before.map_err(|e| format!("{}: 編集前の行を確認できない: {e}", path.display()))?;
    let after = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let lines = capture_diff_slices(
        Algorithm::Myers,
        before.as_chunks::<32>().0,
        &hashes(&after),
    )
    .into_iter()
    .filter(|op| op.tag() != DiffTag::Equal)
    .flat_map(|op| op.new_range())
    .map(|i| i + 1)
    .collect();
    targets.files.push(Target {
        path,
        lines: TargetLines::Lines(lines),
    });
    Ok((targets, result))
}

// 操作が中止されてPostToolUseが来なくても、本文そのものを一時ファイルに残さない。
fn save(path: &Path, snapshot: &Path) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new()?;
    match fs::read_to_string(path) {
        Ok(text) => file.write_all(hashes(&text).as_flattened())?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    file.persist(snapshot)?;
    Ok(())
}

fn hashes(text: &str) -> Vec<[u8; 32]> {
    text.lines()
        .map(|line| Sha256::digest(line).into())
        .collect()
}
