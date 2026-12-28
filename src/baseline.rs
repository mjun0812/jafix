use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use file_id::{FileId, get_file_id};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::apply::LineIndex;

const SCHEMA_VERSION: u32 = 1;

#[derive(Deserialize, Serialize)]
struct Snapshot<T> {
    schema_version: u32,
    findings: T,
}

#[derive(Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Fingerprint {
    path: String,
    rule_id: String,
    context_hash: String,
}

#[derive(JsonSchema, Serialize)]
pub struct Summary {
    pub new: usize,
    pub resolved: usize,
    pub continuing: usize,
}

pub struct Baseline<'a> {
    destination: Option<&'a Path>,
    root: PathBuf,
    files: HashSet<FileId>,
    counts: BTreeMap<Fingerprint, usize>,
    new: usize,
    continuing: usize,
}

impl<'a> Baseline<'a> {
    fn new(
        destination: Option<&'a Path>,
        counts: BTreeMap<Fingerprint, usize>,
    ) -> Result<Self, String> {
        Ok(Self {
            destination,
            root: Path::new(".")
                .canonicalize()
                .map_err(|error| format!(".: {error}"))?,
            files: HashSet::new(),
            counts,
            new: 0,
            continuing: 0,
        })
    }

    pub fn read(path: &Path) -> Result<Self, String> {
        let snapshot: Snapshot<Vec<Fingerprint>> = File::open(path)
            .map_err(|error| error.to_string())
            .and_then(|file| {
                serde_json::from_reader(BufReader::new(file)).map_err(|error| error.to_string())
            })
            .map_err(|error| format!("ベースライン {}: {error}", path.display()))?;
        if snapshot.schema_version != SCHEMA_VERSION {
            return Err(format!(
                "ベースライン {}: 未対応の schema_version {}",
                path.display(),
                snapshot.schema_version
            ));
        }
        let mut counts = BTreeMap::new();
        for finding in snapshot.findings {
            let hash = &finding.context_hash;
            if hash.len() != 64 || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                return Err(format!(
                    "ベースライン {}: context_hash は小文字の16進数64桁で指定する",
                    path.display()
                ));
            }
            *counts.entry(finding).or_default() += 1;
        }
        Self::new(None, counts)
    }

    pub fn record(path: &'a Path, inputs: &[PathBuf]) -> Result<Self, String> {
        match get_file_id(path) {
            Ok(destination) => {
                if inputs
                    .iter()
                    .any(|input| get_file_id(input).is_ok_and(|id| id == destination))
                {
                    return Err(format!(
                        "ベースライン {}: 保存先に校正対象のファイルを指定できない",
                        path.display()
                    ));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("ベースライン {}: {error}", path.display())),
        }
        Self::new(Some(path), BTreeMap::new())
    }

    pub fn select(&mut self, path: &Path) -> Result<Option<String>, String> {
        let id = get_file_id(path).map_err(|error| error.to_string())?;
        if !self.files.insert(id) {
            return Ok(None);
        }
        let canonical = path.canonicalize().map_err(|error| error.to_string())?;
        let name = canonical.strip_prefix(&self.root).unwrap_or(&canonical);
        let name = name
            .to_str()
            .ok_or("ベースラインに使うパスはUTF-8で指定する")?;
        Ok(Some(name.replace(std::path::MAIN_SEPARATOR, "/")))
    }

    pub fn file<'b>(&'b mut self, path: String, src: &'b str) -> FileBaseline<'a, 'b> {
        FileBaseline {
            baseline: self,
            path,
            lines: LineIndex::universal(src),
        }
    }

    pub fn finish(self) -> Result<Option<Summary>, String> {
        let Some(path) = self.destination else {
            return Ok(Some(Summary {
                new: self.new,
                resolved: self.counts.values().sum(),
                continuing: self.continuing,
            }));
        };
        self.write(path)
            .map_err(|error| format!("ベースライン {}: {error}", path.display()))?;
        Ok(None)
    }

    fn write(&self, path: &Path) -> std::io::Result<()> {
        let findings: Vec<_> = self
            .counts
            .iter()
            .flat_map(|(key, &count)| std::iter::repeat_n(key, count))
            .collect();
        let directory = path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(directory)?;
        {
            let mut writer = BufWriter::new(temp.as_file_mut());
            serde_json::to_writer_pretty(
                &mut writer,
                &Snapshot {
                    schema_version: SCHEMA_VERSION,
                    findings,
                },
            )?;
            writer.write_all(b"\n")?;
            writer.flush()?;
        }
        temp.persist(path)?;
        Ok(())
    }
}

pub struct FileBaseline<'a, 'b> {
    baseline: &'b mut Baseline<'a>,
    path: String,
    lines: LineIndex<'b>,
}

impl FileBaseline<'_, '_> {
    pub fn is_new(&mut self, position: usize, rule_id: &str, message: &str) -> bool {
        let line = self.lines.line(position);
        let context = self.lines.text(line);
        let context = if line == 1 {
            context.strip_prefix('\u{feff}').unwrap_or(context)
        } else {
            context
        };
        let mut hash = Sha256::new();
        // 原文の行にLFは無いので、LFで文面との境界を示せる。
        hash.update(context);
        hash.update(b"\n");
        hash.update(message);
        let mut context_hash = String::with_capacity(64);
        for byte in hash.finalize() {
            let _ = write!(context_hash, "{byte:02x}");
        }
        let key = Fingerprint {
            path: self.path.clone(),
            rule_id: rule_id.into(),
            context_hash,
        };
        if self.baseline.destination.is_some() {
            *self.baseline.counts.entry(key).or_default() += 1;
            return false;
        }
        if let Some(remaining) = self.baseline.counts.get_mut(&key)
            && *remaining > 0
        {
            *remaining -= 1;
            self.baseline.continuing += 1;
            return false;
        }
        self.baseline.new += 1;
        true
    }
}
