use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::ops::Range;
use std::path::PathBuf;
use std::process::Command;

use crate::apply::TargetLines;

pub struct FileTarget {
    pub path: PathBuf,
    pub lines: TargetLines,
    pub blob: Option<String>,
}

pub struct Selection {
    pub root: PathBuf,
    pub files: Vec<FileTarget>,
}

#[derive(Clone, Copy)]
pub enum Comparison<'a> {
    Worktree,
    FromCommit(&'a str),
    Staged,
    Commits(&'a str),
}

pub fn select(paths: &[PathBuf], comparison: Comparison<'_>) -> Result<Selection, String> {
    let filter = match comparison {
        Comparison::FromCommit(_) | Comparison::Commits(_) => "--diff-filter=AMRT",
        Comparison::Worktree | Comparison::Staged => "--diff-filter=AMR",
    };
    let (root, patch) = diff(paths, comparison, filter)?;
    let changes = parse(&patch).ok_or("Git差分の対象行を読み取れない")?;
    let reads_blob = matches!(comparison, Comparison::Staged | Comparison::Commits(_));
    let files = changes
        .into_iter()
        .filter_map(|change| {
            let (path, blob) = change.after?;
            let lines: BTreeSet<_> = change.lines.into_iter().flatten().collect();
            (!lines.is_empty()).then(|| FileTarget {
                path,
                lines: TargetLines::Lines(lines),
                blob: reads_blob.then(|| blob.to_owned()),
            })
        })
        .collect();
    Ok(Selection { root, files })
}

pub struct DocumentTarget {
    pub before: Option<(PathBuf, String)>,
    pub after: Option<PathBuf>,
}

pub fn select_documents(paths: &[PathBuf]) -> Result<(PathBuf, Vec<DocumentTarget>), String> {
    // パス指定で片側が消える前に、リポジトリ全体で改名を検出する。
    let (root, patch) = diff(&[], Comparison::Worktree, "--diff-filter=AMDR")?;
    let selected = if paths.is_empty() {
        None
    } else {
        let names = git_output(
            Command::new("git")
                .args([
                    "--literal-pathspecs",
                    "diff",
                    "--name-only",
                    "--no-renames",
                    "--no-relative",
                    "--ignore-submodules=all",
                    "-z",
                    "HEAD",
                    "--",
                ])
                .args(paths),
        )?;
        Some(
            names
                .split(|&byte| byte == 0)
                .filter(|name| !name.is_empty())
                .map(git_path)
                .collect::<Result<BTreeSet<_>, _>>()?,
        )
    };
    let changes = parse(&patch).ok_or("Git差分から比較する文書を読み取れない")?;
    let files = changes
        .into_iter()
        .filter(|change| {
            selected.as_ref().is_none_or(|paths| {
                change
                    .before
                    .iter()
                    .chain(&change.after)
                    .any(|(path, _)| paths.contains(path))
            })
        })
        .map(|change| DocumentTarget {
            before: change.before.map(|(path, blob)| (path, blob.to_owned())),
            after: change.after.map(|(path, _)| path),
        })
        .collect();
    Ok((root, files))
}

fn diff(
    paths: &[PathBuf],
    comparison: Comparison<'_>,
    filter: &str,
) -> Result<(PathBuf, Vec<u8>), String> {
    let root = git_output(Command::new("git").args(["rev-parse", "--show-toplevel"]))?;
    let root = git_path(
        root.strip_suffix(b"\n")
            .ok_or("Gitのルートを読み取れない")?,
    )?
    .canonicalize()
    .map_err(|error| format!("Gitのルートを開けない: {error}"))?;
    let revision = match comparison {
        Comparison::Worktree => "HEAD".into(),
        Comparison::FromCommit(base) => resolve_commit(base)?,
        Comparison::Staged => "--cached".into(),
        Comparison::Commits(range) => resolve_range(range)?,
    };
    let mut command = Command::new("git");
    if matches!(comparison, Comparison::FromCommit(_)) {
        // 更新時刻だけが変わったファイルをrawだけに出さないようにする。
        command.args(["-c", "diff.autoRefreshIndex=true"]);
    }
    // rawはパスとblob IDをNUL区切りで返し、patchは同じ順に変更後の行番号を返す。
    let patch = git_output(
        command
            .args([
                "--literal-pathspecs",
                "diff",
                "--patch-with-raw",
                "--no-abbrev",
                "-z",
                "--unified=0",
                "--inter-hunk-context=0",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--no-relative",
                "--find-renames",
                "--ignore-submodules=all",
                filter,
            ])
            .arg(revision)
            .arg("--")
            .args(paths),
    )?;
    Ok((root, patch))
}

fn resolve_range(range: &str) -> Result<String, String> {
    let invalid = "`--diff=BASE..HEAD`または`--diff=BASE...HEAD`を指定してください";
    let (before, after) = range.split_once("..").ok_or(invalid)?;
    let (separator, after) = match after.strip_prefix('.') {
        Some(after) => ("...", after),
        None => ("..", after),
    };
    if before.is_empty() || after.is_empty() {
        return Err(invalid.into());
    }
    let before = resolve_commit(before)?;
    let after = resolve_commit(after)?;
    Ok(format!("{before}{separator}{after}"))
}

fn resolve_commit(revision: &str) -> Result<String, String> {
    let output = git_output(Command::new("git").args([
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{revision}^{{commit}}"),
    ]))
    .map_err(|error| format!("リビジョン `{revision}` をコミットとして解決できない: {error}"))?;
    Ok(String::from_utf8_lossy(&output).trim_end().to_owned())
}

struct Change<'a> {
    before: Option<(PathBuf, &'a str)>,
    after: Option<(PathBuf, &'a str)>,
    lines: Vec<Range<usize>>,
}

fn parse(patch: &[u8]) -> Option<Vec<Change<'_>>> {
    if patch.is_empty() {
        return Some(Vec::new());
    }
    let separator = patch.windows(2).position(|pair| pair == b"\0\0")?;
    let mut records = patch[..separator].split(|&byte| byte == 0);
    let mut patch_lines = patch[separator + 2..]
        .split(|&byte| byte == b'\n')
        .peekable();
    let mut changes = Vec::new();
    while let Some(metadata) = records.next() {
        if !patch_lines.next()?.starts_with(b"diff --git ") {
            return None;
        }
        let mut metadata = std::str::from_utf8(metadata).ok()?.split(' ');
        let old_mode = metadata.next()?.strip_prefix(':')?;
        let new_mode = metadata.next()?;
        let old_blob = metadata.next()?;
        let new_blob = metadata.next()?;
        let status = metadata.next()?;
        let old_path = records.next()?;
        let new_path = if status.starts_with('R') {
            records.next()?
        } else {
            old_path
        };

        if status == "T" {
            // ファイル種別の変更はrawでは1件、patchでは削除と追加に分かれる。
            patch_lines.find(|line| line.starts_with(b"diff --git "))?;
        }
        let mut lines = Vec::new();
        while let Some(line) = patch_lines.next_if(|line| !line.starts_with(b"diff --git ")) {
            if let Some(header) = line.strip_prefix(b"@@ -") {
                lines.push(new_lines(header)?);
            }
        }
        if lines.is_empty() {
            continue;
        }
        let regular = |mode| matches!(mode, "100644" | "100755");
        let before = regular(old_mode)
            .then(|| git_path(old_path).map(|path| (path, old_blob)))
            .transpose()
            .ok()?;
        let after = regular(new_mode)
            .then(|| git_path(new_path).map(|path| (path, new_blob)))
            .transpose()
            .ok()?;
        if before.is_some() || after.is_some() {
            changes.push(Change {
                before,
                after,
                lines,
            });
        }
    }
    if patch_lines.next().is_some() {
        return None;
    }
    Some(changes)
}

pub(crate) fn new_lines(header: &[u8]) -> Option<Range<usize>> {
    let range = std::str::from_utf8(header.split(|&byte| byte == b' ').nth(1)?)
        .ok()?
        .strip_prefix('+')?;
    let (start, count) = range.split_once(',').unwrap_or((range, "1"));
    let start = start.parse::<usize>().ok()?;
    Some(start..start.checked_add(count.parse().ok()?)?)
}

#[cfg(unix)]
fn git_path(bytes: &[u8]) -> Result<PathBuf, String> {
    use std::os::unix::ffi::OsStrExt;
    Ok(PathBuf::from(OsStr::from_bytes(bytes)))
}

#[cfg(not(unix))]
fn git_path(bytes: &[u8]) -> Result<PathBuf, String> {
    let path = std::str::from_utf8(bytes).map_err(|_| "GitのパスをUTF-8として読めない")?;
    Ok(PathBuf::from(OsStr::new(path)))
}

pub fn read_blob(blob: &str) -> Result<Vec<u8>, String> {
    git_output(Command::new("git").args(["cat-file", "blob", blob]))
}

fn git_output(command: &mut Command) -> Result<Vec<u8>, String> {
    let output = command
        .output()
        .map_err(|error| format!("Gitを起動できない: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Git: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}
