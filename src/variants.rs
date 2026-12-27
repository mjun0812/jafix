//! ファイルをまたぐ表記揺れの候補と、利用者が選んだ置き換えのprh辞書。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use clap::Args;
use regex::Regex;
use serde_json::json;

use crate::apply::LineIndex;
use crate::morph::{self, Token};
use crate::text_file::{InputEncoding, TextFile};
use crate::{js_regex, lang, prose, rules, write_stdout};

#[derive(Args)]
pub struct Options {
    /// 集計するファイルか、Markdownとテキストファイルを再帰的に探すディレクトリ
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    /// 入力の文字コード。既定ではUTF-8、Shift_JISの順に判定する
    #[arg(long, value_enum, default_value = "auto")]
    encoding: InputEncoding,
    /// 辞書で採用する表記。指定すると候補一覧の代わりにprh辞書を標準出力に書く
    #[arg(long, requires = "replace")]
    prefer: Option<String>,
    /// 採用する表記と同じ候補にある、置き換え前の表記。繰り返し指定できる
    #[arg(long, requires = "prefer")]
    replace: Vec<String>,
}

#[derive(Default)]
struct Spelling {
    locations: Vec<Location>,
    forms: BTreeSet<Form>,
}

struct Location {
    file: usize,
    line: usize,
    column: usize,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Form {
    KanjiReading { kanji: String, reading: String },
    LongVowels(String),
}

pub fn run(options: &Options) -> Result<(), String> {
    let mut files = BTreeMap::new();
    for path in &options.paths {
        collect_files(path, &mut files)?;
    }
    let mut paths = Vec::new();
    let mut spellings = BTreeMap::new();
    for path in files.into_values() {
        let file = TextFile::read(&path, options.encoding)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        collect(&file.content, paths.len(), &mut spellings);
        paths.push(path);
    }
    let groups = candidate_groups(&spellings);
    let output = if let Some(preferred) = &options.prefer {
        prh_dictionary(&groups, preferred, &options.replace)?
    } else {
        render(&groups, &paths, &spellings)
    };
    write_stdout(output.as_bytes()).map_err(|error| error.to_string())
}

fn collect_files(path: &Path, files: &mut BTreeMap<PathBuf, PathBuf>) -> Result<(), String> {
    let error_at_path = |error: io::Error| format!("{}: {error}", path.display());
    let canonical = path.canonicalize().map_err(error_at_path)?;
    let metadata = fs::metadata(&canonical).map_err(error_at_path)?;
    if metadata.is_file() {
        files.entry(canonical).or_insert_with(|| path.to_owned());
        return Ok(());
    }
    if !metadata.is_dir() {
        return Err(format!(
            "{}: ファイルかディレクトリを指定してください",
            path.display()
        ));
    }
    for entry in fs::read_dir(path).map_err(error_at_path)? {
        let entry = entry.map_err(error_at_path)?;
        let kind = entry.file_type().map_err(error_at_path)?;
        let child = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if kind.is_dir()
            || (kind.is_file()
                && child
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| {
                        ["md", "markdown", "txt"]
                            .iter()
                            .any(|ext| extension.eq_ignore_ascii_case(ext))
                    }))
        {
            collect_files(&child, files)?;
        }
    }
    Ok(())
}

fn collect(src: &str, file: usize, spellings: &mut BTreeMap<String, Spelling>) {
    static JAPANESE_WORD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ーA-Za-z0-9]+$").unwrap()
    });
    let index = LineIndex::new(src);
    for part in prose::parse(src).texts {
        let text = &src[part.range.clone()];
        let tokens = morph::tokenize(text);
        for term in tokens.chunk_by(|left, right| {
            noun_part(left) && noun_part(right) && left.range.end == right.range.start
        }) {
            let last = &term[term.len() - 1];
            if last.pos != "名詞" {
                continue;
            }
            let start = term[0].range.start;
            let word = &text[start..last.range.end];
            if word.is_ascii() || !JAPANESE_WORD.is_match(word) {
                continue;
            }
            let spelling = spellings.entry(word.to_owned()).or_default();
            let (line, column) = index.line_col(part.range.start + start);
            spelling.locations.push(Location { file, line, column });
            if let Some(form) = normalized_form(word, term) {
                spelling.forms.insert(form);
            }
        }
    }
}

fn noun_part(token: &Token<'_>) -> bool {
    token.pos == "名詞" || (token.pos == "接頭詞" && token.pos_detail_1 == "名詞接続")
}

