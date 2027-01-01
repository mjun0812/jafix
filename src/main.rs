mod apply;
mod baseline;
mod config;
mod diagnostics;
mod filter;
mod git_diff;
mod hook;
mod js_regex;
mod lang;
mod mcp;
mod meaning_diff;
mod morph;
mod prose;
mod rules;
mod sentence;
mod source;
mod text_file;
mod usage;
mod variants;

use std::borrow::Cow;
use std::fmt::Write as _;
use std::fs;
use std::io::{IsTerminal, Read, Write};
use std::ops::ControlFlow;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use schemars::JsonSchema;
use serde::Serialize;
use similar::TextDiff;

use crate::apply::{LineIndex, TargetLines};
use crate::baseline::Baseline;
use crate::config::{Config, Configs};
use crate::diagnostics::Diagnostic;
use crate::filter::Ignored;
use crate::git_diff::{Comparison, FileTarget, Selection};
use crate::rules::RuleId;
use crate::rules::builtin::Preset;
use crate::rules::general::Links;
use crate::text_file::{InputEncoding, TextFile};

/// 標準エラーに1行書く。書けなくても何もしない。
/// 標準ライブラリの `eprintln!` は、書けないとパニックして終了コードを101にする。
/// 出力先の容量が足りないときも決めた終了コードを返せるように、このファイルでは同じ名前で置き換える
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

const ALL_LANGUAGES_HELP: &str = "日本語以外と判定した本文も校正する。既定では英語向けルールを有効にしても、日本語以外の文書は丸ごと飛ばし、混在する文書では日本語以外のブロックを対象行から外す。言語を判定できない本文 (unknown) は既定でも校正する";

/// 日本語のテキストファイルを校正する
#[derive(Parser)]
#[command(
    version,
    arg_required_else_help = true,
    args_conflicts_with_subcommands = true,
    after_help = usage::after_help(None)
)]
struct Cli {
    /// コマンド、引数、終了コード、実行例の一覧をJSONで標準出力に書く
    #[arg(long, exclusive = true)]
    usage: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// 修正ルールに当たる箇所と指摘ルールの指摘を、ファイルを書き換えずに出力する
    #[command(after_help = usage::after_help(Some("check")))]
    Check(CheckArgs),
    /// 対象行に修正ルールを適用して書き戻す
    #[command(after_help = usage::after_help(Some("fix")))]
    Fix(FixArgs),
    /// 改稿前後の本文を比べ、意味が変わった可能性のある箇所を表示する
    #[command(arg_required_else_help = true, after_help = usage::after_help(Some("diff")))]
    Diff(meaning_diff::Options),
    /// 組み込みのルールのIDと、設定を当てた後に有効かどうかを出力する
    #[command(after_help = usage::after_help(Some("rules")))]
    Rules(RulesArgs),
    /// 本文の言語 (`ja`・`other`・`unknown`) を判定し、範囲を色分けして表示する
    #[command(after_help = usage::after_help(Some("lang")))]
    Lang(LangArgs),
    /// 複数のファイルから表記揺れの候補を集め、件数と出現箇所を表示する
    #[command(after_help = usage::after_help(Some("variants")))]
    Variants(variants::Options),
    /// agentのhookの入力を標準入力から読み、今回の編集の行を直して、その行の指摘をagentへ返す
    #[command(after_help = usage::after_help(Some("hook")))]
    Hook {
        agent: Agent,
        /// 指定した名前のディレクトリ配下を校正しない
        #[arg(long)]
        exclude_dir: Option<std::ffi::OsString>,
        #[arg(long, help = ALL_LANGUAGES_HELP)]
        all_languages: bool,
    },
    /// 標準入出力を使うMCPサーバーを起動する
    #[command(after_help = usage::after_help(Some("mcp")))]
    Mcp {
        /// プロジェクト設定を探すディレクトリ。既定値はカレントディレクトリ
        #[arg(long, default_value = ".")]
        project_dir: PathBuf,
    },
}

#[derive(Args)]
struct CheckArgs {
    #[command(flatten)]
    files: Files,
    /// 差分で追加・変更した行を確認する。値なしならHEADと作業ツリー、`=BASE..HEAD` なら2つのコミット、`=BASE...HEAD` なら共通祖先と後ろのコミットを比べる
    #[arg(long, require_equals = true, value_name = "RANGE")]
    diff: Option<Option<String>>,
    /// ステージ済みの内容を読み、HEADとの差分にある行だけを確認する
    #[arg(long, conflicts_with = "diff")]
    staged: bool,
    /// 現在の指摘をベースラインJSONに保存する
    #[arg(long, value_name = "FILE", conflicts_with_all = ["baseline", "diff", "staged", "output_format"])]
    write_baseline: Option<PathBuf>,
    /// ベースラインJSONと比較し、新規の指摘だけを出力する
    #[arg(long, value_name = "FILE", conflicts_with_all = ["diff", "staged"])]
    baseline: Option<PathBuf>,
    /// 指摘の出力形式
    #[arg(long, value_enum, default_value = "text")]
    output_format: OutputFormat,
    /// `--output-format json` の出力のJSON Schemaを標準出力に書いて終える
    #[arg(long, exclusive = true)]
    schema: bool,
}

#[derive(Args)]
struct RulesArgs {
    /// 設定を探す起点のファイルかディレクトリ。既定値はカレントディレクトリ
    #[arg(default_value = ".")]
    path: PathBuf,
    /// 一覧の出力形式
    #[arg(long, value_enum, default_value = "text")]
    output_format: OutputFormat,
    /// `--output-format json` の出力のJSON Schemaを標準出力に書いて終える
    #[arg(long, exclusive = true)]
    schema: bool,
}

