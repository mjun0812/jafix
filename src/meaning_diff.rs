mod signals;

use std::collections::{BTreeSet, HashMap};
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args;
use schemars::JsonSchema;
use serde::Serialize;
use similar::{Algorithm, DiffOp, DiffTag};

use crate::apply::LineIndex;
use crate::text_file::{InputEncoding, TextFile};
use crate::{OutputFormat, git_diff, prose, sentence};

use self::signals::{Category, Signals};

#[derive(Args)]
pub struct Options {
    /// GitのHEADと作業ツリーを比べる。パスを省略すると変更のあるファイルをすべて対象にする
    #[arg(long)]
    git: bool,
    /// 入力の文字コード。既定ではUTF-8、Shift_JISの順に判定する
    #[arg(long, value_enum, default_value = "auto")]
    encoding: InputEncoding,
    /// 結果の出力形式
    #[arg(long, value_enum, default_value = "text")]
    output_format: OutputFormat,
    /// 意味の変化の候補が1件以上あれば終了コード1を返す
    #[arg(long)]
    fail_on_change: bool,
    /// JSON出力のJSON Schemaを標準出力に書いて終える
    #[arg(long, exclusive = true)]
    schema: bool,
    /// 改稿前・改稿後のファイル。`--git` の場合は対象を絞るファイルやディレクトリ
    #[arg(value_name = "PATH")]
    paths: Vec<PathBuf>,
}

#[derive(Serialize, JsonSchema)]
struct DiffOutput {
    schema_version: u8,
    findings: Vec<Finding>,
}

#[derive(Serialize, JsonSchema)]
struct Finding {
    category: Category,
    before: Option<Location>,
    after: Option<Location>,
}

#[derive(Serialize, JsonSchema)]
struct Location {
    path: String,
    line: usize,
    excerpt: String,
}

pub fn run(options: &Options) -> Result<ExitCode, String> {
    if options.schema {
        return Ok(crate::print_json(&schemars::schema_for!(DiffOutput)));
    }
    let mut findings = Vec::new();
    let read = |path: &Path| {
        TextFile::read(path, options.encoding)
            .map(|file| file.content)
            .map_err(|error| format!("{}: {error}", path.display()))
    };
    if options.git {
        let (root, files) = git_diff::select_documents(&options.paths)?;
        for file in files {
            let before = file
                .before
                .as_ref()
                .map(|(path, blob)| {
                    let text = TextFile::decode(git_diff::read_blob(blob)?, options.encoding)
                        .map_err(|error| format!("HEAD の {}: {error}", path.display()))?;
                    Ok::<_, String>((path.as_path(), text.content))
                })
                .transpose()?;
            let after = file
                .after
                .as_deref()
                .map(|path| Ok::<_, String>((path, read(&root.join(path))?)))
                .transpose()?;
            compare(before, after, &mut findings);
        }
    } else {
        let [before, after] = options.paths.as_slice() else {
            return Err("改稿前・改稿後の2つのファイルか、--git を指定する".into());
        };
        compare(
            Some((before, read(before)?)),
            Some((after, read(after)?)),
            &mut findings,
        );
    }
    let changed = !findings.is_empty();
    let output = DiffOutput {
        schema_version: 1,
        findings,
    };
    match options.output_format {
        OutputFormat::Json => {
            let code = crate::print_json(&output);
            if code != ExitCode::SUCCESS {
                return Ok(code);
            }
        }
        OutputFormat::Text if changed => {
            write_text(output.findings).map_err(|error| error.to_string())?;
        }
        OutputFormat::Text => {}
    }
    Ok(ExitCode::from(u8::from(options.fail_on_change && changed)))
}

fn write_text(findings: Vec<Finding>) -> io::Result<()> {
    let mut stdout = io::BufWriter::new(crate::stdout_writer()?);
    for finding in findings {
        writeln!(stdout, "{}", finding.category.label())?;
        for (mark, location) in [("-", finding.before), ("+", finding.after)] {
            if let Some(location) = location {
                writeln!(
                    stdout,
                    "{mark} {}:{}: {}",
                    location.path, location.line, location.excerpt,
                )?;
            }
        }
    }
    stdout.flush()
}

struct Passage {
    line: usize,
    text: String,
    normalized: String,
}

fn compare(
    before: Option<(&Path, String)>,
    after: Option<(&Path, String)>,
    findings: &mut Vec<Finding>,
) {
    let passages = |input: &Option<(&Path, String)>| {
        input
            .as_ref()
            .map_or_else(Vec::new, |(_, text)| passages(text))
    };
    let old = passages(&before);
    let new = passages(&after);
    align(&old, &new, |old, new| {
        let old_signals = old.map_or_else(Signals::default, |unit| Signals::read(&unit.normalized));
        let new_signals = new.map_or_else(Signals::default, |unit| Signals::read(&unit.normalized));
        for category in old_signals.changes(&new_signals) {
            let location = |input: &Option<(&Path, String)>, unit: Option<&Passage>| {
                input.as_ref().zip(unit).map(|((path, _), unit)| Location {
                    path: path.display().to_string(),
                    line: unit.line,
                    excerpt: unit.text.clone(),
                })
            };
            findings.push(Finding {
                category,
                before: location(&before, old),
                after: location(&after, new),
            });
        }
    });
}

