//! The launcher owns filesystem access. Only decoded text crosses into retrieval.
use rustix::fs::{CWD, Mode, OFlags, ResolveFlags, openat2};
use sillage_retrieval::{Evidence, Index};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

const MAX_FILE: u64 = 1 << 20;
const MAX_TOTAL: usize = 32 << 20;
const MAX_FILES: usize = 10_000;
const MAX_LINES: usize = 300_000;

#[derive(Clone, Debug)]
pub struct Source {
    pub path: PathBuf,
    pub paused: bool,
}

#[derive(Clone, Debug)]
pub struct Match {
    pub path: PathBuf,
    pub evidence: Evidence,
    revision: Revision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Revision {
    device: u64,
    inode: u64,
    digest: blake3::Hash,
}

fn read(path: &Path) -> io::Result<(String, Revision)> {
    let fd = openat2(
        CWD,
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
        ResolveFlags::NO_SYMLINKS,
    )?;
    let file = File::from(fd);
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > MAX_FILE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut text = String::new();
    file.take(MAX_FILE + 1).read_to_string(&mut text)?;
    if text.len() as u64 > MAX_FILE || text.contains('\0') {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let revision = Revision {
        device: meta.dev(),
        inode: meta.ino(),
        digest: blake3::hash(text.as_bytes()),
    };
    Ok((text, revision))
}

impl Match {
    pub fn current(&self) -> bool {
        read(&self.path).is_ok_and(|(_, rev)| rev == self.revision)
    }

    pub fn copy_text(&self) -> String {
        match &self.evidence {
            Evidence::Title => self.path.display().to_string(),
            Evidence::Passage { text, .. } => text.clone(),
        }
    }
}

fn visible(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }
    let name = entry.file_name().to_string_lossy();
    !name.starts_with('.')
        && !(entry.file_type().is_dir()
            && matches!(name.as_ref(), "node_modules" | "target" | "vendor" | "dist"))
}

fn supported(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "md" | "mdx"
            | "txt"
            | "rst"
            | "org"
            | "csv"
            | "tsv"
            | "rs"
            | "go"
            | "java"
            | "py"
            | "c"
            | "cpp"
            | "h"
            | "js"
            | "ts"
            | "tsx"
            | "jsx"
            | "toml"
            | "json"
            | "yaml"
            | "yml"
    )
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Report {
    pub files: usize,
    pub skipped: usize,
    pub limited: bool,
}

pub struct Collection {
    index: Index,
    records: Vec<(PathBuf, Revision)>,
    pub report: Report,
}

impl Collection {
    pub fn scan(
        sources: &[Source],
        cancelled: impl Fn() -> bool,
    ) -> Result<Option<Self>, sillage_retrieval::Error> {
        let mut index = Index::new()?;
        let mut records = vec![];
        let mut seen = HashSet::new();
        let mut report = Report::default();
        let (mut bytes, mut lines) = (0, 0);
        'roots: for source in sources.iter().filter(|s| !s.paused) {
            let entries = WalkDir::new(&source.path)
                .follow_root_links(false)
                .max_depth(32)
                .into_iter()
                .filter_entry(visible);
            for item in entries {
                if cancelled() {
                    return Ok(None);
                }
                let Ok(entry) = item else {
                    report.skipped += 1;
                    continue;
                };
                if !entry.file_type().is_file() || !supported(entry.path()) {
                    if entry.depth() == 0 && !entry.file_type().is_dir() {
                        report.skipped += 1;
                    }
                    continue;
                }
                let path = entry.into_path();
                if !seen.insert(path.clone()) {
                    continue;
                }
                let Ok((text, revision)) = read(&path) else {
                    report.skipped += 1;
                    continue;
                };
                bytes += text.len();
                lines += text.lines().count();
                if bytes > MAX_TOTAL || lines > MAX_LINES || records.len() >= MAX_FILES {
                    report.limited = true;
                    break 'roots;
                }
                let title = path.file_name().unwrap_or_default().to_string_lossy();
                index.put(records.len() as i64, &title, &text)?;
                records.push((path, revision));
            }
        }
        report.files = records.len();
        Ok(Some(Self {
            index,
            records,
            report,
        }))
    }

    pub fn search(&self, query: &str) -> Result<Vec<Match>, sillage_retrieval::Error> {
        let mut matches = Vec::new();
        for hit in self.index.search(query, 12)? {
            let (path, revision) = &self.records[hit.id as usize];
            let item = Match {
                path: path.clone(),
                revision: *revision,
                evidence: hit.evidence,
            };
            if item.current() {
                matches.push(item);
            }
            if matches.len() == 6 {
                break;
            }
        }
        Ok(matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    fn source(path: &Path) -> Source {
        Source {
            path: path.into(),
            paused: false,
        }
    }

    #[test]
    fn only_selected_sources_and_current_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("notes.md");
        fs::write(&file, "apple\npear").unwrap();
        fs::write(dir.path().join("other.txt"), "sibling").unwrap();
        let catalog = Collection::scan(&[source(&file)], || false)
            .unwrap()
            .unwrap();
        assert!(catalog.search("sibling").unwrap().is_empty());
        let hit = catalog.search("pear").unwrap().pop().unwrap();
        assert_eq!(hit.copy_text(), "pear");
        fs::write(&file, "new\npear").unwrap();
        assert!(!hit.current());
        assert!(catalog.search("pear").unwrap().is_empty());
        fs::remove_file(&file).unwrap();
        assert!(!hit.current());
    }

    #[test]
    fn overlapping_sources_are_deduplicated_and_symlinks_are_excluded() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("visible.txt");
        fs::write(&file, "apple").unwrap();
        fs::write(dir.path().join(".private.md"), "secret").unwrap();
        symlink(&file, dir.path().join("link.txt")).unwrap();
        fs::write(dir.path().join("binary.txt"), b"a\0b").unwrap();
        let catalog = Collection::scan(&[source(dir.path()), source(&file)], || false)
            .unwrap()
            .unwrap();
        assert_eq!(catalog.report.files, 1);
        assert!(catalog.search("secret").unwrap().is_empty());
        let hit = catalog.search("apple").unwrap().pop().unwrap();
        fs::rename(&file, dir.path().join("moved.txt")).unwrap();
        symlink(dir.path().join("moved.txt"), &file).unwrap();
        assert!(!hit.current());
    }

    #[test]
    fn pause_and_cancel_prevent_publication() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("notes.md"), "answer").unwrap();
        let mut root = source(dir.path());
        assert!(
            Collection::scan(&[root.clone()], || true)
                .unwrap()
                .is_none()
        );
        root.paused = true;
        assert_eq!(
            Collection::scan(&[root], || false)
                .unwrap()
                .unwrap()
                .report
                .files,
            0
        );
    }
}