#[derive(Args)]
struct LangArgs {
    /// 入力の文字コード。既定ではUTF-8、Shift_JISの順に判定する
    #[arg(long, value_enum, default_value = "auto")]
    encoding: InputEncoding,
    /// 結果の出力形式
    #[arg(long, value_enum, default_value = "text")]
    output_format: OutputFormat,
    /// `--output-format json` の出力のJSON Schemaを標準出力に書いて終える。ほかの引数とは一緒に指定できない
    #[arg(long, exclusive = true)]
    schema: bool,
    /// 判定するファイル。`--schema` を指定しないときは1つ以上必要で、標準入力を読むときは `-` を指定する
    files: Vec<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Args)]
struct FixArgs {
    #[command(flatten)]
    files: Files,
    /// 作業ツリーを読み、差分で追加・変更した行だけを直す。値なしならHEAD、`=BASE` なら指定したコミットと比べる
    #[arg(long, require_equals = true, value_name = "BASE")]
    diff: Option<Option<String>>,
    /// 修正したファイルのパスを標準出力に1行ずつ表示する
    #[arg(long, conflicts_with = "show_diff")]
    list: bool,
    /// 修正したファイル数と変更の無かったファイル数を標準エラーに表示する
    #[arg(long)]
    summary: bool,
    /// 各ファイルの処理時間を秒単位で標準エラーに表示する
    #[arg(long)]
    timing: bool,
    /// 修正前後の差分を標準出力に表示する
    #[arg(long)]
    show_diff: bool,
    /// 修正結果を計算するだけで、ファイルには書き込まない
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
struct Files {
    /// 入力の文字コード。既定ではUTF-8、Shift_JISの順に判定する
    #[arg(long, value_enum, default_value = "auto")]
    encoding: InputEncoding,
    #[arg(long, help = ALL_LANGUAGES_HELP)]
    all_languages: bool,
    files: Vec<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Agent {
    Claude,
    Codex,
    Opencode,
    Antigravity,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.usage {
        return print_json(&usage::command_tree(&Cli::command()));
    }
    // `arg_required_else_help` が引数なしの実行をclapの中で終えるので、ここへ来るのは `--usage` かサブコマンドのどちらかである
    let Some(command) = cli.command else {
        return ExitCode::from(2);
    };
    match command {
        Command::Check(args) if args.schema => print_json(&schemars::schema_for!(CheckOutput)),
        Command::Check(args) => run_check(&args),
        Command::Fix(files) => run_fix(&files),
        Command::Diff(args) => match meaning_diff::run(&args) {
            Ok(code) => code,
            Err(error) => {
                eprintln!("jafix: {error}");
                ExitCode::from(2)
            }
        },
        Command::Rules(args) if args.schema => print_json(&schemars::schema_for!(RulesOutput)),
        Command::Rules(args) => run_rules(&args),
        Command::Lang(args) if args.schema => print_json(&schemars::schema_for!(LangOutput)),
        Command::Lang(args) => run_lang(&args),
        Command::Variants(args) => match variants::run(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("jafix: {error}");
                ExitCode::from(2)
            }
        },
        Command::Hook {
            agent,
            exclude_dir,
            all_languages,
        } => run_hook(agent, all_languages, exclude_dir.as_deref()),
        Command::Mcp { project_dir } => match mcp::serve(&project_dir) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("jafix: {error}");
                ExitCode::from(2)
            }
        },
    }
}

/// JSONを1行で標準出力に書く。書けなければexit 2
fn print_json(value: &impl Serialize) -> ExitCode {
    // 指摘が多いとJSONも大きいので、全体をメモリに作らず、順に書く
    let written = stdout_writer().and_then(|stdout| {
        let mut stdout = std::io::BufWriter::new(stdout);
        serde_json::to_writer(&mut stdout, value)?;
        stdout.write_all(b"\n")?;
        stdout.flush()
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("jafix: {error}");
            ExitCode::from(2)
        }
    }
}

/// `jafix rules --output-format json` の出力
#[derive(Serialize, JsonSchema)]
struct RulesOutput {
    schema_version: u8,
    rules: Vec<RuleStatus>,
}

#[derive(Serialize, JsonSchema)]
struct RuleStatus {
    /// 設定の `[rules]` のキーと、指摘の `[<rule-id>]` に使うID
    id: &'static str,
    /// 共通設定とプロジェクト設定を当てた後に有効か
    enabled: bool,
    /// このルールを束ねるpresetの名前
    presets: Vec<&'static str>,
}

/// パスが存在しないか、設定が不正ならexit 2
fn run_rules(args: &RulesArgs) -> ExitCode {
    // `for_directory` は渡されたパスの親をそのままたどるので、相対パスの `.` を先に絶対パスへ直す
    let path = match args.path.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("jafix: {}: {error}", args.path.display());
            return ExitCode::from(2);
        }
    };
    let mut configs = match Configs::load() {
        Ok(configs) => configs,
        Err(error) => {
            eprintln!("jafix: {error}");
            return ExitCode::from(2);
        }
    };
    let config = if path.is_dir() {
        configs.for_directory(&path)
    } else {
        configs.for_path(&path)
    };
    let builtin = match config {
        Ok(config) => config.builtin(),
        Err(error) => {
            eprintln!("jafix: {error}");
            return ExitCode::from(2);
        }
    };
    let mut rules: Vec<RuleStatus> = Vec::new();
    for id in RuleId::ALL {
        if let Some(rule) = rules.iter_mut().find(|rule| rule.id == id.name()) {
            rule.enabled |= builtin.is_enabled(id);
            continue;
        }
        rules.push(RuleStatus {
            id: id.name(),
            enabled: builtin.is_enabled(id),
            presets: Preset::ALL
                .into_iter()
                .filter(|preset| preset.enabled_checks().any(|rule| rule.name() == id.name()))
                .map(Preset::name)
                .collect(),
        });
    }
    let output = RulesOutput {
        schema_version: 1,
        rules,
    };
    if let OutputFormat::Json = args.output_format {
        return print_json(&output);
    }
    let mut stdout = std::io::stdout().lock();
    for rule in &output.rules {
        let enabled = if rule.enabled { "有効" } else { "無効" };
        let presets = if rule.presets.is_empty() {
            "-".to_string()
        } else {
            rule.presets.join(",")
        };
        let _ = writeln!(stdout, "{}\t{enabled}\t{presets}", rule.id);
    }
    ExitCode::SUCCESS
}