fn passages(source: &str) -> Vec<Passage> {
    let document = prose::parse(source);
    let mut ranges: Vec<_> = document
        .paragraphs
        .iter()
        .chain(&document.headings)
        .flat_map(|paragraph| {
            sentence::list_sentences(source, paragraph)
                .iter()
                .map(|sentence| (sentence.range.clone(), paragraph.lines.as_slice()))
        })
        .chain(
            document
                .table_cells
                .into_iter()
                .map(|range| (range, &[][..])),
        )
        .collect();
    ranges.sort_unstable_by_key(|(range, _)| range.start);
    let lines = LineIndex::new(source);
    ranges
        .into_iter()
        .filter_map(|(range, quote_lines)| {
            let first = document
                .texts
                .partition_point(|text| text.range.end <= range.start);
            let mut text = String::new();
            let mut previous = range.start;
            for part in document.texts[first..]
                .iter()
                .take_while(|part| part.range.start < range.end)
            {
                let start = part.range.start.max(range.start);
                let end = part.range.end.min(range.end);
                if source[previous..start].contains('\n') {
                    text.push(' ');
                }
                if quote_lines.is_empty() {
                    text.push_str(&prose::decode_text(&source[start..end]));
                } else {
                    let first = quote_lines.partition_point(|line| line.end <= start);
                    for (index, line) in quote_lines[first..]
                        .iter()
                        .take_while(|line| line.start < end)
                        .enumerate()
                    {
                        if index > 0 {
                            text.push(' ');
                        }
                        text.push_str(&prose::decode_text(
                            &source[start.max(line.start)..end.min(line.end)],
                        ));
                    }
                }
                previous = end;
            }
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            (!text.is_empty()).then(|| Passage {
                line: lines.line(range.start),
                normalized: text
                    .chars()
                    .map(|ch| match ch {
                        '！'..='～' => char::from_u32(ch as u32 - 0xfee0).unwrap(),
                        '−' => '-',
                        '￥' => '¥',
                        _ => ch,
                    })
                    .collect(),
                text,
            })
        })
        .collect()
}

fn align<'a>(
    old: &'a [Passage],
    new: &'a [Passage],
    mut compare: impl FnMut(Option<&'a Passage>, Option<&'a Passage>),
) {
    let texts = |passages: &'a [Passage]| {
        passages
            .iter()
            .map(|passage| passage.normalized.as_str())
            .collect::<Vec<_>>()
    };
    let (old_texts, new_texts) = (texts(old), texts(new));
    let changes: Vec<DiffOp> =
        similar::capture_diff_slices(Algorithm::Patience, &old_texts, &new_texts)
            .into_iter()
            .filter(|op| op.tag() != DiffTag::Equal)
            .collect();
    // 別の変更範囲へ移った文も、両側に残った出現回数が同じ分だけ相殺する。
    let counts = |texts: &[&'a str], range: fn(&DiffOp) -> Range<usize>| {
        let mut counts = HashMap::<&str, usize>::new();
        for text in changes.iter().flat_map(|op| &texts[range(op)]) {
            *counts.entry(text).or_default() += 1;
        }
        counts
    };
    let mut old_moved = counts(&old_texts, DiffOp::old_range);
    let new_counts = counts(&new_texts, DiffOp::new_range);
    old_moved.retain(|text, count| {
        let Some(other) = new_counts.get(text) else {
            return false;
        };
        *count = (*count).min(*other);
        true
    });
    let mut new_moved = old_moved.clone();
    for op in changes {
        let old_block = without_moves(&old[op.old_range()], &mut old_moved);
        let new_block = without_moves(&new[op.new_range()], &mut new_moved);
        if let ([left], [right]) = (old_block.as_slice(), new_block.as_slice()) {
            compare(Some(left), Some(right));
            continue;
        }
        let mut remaining = new_block.as_slice();
        for left in old_block {
            let left_pairs = bigrams(&left.normalized);
            let best = remaining
                .iter()
                .take(4)
                .enumerate()
                .filter_map(|(index, right)| {
                    let right_pairs = bigrams(&right.normalized);
                    let shared = left_pairs.intersection(&right_pairs).count();
                    let score =
                        2.0 * shared as f64 / (left_pairs.len() + right_pairs.len()).max(1) as f64;
                    (score >= 0.45).then_some((index, score))
                })
                .max_by(|(i, a), (j, b)| a.total_cmp(b).then_with(|| j.cmp(i)));
            let Some((index, _)) = best else {
                compare(Some(left), None);
                continue;
            };
            for right in &remaining[..index] {
                compare(None, Some(right));
            }
            compare(Some(left), Some(remaining[index]));
            remaining = &remaining[index + 1..];
        }
        for right in remaining {
            compare(None, Some(right));
        }
    }
}

fn without_moves<'a>(
    passages: &'a [Passage],
    moved: &mut HashMap<&str, usize>,
) -> Vec<&'a Passage> {
    passages
        .iter()
        .filter(|passage| {
            if let Some(count) = moved.get_mut(passage.normalized.as_str())
                && *count > 0
            {
                *count -= 1;
                return false;
            }
            true
        })
        .collect()
}

fn bigrams(text: &str) -> BTreeSet<(char, char)> {
    text.chars().zip(text.chars().skip(1)).collect()
}
