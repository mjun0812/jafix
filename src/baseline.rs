use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::diagnostics::Diagnostic;

const SCHEMA_VERSION: u32 = 1;

#[derive(Deserialize, Serialize)]
struct Snapshot<T> {
    schema_version: u32,
    findings: T,
}

#[derive(Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Fingerprint {
    path: String,
    rule_ids: Vec<String>,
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
    counts: BTreeMap<Fingerprint, usize>,
    continuing: usize,
}

impl<'a> Baseline<'a> {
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
            *counts.entry(finding).or_default() += 1;
        }
        Ok(Self {
            destination: None,
            counts,
            continuing: 0,
        })
    }

    pub fn record(path: &'a Path) -> Self {
        Self {
            destination: Some(path),
            counts: BTreeMap::new(),
            continuing: 0,
        }
    }

    pub fn filter(
        &mut self,
        path: &Path,
        src: &str,
        findings: &mut Vec<Diagnostic>,
    ) -> Result<(), String> {
        if findings.is_empty() {
            return Ok(());
        }
        let path: PathBuf = path
            .strip_prefix(".")
            .unwrap_or(path)
            .components()
            .collect();
        let name = path.to_str().ok_or_else(|| {
            format!(
                "{}: ベースラインに使うパスはUTF-8で指定する",
                path.display()
            )
        })?;
        let name = name.replace(std::path::MAIN_SEPARATOR, "/");
        // 指摘は位置順に並ぶ。指摘が始まる行まで進め、同じ行の次の指摘にも原文を使う。
        let mut lines = src.split('\n');
        let mut line = 0;
        let mut context = "";
        findings.retain(|finding| {
            if finding.line != line {
                let text = lines.nth(finding.line - line - 1).unwrap();
                context = text.strip_suffix('\r').unwrap_or(text);
                line = finding.line;
            }
            let mut hash = Sha256::new();
            // 原文の行にLFは無いので、LFで文面との境界を示せる。
            hash.update(context);
            hash.update(b"\n");
            hash.update(finding.message.as_bytes());
            let mut context_hash = String::with_capacity(64);
            for byte in hash.finalize() {
                let _ = write!(context_hash, "{byte:02x}");
            }
            let key = Fingerprint {
                path: name.clone(),
                rule_ids: finding.rule_ids.iter().map(|id| (*id).into()).collect(),
                context_hash,
            };
            if self.destination.is_some() {
                *self.counts.entry(key).or_default() += 1;
                return false;
            }
            if let Some(remaining) = self.counts.get_mut(&key)
                && *remaining > 0
            {
                *remaining -= 1;
                self.continuing += 1;
                return false;
            }
            true
        });
        Ok(())
    }

    pub fn finish(self, new: usize) -> Result<Option<Summary>, String> {
        let Some(path) = self.destination else {
            return Ok(Some(Summary {
                new,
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