/// `jafix lang --output-format json` の出力
#[derive(Serialize, JsonSchema)]
struct LangOutput {
    schema_version: u8,
    files: Vec<FileLanguage>,
    errors: Vec<CheckError>,
}

#[derive(Serialize, JsonSchema)]
struct FileLanguage {
    path: String,
    /// 文書全体の判定言語
    language: lang::Language,
    /// 連続する同じ言語のブロックをまとめた範囲
    ranges: Vec<LanguageSpan>,
}

#[derive(Serialize, JsonSchema)]
struct LanguageSpan {
    language: lang::Language,
    /// 1始まりの開始行
    start_line: usize,
    /// 1始まりの終了行
    end_line: usize,
    /// 元のソース上の開始バイト位置 (0始まり)
    start_byte: usize,
    /// 元のソース上の終了バイト位置 (排他的)
    end_byte: usize,
}

/// 引数や読み書きの失敗があればexit 2
fn run_lang(args: &LangArgs) -> ExitCode {
    let mut output = LangOutput {
        schema_version: 1,
        files: Vec::new(),
        errors: Vec::new(),
    };
    // Windowsのコンソールは、VT処理を有効にしないと色指定を文字として表示する。有効にできなければ色を付けず、
    // `NO_COLOR` と同じく記号で言語を示す
    let color = matches!(args.output_format, OutputFormat::Text)
        && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && (!(cfg!(windows) && std::io::stdout().is_terminal())
            || anstyle_query::windows::enable_ansi_colors() == Some(true));
    // 端末表示はファイルごとに書き出し、全ファイルの表示をまとめてメモリに持たない
    let mut written = Ok(());
    let mut first = true;
    let result = visit_lang_inputs(args, &mut output.errors, |path, file| {
        let src = file.content.as_str();
        let document = prose::parse(src);
        let detection = lang::detect(src, &document);
        match args.output_format {
            OutputFormat::Text => {
                let mut rendered = String::new();
                if !first {
                    rendered.push('\n');
                }
                first = false;
                lang::render_visual(&mut rendered, &path, src, &detection, color);
                written = write_stdout(rendered.as_bytes());
                // 書き込めなくなったら、残りの入力 (名前付きパイプなど) を待たずに終える
                if written.is_err() {
                    return ControlFlow::Break(());
                }
            }
            OutputFormat::Json => {
                output.files.push(file_language(path, file, detection));
            }
        }
        ControlFlow::Continue(())
    });
    if let Err(message) = result {
        output.errors.push(CheckError {
            path: None,
            message,
        });
    }
    match args.output_format {
        OutputFormat::Text => {
            let written = match written {
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
                written => written,
            };
            for error in &output.errors {
                if let Some(path) = &error.path {
                    let mut shown = String::new();
                    lang::push_sanitized(&mut shown, path);
                    eprintln!("jafix: {shown}: {}", error.message);
                } else {
                    eprintln!("jafix: {}", error.message);
                }
            }
            if let Err(error) = written {
                eprintln!("jafix: {error}");
                return ExitCode::from(2);
            }
        }
        OutputFormat::Json => {
            let code = print_json(&output);
            if code != ExitCode::SUCCESS {
                return code;
            }
        }
    }
    if output.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

fn visit_lang_inputs(
    args: &LangArgs,
    errors: &mut Vec<CheckError>,
    mut on_file: impl FnMut(String, &TextFile) -> ControlFlow<()>,
) -> Result<(), String> {
    if args.files.is_empty() {
        return Err("判定するファイルを指定してください".into());
    }
    if args.files.iter().any(|path| path.as_os_str() == "-") {
        if args.files.len() > 1 {
            return Err("標準入力を表す `-` は、ほかのファイルと一緒に指定できない".into());
        }
        let file = match read_stdin(args.encoding, "lang") {
            Ok((_, file)) => file,
            Err(error) => {
                errors.push(CheckError {
                    path: Some(STDIN_NAME.into()),
                    message: error.to_string(),
                });
                return Ok(());
            }
        };
        let _ = on_file(STDIN_NAME.into(), &file);
        return Ok(());
    }
    for path in &args.files {
        let display_path = path.display().to_string();
        let file = match TextFile::read(path, args.encoding) {
            Ok(file) => file,
            Err(error) => {
                errors.push(CheckError {
                    path: Some(display_path),
                    message: error.to_string(),
                });
                continue;
            }
        };
        if on_file(display_path, &file).is_break() {
            break;
        }
    }
    Ok(())
}

fn file_language(path: String, file: &TextFile, detection: lang::Detection) -> FileLanguage {
    let line_spans = lang::LineSpans::new(&file.content);
    let utf8_ranges: Vec<(usize, usize)> = detection
        .ranges
        .iter()
        .map(|span| (span.range.start, span.range.end))
        .collect();
    let raw_ranges = file.map_byte_ranges(&utf8_ranges);
    let ranges = detection
        .ranges
        .into_iter()
        .zip(raw_ranges)
        .map(|(span, (start_byte, end_byte))| {
            let start_line = line_spans.line(span.range.start);
            let end_offset = span.range.end.saturating_sub(1).max(span.range.start);
            let end_line = line_spans.line(end_offset);
            LanguageSpan {
                language: span.language,
                start_line,
                end_line,
                start_byte,
                end_byte,
            }
        })
        .collect();
    FileLanguage {
        path,
        language: detection.language,
        ranges,
    }
}

/// 指摘のパスと差分の名前で、標準入力を表す名前
const STDIN_NAME: &str = "<stdin>";

/// ファイルの引数が `-` だけなら、標準入力を校正する。`-` をほかのファイルやGitの差分の選択と並べたら理由を返す
fn reads_stdin(args: &Files, comparison: Option<Comparison<'_>>) -> Result<bool, String> {
    if !args.files.iter().any(|path| path.as_os_str() == "-") {
        return Ok(false);
    }
    if args.files.len() > 1 {
        return Err("標準入力を表す `-` は、ほかのファイルと一緒に指定できない".into());
    }
    if let Some(comparison) = comparison {
        let option = if matches!(comparison, Comparison::Staged) {
            "--staged"
        } else {
            "--diff"
        };
        return Err(format!("標準入力を表す `-` に {option} は指定できない"));
    }
    Ok(true)
}

/// 標準入力を最後まで読み、読んだバイト列と、文字コードを判定した内容を返す。
/// `example` は、Windowsの端末の入力を判別できないときに案内する実行例の、`--encoding` より前のサブコマンドと引数
fn read_stdin(encoding: InputEncoding, example: &str) -> std::io::Result<(Vec<u8>, TextFile)> {
    let mut bytes = Vec::new();
    let stdin = std::io::stdin();
    // Windowsの端末は `Stdin` で読む。コンソールの入力は、`Stdin` が文字をUTF-8へ変換して渡すので、
    // コードページで表せない文字も失われない。Cygwinの疑似端末のパイプは、バイト列がそのまま届く
    let windows_terminal = cfg!(windows) && stdin.is_terminal();
    if windows_terminal {
        stdin.lock().read_to_end(&mut bytes)?;
    } else {
        duplicate(&stdin)?.read_to_end(&mut bytes)?;
    }
    if windows_terminal
        && matches!(encoding, InputEncoding::ShiftJis)
        && is_converted_console_input(&bytes)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "Windowsの端末から届いた入力が、コンソールの変換したUTF-8か、Shift_JISのバイト列かを判別できない。Shift_JISの本文は、ファイルに置いてファイル名を渡す (例: jafix {example} --encoding shift-jis notes.txt)。コンソールから直接入力するときは --encoding を外す"
            ),
        ));
    }
    let file = TextFile::decode(bytes.clone(), encoding)?;
    Ok((bytes, file))
}