fn normalized_form(word: &str, tokens: &[Token<'_>]) -> Option<Form> {
    static KATAKANA_WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[\p{sc=Katakana}ーA-Za-z0-9]+$").unwrap());
    static KANJI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{sc=Han}").unwrap());
    if KATAKANA_WORD.is_match(word) {
        // 英数字はそのまま残すので、ユーザーIDとユーザー名は別々に扱う。
        return Some(Form::LongVowels(word.replace('ー', "")));
    }
    if tokens.iter().any(|token| token.reading == "*") {
        return None;
    }
    let kanji: String = KANJI.find_iter(word).map(|m| m.as_str()).collect();
    if kanji.is_empty() {
        return None;
    }
    Some(Form::KanjiReading {
        kanji,
        reading: tokens.iter().map(|token| token.reading).collect(),
    })
}

fn candidate_groups(spellings: &BTreeMap<String, Spelling>) -> BTreeSet<BTreeSet<&str>> {
    let mut dictionary_groups = BTreeMap::<_, BTreeSet<_>>::new();
    let mut similar_forms = BTreeMap::<_, BTreeSet<_>>::new();
    let mut registered = BTreeMap::<_, BTreeSet<_>>::new();
    for (word, spelling) in spellings {
        let word = word.as_str();
        for group in rules::spelling_groups(word) {
            dictionary_groups.entry(group).or_default().insert(word);
            registered.entry(word).or_default().insert(group);
        }
        for form in &spelling.forms {
            similar_forms.entry(form).or_default().insert(word);
        }
    }

    let mut groups = BTreeSet::new();
    for members in similar_forms
        .into_values()
        .filter(|members| members.len() > 1)
    {
        // 辞書にある表記が同じ語彙番号を共有するときだけ、未登録の表記もそこへ加える。
        let mut known = members.iter().filter_map(|word| registered.get(word));
        let mut shared = known.next().cloned().unwrap_or_default();
        for entries in known {
            shared.retain(|group| entries.contains(group));
        }
        if shared.is_empty() {
            // 辞書で別の語彙として扱う表記は、長音などの特徴が一致しても混ぜない。
            let unregistered: BTreeSet<_> = members
                .into_iter()
                .filter(|word| !registered.contains_key(word))
                .collect();
            if unregistered.len() > 1 {
                groups.insert(unregistered);
            }
            continue;
        }
        for group in shared {
            dictionary_groups.get_mut(&group).unwrap().extend(&members);
        }
    }
    groups.extend(
        dictionary_groups
            .into_values()
            .filter(|members| members.len() > 1),
    );
    groups
}

fn render(
    groups: &BTreeSet<BTreeSet<&str>>,
    paths: &[PathBuf],
    spellings: &BTreeMap<String, Spelling>,
) -> String {
    let mut output = String::new();
    if groups.is_empty() {
        return "表記揺れの候補はありません\n".into();
    }
    for (i, group) in groups.iter().enumerate() {
        if i > 0 {
            output.push('\n');
        }
        let mut words: Vec<_> = group
            .iter()
            .map(|&word| (word, &spellings[word].locations))
            .collect();
        words.sort_by_key(|(word, locations)| (std::cmp::Reverse(locations.len()), *word));
        for (word, locations) in words {
            let _ = writeln!(output, "{word} {}件", locations.len());
            for location in locations {
                output.push_str("  ");
                lang::push_sanitized(&mut output, &paths[location.file].to_string_lossy());
                let _ = writeln!(output, ":{}:{}", location.line, location.column);
            }
        }
    }
    output
}

fn prh_dictionary(
    groups: &BTreeSet<BTreeSet<&str>>,
    preferred: &str,
    replacements: &[String],
) -> Result<String, String> {
    if replacements.iter().any(|word| word == preferred) {
        return Err("--prefer と --replace に同じ表記は指定できません".into());
    }
    let replacements: BTreeSet<&str> = replacements.iter().map(String::as_str).collect();
    if !groups
        .iter()
        .any(|group| group.contains(preferred) && replacements.is_subset(group))
    {
        return Err("--prefer と --replace には同じ候補に出た表記を指定してください".into());
    }
    // prhのパターンで複合語の一部や動詞の活用形を拾いにくくする。
    // 直前に名詞を構成しうる文字があれば外し、後ろは助詞などが続く箇所を境界に含める。
    let mut yaml = format!(
        "rules:\n  - expected: {}\n    patterns:\n",
        json!(preferred)
    );
    for word in replacements {
        let word = js_regex::escape(word);
        let pattern = format!(
            r"/(?<![\p{{sc=Han}}\p{{sc=Katakana}}ーおごA-Za-z0-9_]){word}(?=$|[^\p{{L}}\p{{M}}\p{{N}}_ー]|[はがをにとのへもでや]|から|まで|より|など|です|だ)/"
        );
        let _ = writeln!(yaml, "      - {}", json!(pattern));
    }
    Ok(yaml)
}