/// Windowsの端末から届いた入力が、コンソールがUTF-8へ変換したものでありうるか。
/// コンソールと疑似端末のパイプは標準ライブラリでは見分けられないので、内容で判定する。
/// 半角カナだけの並びのように、Shift_JISのバイト列がUTF-8としても読めることがあるので、当てはまる入力は判別できないものとして拒む
fn is_converted_console_input(bytes: &[u8]) -> bool {
    !bytes.is_ascii() && std::str::from_utf8(bytes).is_ok()
}

/// 標準入力か標準出力のハンドルを複製した `File`。`std::io::Stdin` は読めないハンドルを入力の終わりとして、
/// `std::io::Stdout` は書けないハンドルへの書き込みを成功として扱うので、失敗を受け取るには複製を読み書きする
#[cfg(unix)]
fn duplicate(stream: &impl std::os::fd::AsFd) -> std::io::Result<fs::File> {
    Ok(fs::File::from(stream.as_fd().try_clone_to_owned()?))
}

#[cfg(windows)]
fn duplicate(stream: &impl std::os::windows::io::AsHandle) -> std::io::Result<fs::File> {
    Ok(fs::File::from(stream.as_handle().try_clone_to_owned()?))
}

/// 標準出力へ書く先。書けなければ、書き込みが失敗を返す。
/// Windowsの端末だけは `Stdout` を使う。コンソールは、文字として書く `Stdout` でないと日本語を表示できない
fn stdout_writer() -> std::io::Result<Box<dyn Write>> {
    let stdout = std::io::stdout();
    if cfg!(windows) && stdout.is_terminal() {
        return Ok(Box::new(stdout));
    }
    Ok(Box::new(duplicate(&stdout)?))
}

/// 標準出力に、1回の書き込みで書く
fn write_stdout(bytes: &[u8]) -> std::io::Result<()> {
    let mut stdout = stdout_writer()?;
    stdout.write_all(bytes)?;
    stdout.flush()
}

/// 標準入力の本文に使う設定。ファイルが無いので、カレントディレクトリからプロジェクト設定を探す
fn current_dir_config(configs: &mut Configs) -> Result<&Config, String> {
    // `for_directory` は渡されたパスの親をそのままたどるので、相対パスの `.` を先に絶対パスへ直す
    let dir = Path::new(".")
        .canonicalize()
        .map_err(|error| format!(".: {error}"))?;
    configs.for_directory(&dir)
}

fn select_files(args: &Files, comparison: Option<Comparison<'_>>) -> Result<Selection, String> {
    if let Some(comparison) = comparison {
        return git_diff::select(&args.files, comparison);
    }
    Ok(Selection {
        root: PathBuf::new(),
        files: args
            .files
            .iter()
            .map(|path| FileTarget {
                path: path.clone(),
                lines: TargetLines::All,
                blob: None,
            })
            .collect(),
    })
}

#[derive(Serialize, JsonSchema)]
struct CheckOutput {
    schema_version: u8,
    checked_files: usize,
    findings: Vec<FileDiagnostic>,
    errors: Vec<CheckError>,
    /// ベースラインとの比較に成功したときの件数
    #[serde(skip_serializing_if = "Option::is_none")]
    baseline: Option<baseline::Summary>,
}

#[derive(Serialize, JsonSchema)]
struct FileDiagnostic {
    path: String,
    #[serde(flatten)]
    diagnostic: Diagnostic,
}

#[derive(Serialize, JsonSchema)]
struct CheckError {
    path: Option<String>,
    message: String,
}

/// 箇所が1件以上あればexit 1、引数・読み書き・設定の失敗があればexit 2
fn run_check(args: &CheckArgs) -> ExitCode {
    let mut output = CheckOutput {
        schema_version: 2,
        checked_files: 0,
        findings: Vec::new(),
        errors: Vec::new(),
        baseline: None,
    };
    if let Err(message) = check_files(args, &mut output) {
        output.errors.push(CheckError {
            path: None,
            message,
        });
    }
    if args.write_baseline.is_some() && output.errors.is_empty() {
        return ExitCode::SUCCESS;
    }
    match args.output_format {
        OutputFormat::Text => {
            // 指摘は1件ずつ、1回の書き込みで書く。並行して同じパイプへ書くほかのプロセスの出力が、行の途中に挟まらない
            let mut written = stdout_writer();
            let mut line = String::new();
            for FileDiagnostic {
                path,
                diagnostic: d,
            } in &output.findings
            {
                let Ok(stdout) = &mut written else { break };
                line.clear();
                write_location_line(&mut line, path, (d.line, d.column), &d.message, &d.rule_ids);
                line.push('\n');
                if let Err(error) = stdout.write_all(line.as_bytes()) {
                    written = Err(error);
                }
            }
            let written = match written {
                // `| head` のように読み手が先に閉じたときは、何も出さずに、指摘の有無で終了コードを決める
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
                written => written.and_then(|mut stdout| stdout.flush()),
            };
            for error in &output.errors {
                if let Some(path) = &error.path {
                    eprintln!("jafix: {path}: {}", error.message);
                } else {
                    eprintln!("jafix: {}", error.message);
                }
            }
            if let Some(summary) = &output.baseline {
                eprintln!(
                    "ベースライン: 新規 {}件、解消 {}件、継続 {}件",
                    summary.new, summary.resolved, summary.continuing
                );
            }
            // 指摘を書き込めなかったことを、呼び出し元が終了コードで見分けられるようにする
            if let Err(error) = written {
                eprintln!("jafix: {error}");
                return ExitCode::from(2);
            }
        }
        OutputFormat::Json => {
            let code = print_json(&output);
            if code != ExitCode::SUCCESS {
                return code;
            }
        }
    }
    match (output.errors.is_empty(), output.findings.is_empty()) {
        (false, _) => ExitCode::from(2),
        (true, false) => ExitCode::from(1),
        (true, true) => ExitCode::SUCCESS,
    }
}

fn check_files(args: &CheckArgs, output: &mut CheckOutput) -> Result<(), String> {
    let comparison = match &args.diff {
        Some(Some(range)) => Some(Comparison::Commits(range)),
        Some(None) => Some(Comparison::Worktree),
        None => args.staged.then_some(Comparison::Staged),
    };
    if args.files.files.is_empty() && comparison.is_none() {
        return Err("チェックするファイル、--diff、または --staged を指定してください".into());
    }
    if reads_stdin(&args.files, comparison)? {
        if args.baseline.is_some() || args.write_baseline.is_some() {
            return Err(
                "ベースラインには標準入力を使えない。校正するファイルを指定してください".into(),
            );
        }
        return check_stdin(&args.files, output);
    }
    let mut baseline = match (&args.baseline, &args.write_baseline) {
        (Some(path), _) => Some(Baseline::read(path)?),
        (None, Some(path)) => Some(Baseline::record(path, &args.files.files)?),
        (None, None) => None,
    };
    let selection = select_files(&args.files, comparison)?;
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut configs = Configs::load()?;
    for target in &selection.files {
        let path = selection.root.join(&target.path);
        let display_path = display_path(&target.path, &cwd);
        let reads_blob = target.blob.is_some();
        let config = if reads_blob {
            configs.for_git_path(&path)
        } else {
            configs.for_path(&path)
        };
        let config = match config {
            Ok(config) => config,
            Err(message) => {
                output.errors.push(CheckError {
                    path: None,
                    message,
                });
                continue;
            }
        };
        let excluded = if reads_blob {
            config.is_git_path_excluded(&path)
        } else {
            config.is_excluded(&path)
        };
        if excluded {
            continue;
        }
        let baseline_path = if let Some(baseline) = &mut baseline {
            match baseline.select(&path) {
                Ok(Some(name)) => Some(name),
                Ok(None) => continue,
                Err(message) => {
                    output.errors.push(CheckError {
                        path: Some(display_path),
                        message,
                    });
                    continue;
                }
            }
        } else {
            None
        };
        let file = match &target.blob {
            Some(blob) => git_diff::read_blob(blob).and_then(|bytes| {
                TextFile::decode(bytes, args.files.encoding).map_err(|error| error.to_string())
            }),
            None => TextFile::read(&path, args.files.encoding).map_err(|error| error.to_string()),
        };
        let file = match file {
            Ok(file) => file,
            Err(message) => {
                output.errors.push(CheckError {
                    path: Some(display_path),
                    message,
                });
                continue;
            }
        };
        let report_excluded = if reads_blob {
            config.is_git_report_excluded(&path)
        } else {
            config.is_report_excluded(&path)
        };
        let file_baseline = baseline
            .as_mut()
            .zip(baseline_path)
            .map(|(baseline, name)| baseline.file(name, &file.content));
        let findings = if let Some(language) = source::Language::from_path(&path) {
            let render = config
                .builtin()
                .prh
                .as_ref()
                .is_some_and(rules::builtin::Prh::matches_nouns);
            let document = source::parse(&file.content, language, args.files.all_languages, render);
            let mut findings = diagnostics::check_document(
                &file.content,
                &document,
                config,
                &target.lines,
                None,
                report_excluded,
                file_baseline,
            );
            for finding in &mut findings {
                finding.fixable = false;
            }
            findings
        } else {
            let Some(lines) =
                lines_to_proofread(&file.content, &target.lines, args.files.all_languages)
            else {
                continue;
            };
            let links = Links {
                file: &path,
                urls: if report_excluded {
                    None
                } else {
                    config.url_checker()
                },
            };
            diagnostics::check(
                &file.content,
                config,
                &lines,
                Some(&links),
                report_excluded,
                file_baseline,
            )
        };
        output.checked_files += 1;
        output
            .findings
            .extend(findings.into_iter().map(|diagnostic| FileDiagnostic {
                path: display_path.clone(),
                diagnostic,
            }));
    }
    if output.errors.is_empty()
        && let Some(baseline) = baseline
    {
        output.baseline = baseline.finish()?;
    }
    Ok(())
}

/// ファイルを入力とする `exclude`・`report-exclude` と、リンク先を調べる `no-dead-link` は当てない
fn check_stdin(args: &Files, output: &mut CheckOutput) -> Result<(), String> {
    let mut configs = Configs::load()?;
    let config = current_dir_config(&mut configs)?;
    let file = match read_stdin(args.encoding, "check") {
        Ok((_, file)) => file,
        Err(error) => {
            output.errors.push(CheckError {
                path: Some(STDIN_NAME.into()),
                message: error.to_string(),
            });
            return Ok(());
        }
    };
    let all = TargetLines::All;
    let Some(lines) = lines_to_proofread(&file.content, &all, args.all_languages) else {
        return Ok(());
    };
    let findings = diagnostics::check(&file.content, config, &lines, None, false, None);
    output.checked_files = 1;
    output
        .findings
        .extend(findings.into_iter().map(|diagnostic| FileDiagnostic {
            path: STDIN_NAME.into(),
            diagnostic,
        }));
    Ok(())
}

fn display_path(path: &Path, cwd: &Path) -> String {
    if !path.is_absolute() || cwd.as_os_str().is_empty() {
        return path.display().to_string();
    }
    if let Ok(relative) = path.strip_prefix(cwd)
        && !relative.components().any(|c| c == Component::ParentDir)
    {
        return relative.display().to_string();
    }
    // macOSでは引数の /var と作業ディレクトリの /private/var が同じ場所を指すことがある。
    if let (Ok(file), Ok(dir)) = (path.canonicalize(), cwd.canonicalize())
        && let Ok(relative) = file.strip_prefix(dir)
    {
        return relative.display().to_string();
    }
    path.display().to_string()
}

/// `check` とhookが箇所と指摘を出す `<path>:<line>:<column>: [<rule-id>, <rule-id>] <message>` の行
fn write_location_line(
    out: &mut String,
    path: &str,
    (line, column): (usize, usize),
    message: &str,
    rules: &[&str],
) {
    let _ = write!(
        out,
        "{path}:{line}:{column}: [{}] {message}",
        rules.join(", ")
    );
}

/// 読み書きや設定の失敗があればexit 2
fn run_fix(args: &FixArgs) -> ExitCode {
    let comparison = match &args.diff {
        Some(Some(base)) => Some(Comparison::FromCommit(base)),
        Some(None) => Some(Comparison::Worktree),
        None => None,
    };
    match reads_stdin(&args.files, comparison) {
        Ok(false) => {}
        Ok(true) => {
            return match fix_stdin(args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("jafix: {error}");
                    ExitCode::from(2)
                }
            };
        }
        Err(error) => {
            eprintln!("jafix: {error}");
            return ExitCode::from(2);
        }
    }
    let selection = match select_files(&args.files, comparison) {
        Ok(selection) => selection,
        Err(error) => {
            eprintln!("jafix: {error}");
            return ExitCode::from(2);
        }
    };
    let mut configs = match Configs::load() {
        Ok(configs) => configs,
        Err(e) => {
            eprintln!("jafix: {e}");
            return ExitCode::from(2);
        }
    };
    let mut failed = false;
    let mut changed = 0;
    let mut unchanged = 0;
    let mut stdout = std::io::stdout().lock();
    for target in &selection.files {
        let path = selection.root.join(&target.path);
        if source::Language::from_path(&path).is_some() {
            continue;
        }
        let config = match configs.for_path(&path) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("jafix: {e}");
                failed = true;
                continue;
            }
        };
        if config.is_excluded(&path) {
            continue;
        }
        let started = args.timing.then(Instant::now);
        let file = match TextFile::read(&path, args.files.encoding) {
            Ok(file) => file,
            Err(e) => {
                eprintln!("jafix: {}: {e}", target.path.display());
                failed = true;
                continue;
            }
        };
        let Some(lines) =
            lines_to_proofread(&file.content, &target.lines, args.files.all_languages)
        else {
            continue;
        };
        let (fixed, original) = match fix_file(&path, file, &lines, config, args.dry_run) {
            Ok(fixed) => fixed,
            Err(e) => {
                eprintln!("jafix: {}: {e}", target.path.display());
                failed = true;
                continue;
            }
        };
        if let Some(started) = started {
            failed |= print_elapsed(target.path.display(), started).is_err();
        }
        let Some(original) = original else {
            unchanged += 1;
            continue;
        };
        changed += 1;
        if args.show_diff {
            let name = target.path.display().to_string();
            let diff = TextDiff::from_lines(original.as_str(), fixed.content.as_str());
            let _ = diff
                .unified_diff()
                .header(&name, &name)
                .to_writer(&mut stdout);
        } else if args.list {
            let _ = writeln!(stdout, "{}", target.path.display());
        }
    }
    if args.summary {
        failed |= print_summary(args.dry_run, changed, unchanged).is_err();
    }
    if failed {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

/// 処理にかかった時間を標準エラーに書く。利用者が求めた出力なので、書けなければ失敗を返す
fn print_elapsed(name: impl std::fmt::Display, started: Instant) -> std::io::Result<()> {
    writeln!(
        std::io::stderr(),
        "{name}: {:.3} s",
        started.elapsed().as_secs_f64()
    )
}

/// 修正したファイル数を標準エラーに書く。利用者が求めた出力なので、書けなければ失敗を返す
fn print_summary(dry_run: bool, changed: usize, unchanged: usize) -> std::io::Result<()> {
    let label = if dry_run { "修正予定" } else { "修正" };
    writeln!(
        std::io::stderr(),
        "{label}: {changed}ファイル、変更なし: {unchanged}ファイル"
    )
}

/// 修正後の本文を標準出力に書く。`--dry-run` なら本文を書かず、`--show-diff` も付けば差分だけを書く。
/// 標準出力に書くものを本文か差分のどちらか1つに保つため、`--list` と、`--dry-run` の無い `--show-diff` は拒む
fn fix_stdin(args: &FixArgs) -> Result<(), String> {
    if args.list {
        return Err("標準入力を表す `-` に --list は指定できない".into());
    }
    if args.show_diff && !args.dry_run {
        return Err(
            "標準入力を表す `-` に --show-diff を指定するときは、--dry-run も指定する".into(),
        );
    }
    let mut configs = Configs::load()?;
    let config = current_dir_config(&mut configs)?;
    // ファイルを渡したときの「読み込みから保存まで」に合わせて、読み始める前から書き終えた後までを計る
    let started = args.timing.then(Instant::now);
    // 案内に従ってファイルを上書きしないよう、ファイルを書き換えずに差分を表示する例を示す
    let (bytes, file) = read_stdin(args.files.encoding, "fix --dry-run --show-diff")
        .map_err(|error| format!("{STDIN_NAME}: {error}"))?;
    let all = TargetLines::All;
    let lines = lines_to_proofread(&file.content, &all, args.files.all_languages);
    // 入力ごと飛ばしたときは、読んだ本文をそのまま書く。ファイルと同じく、時間を表示せず、要約の数に入れない
    let fixed = match &lines {
        Some(lines) => fix_content(&file.content, lines, config).content,
        None => file.content.clone(),
    };
    let changed = fixed != file.content;
    let to_terminal = std::io::stdout().is_terminal();
    // パイプやファイルへは入力と同じ文字コードで書くので、その文字コードで表せない修正結果は `--dry-run` でも失敗にする。
    // 端末には文字として書く。Shift_JISのバイト列は、UTF-8の端末では読めず、Windowsのコンソールでは書き込みが拒まれる
    let encoded = if changed && !to_terminal {
        Some(
            file.encode(&fixed)
                .map_err(|error| format!("{STDIN_NAME}: {error}"))?,
        )
    } else {
        None
    };
    let written = if args.dry_run {
        if args.show_diff && changed {
            let diff = TextDiff::from_lines(file.content.as_str(), fixed.as_str())
                .unified_diff()
                .header(STDIN_NAME, STDIN_NAME)
                .to_string();
            write_stdout(diff.as_bytes())
        } else {
            Ok(())
        }
    } else if to_terminal {
        write_stdout(fixed.as_bytes())
    } else {
        // `--encoding shift-jis` で読んだ入力には符号化し直すと元と違うバイト列になるものがあるので、変わっていなければ読んだバイト列を書く
        write_stdout(encoded.as_deref().unwrap_or(&bytes))
    };
    match written {
        // `| head` のように読み手が先に閉じたときは、フィルターとして正常なので何も出さずに終える。
        // 全文を書き込めていないので、時間も修正した件数も表示しない
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
        Err(error) => return Err(error.to_string()),
        Ok(()) => {}
    }
    let skipped = lines.is_none();
    if let Some(started) = started.filter(|_| !skipped) {
        print_elapsed(STDIN_NAME, started).map_err(|error| error.to_string())?;
    }
    if args.summary {
        print_summary(
            args.dry_run,
            usize::from(changed),
            usize::from(!skipped && !changed),
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn run_hook(agent: Agent, all_languages: bool, exclude_dir: Option<&std::ffi::OsStr>) -> ExitCode {
    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("jafix: 標準入力を読めない: {e}");
        return ExitCode::FAILURE;
    }
    let mut configs = match Configs::load() {
        Ok(configs) => configs,
        Err(e) => {
            eprintln!("jafix: {e}");
            return ExitCode::FAILURE;
        }
    };
    let is_excluded = |path: &Path| {
        if let Some(name) = exclude_dir {
            let under_dir = |path: &Path| {
                path.ancestors()
                    .skip(1)
                    .any(|dir| dir.file_name() == Some(name))
            };
            if under_dir(path) || path.canonicalize().is_ok_and(|real| under_dir(&real)) {
                return Ok(true);
            }
        }
        configs
            .for_path(path)
            .map(|config| config.is_excluded(path))
    };
    let mut antigravity_result = None;
    let targets = match agent {
        Agent::Claude => hook::claude::targets(&input, is_excluded),
        Agent::Codex => hook::codex::targets(&input, is_excluded),
        Agent::Opencode => hook::opencode::targets(&input, is_excluded),
        Agent::Antigravity => match hook::antigravity::targets(&input, is_excluded) {
            Ok((targets, result)) => {
                antigravity_result = result;
                targets
            }
            Err(e) => {
                eprintln!("jafix: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    let mut errors: Vec<String> = targets
        .errors
        .iter()
        .map(|error| format!("jafix: {error}"))
        .collect();
    let mut reports = Vec::new();
    for target in &targets.files {
        let config = match configs.for_path(&target.path) {
            Ok(config) => config,
            Err(e) => {
                errors.push(format!("jafix: {e}"));
                continue;
            }
        };
        let file = match TextFile::read(&target.path, InputEncoding::Utf8) {
            Ok(file) => file,
            Err(e) => {
                errors.push(format!("jafix: {}: {e}", target.path.display()));
                continue;
            }
        };
        let Some(lines) = lines_to_proofread(&file.content, &target.lines, all_languages) else {
            continue;
        };
        let (fixed, _) = match fix_file(&target.path, file, &lines, config, false) {
            Ok(fixed) => fixed,
            Err(e) => {
                errors.push(format!("jafix: {}: {e}", target.path.display()));
                continue;
            }
        };
        if config.is_report_excluded(&target.path) {
            continue;
        }
        // 修正ルールは改行を足し引きしないので、対象行は直した後の内容でも同じ行番号である
        let index = LineIndex::new(&fixed.content);
        let reports_in_file = rules::report(
            &fixed.content,
            &fixed.document,
            config.builtin(),
            &lines,
            (&fixed.fixes, None),
            &fixed.ignored,
            Some(&Links {
                file: &target.path,
                urls: None,
            }),
        );
        let mut reports_in_file = rules::merge_reports(reports_in_file, &fixed.document);
        reports_in_file.sort_by_key(|report| report.range.start);
        let display_path = display_path(&target.path, &targets.cwd);
        for report in reports_in_file {
            let (line, column) = index.line_col(report.range.start);
            if !lines.contains(line) {
                continue;
            }
            let mut message = String::new();
            write_location_line(
                &mut message,
                &display_path,
                (line, column),
                &report.message,
                &report.rules,
            );
            reports.push(message);
        }
    }
    if matches!(agent, Agent::Antigravity) && errors.is_empty() {
        return match antigravity_result {
            None => print_json(&serde_json::json!({"decision": "allow"})),
            Some(_) if reports.is_empty() => print_json(&serde_json::json!({})),
            Some(result) => print_json(&serde_json::json!({
                "overwriteResult": format!("{result}\n{}", reports.join("\n"))
            })),
        };
    }
    if reports.is_empty() {
        for error in &errors {
            eprintln!("{error}");
        }
        return if errors.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    // PostToolUseのexit 2の標準エラーはagentへ届く。Codexでは元のtoolの出力がこの文面に置き換わるので、
    // 編集が適用済みであることを先に伝える
    eprintln!(
        "jafix: 今回変えた行に指摘がある。編集は適用済み。指摘を直すか、誤検知なら直さずに進めてよい"
    );
    for line in reports.iter().chain(&errors) {
        eprintln!("{line}");
    }
    ExitCode::from(2)
}

/// `lines` のうち直して指摘する行。既定では、修正前の本文 `src` の言語を判定し、
/// `lines` から日本語以外のブロックの行を外す。文書全体が日本語以外なら、入力ごと飛ばすので `None` を返す
fn lines_to_proofread<'a>(
    src: &str,
    lines: &'a TargetLines,
    all_languages: bool,
) -> Option<Cow<'a, TargetLines>> {
    if all_languages {
        return Some(Cow::Borrowed(lines));
    }
    let detection = lang::detect(src, &prose::parse(src));
    if detection.language == lang::Language::Other {
        return None;
    }
    let index = LineIndex::new(src);
    let mut kept = match lines {
        TargetLines::Lines(lines) => lines.clone(),
        TargetLines::All => (1..=index.line(src.len())).collect(),
    };
    for block in detection
        .blocks
        .iter()
        .filter(|block| block.language == lang::Language::Other)
    {
        let last = block.range.end.saturating_sub(1).max(block.range.start);
        for line in index.line(block.range.start)..=index.line(last) {
            kept.remove(&line);
        }
    }
    Some(Cow::Owned(TargetLines::Lines(kept)))
}

/// `document`・`fixes`・`ignored` は修正後の `content` のものである
struct Fixed {
    content: String,
    document: prose::Document,
    fixes: Vec<rules::FixRuleFinding>,
    ignored: Ignored,
}

/// `file` は `path` から読んだ内容である
fn fix_file(
    path: &Path,
    file: TextFile,
    lines: &TargetLines,
    config: &Config,
    dry_run: bool,
) -> std::io::Result<(Fixed, Option<String>)> {
    let fixed = fix_content(&file.content, lines, config);
    if fixed.content == file.content {
        return Ok((fixed, None));
    }
    let encoded = file.encode(&fixed.content)?;
    if !dry_run {
        fs::write(path, encoded)?;
    }
    Ok((fixed, Some(file.content)))
}

/// 利用者の置き換えを1回当て、組み込みの修正ルールは内容が変わらなくなるまで繰り返し当てる。
/// filterの外す範囲はその時点の内容から求め直す。
fn fix_content(src: &str, lines: &TargetLines, config: &Config) -> Fixed {
    let builtin = config.builtin();
    let filters = config.filters();
    let render = builtin
        .prh
        .as_ref()
        .is_some_and(rules::builtin::Prh::matches_nouns);
    let document = prose::parse_with_rendered(src, render);
    let ignored = Ignored::new(src, &document, filters);
    let replacements: Vec<_> = rules::user_replacements(src, &document, builtin, lines, &ignored)
        .into_iter()
        .filter(|replacement| replacement.unfixable(src).is_none())
        .map(|replacement| replacement.finding)
        .collect();
    let mut fixed = apply::apply(src, &replacements, lines).into_owned();
    // 利用者の置き換えと組み込みの修正ルールは改行を足し引きしないので、対象行は直した後の内容でも同じ行番号である
    let (mut document, mut ignored) = if fixed == src {
        (document, ignored)
    } else {
        let document = prose::parse_with_rendered(&fixed, render);
        let ignored = Ignored::new(&fixed, &document, filters);
        (document, ignored)
    };
    // ある修正ルールの結果に別の修正ルールが当たることがある (全角英字を半角にした後の `日本語 Rust` の空白)。
    // 組み込みの修正ルールは文字を消すか字種を一方向に変え、太字の修正は直した組を太字にして同じ組に二度は当たらず、
    // 逆向きの組は設定の不正になるので、繰り返しは止まる
    loop {
        let fixes = rules::fix_findings(&fixed, &document, builtin, lines, &ignored);
        let next = apply::apply(&fixed, rules::fixable(&fixes), lines);
        if next == fixed {
            return Fixed {
                content: fixed,
                document,
                fixes,
                ignored,
            };
        }
        let next = next.into_owned();
        document = prose::parse_with_rendered(&next, render);
        ignored = Ignored::new(&next, &document, filters);
        fixed = next;
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Cli;
    use crate::usage::GUIDES;

    #[test]
    fn input_converted_by_the_windows_console_is_told_apart_from_shift_jis() {
        // コンソールで「日本」と入力すると、`Stdin` はUTF-8で渡す
        assert!(super::is_converted_console_input("日本\r\n".as_bytes()));
        // 疑似端末から届くShift_JISの「日本」は、UTF-8としては読めない
        assert!(!super::is_converted_console_input(b"\x93\xfa\x96\x7b\r\n"));
        // ASCIIだけの入力は、どちらの文字コードで読んでも同じである
        assert!(!super::is_converted_console_input(b"abc\r\n"));
    }

    #[test]
    fn every_example_parses() {
        for example in GUIDES.iter().flat_map(|guide| guide.examples) {
            let args = example.command.split(' ');
            if let Err(error) = Cli::try_parse_from(args) {
                panic!("`{}` の引数解析に失敗した: {error}", example.command);
            }
        }
    }
}
