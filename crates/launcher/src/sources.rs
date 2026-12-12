//! The launcher owns filesystem access. Only decoded text crosses into retrieval.
mod access;
mod preview;
pub use preview::Preview;
use sillage_retrieval::{Evidence, Index};
use std::collections::HashSet;

use std::io::{self, Read};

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
    pub lines: Vec<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Revision {
    device: u64,
    inode: u64,
    digest: blake3::Hash,
}

fn media(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "pdf" | "png" | "jpg" | "jpeg"
            )
        })
}

fn read(path: &Path) -> io::Result<(Vec<u8>, Revision)> {
    let (file, device, inode) = access::open(path)?;
    let limit = if media(path) { 8 << 20 } else { MAX_FILE };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let revision = Revision {
        device,
        inode,
        digest: blake3::hash(&bytes),
    };
    Ok((bytes, revision))
}

impl Match {
    pub fn verified(&self) -> Option<Vec<u8>> {
        let (bytes, revision) = read(&self.path).ok()?;
        (revision == self.revision).then_some(bytes)
    }

    pub fn current(&self) -> bool {
        self.verified().is_some()
    }

    pub fn passage<'a>(&self, bytes: &'a [u8], line: i64) -> Option<&'a str> {
        if !self.lines.contains(&line) {
            return None;
        }
        std::str::from_utf8(bytes)
            .ok()?
            .lines()
            .nth(line as usize - 1)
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

#[derive(Default, Debug, Clone, Copy, serde::Serialize)]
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
                // Media is opt-in per file. Folder scans only inspect supported text.
                let binary = entry.depth() == 0 && media(entry.path());
                if !entry.file_type().is_file() || !(binary || supported(entry.path())) {
                    if entry.depth() == 0 && !entry.file_type().is_dir() {
                        report.skipped += 1;
                    }
                    continue;
                }
                let path = entry.into_path();
                if !seen.insert(path.clone()) {
                    continue;
                }
                let Ok((data, revision)) = read(&path) else {
                    report.skipped += 1;
                    continue;
                };
                let text = if binary {
                    ""
                } else if let Ok(text) = std::str::from_utf8(&data)
                    && !data.contains(&0)
                {
                    text
                } else {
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
                index.put(records.len() as i64, &title, text)?;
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
            let mut lines = vec![];
            if let Evidence::Passage { line, .. } = &hit.evidence {
                lines = self.index.matching_lines(hit.id, query, 128)?;
                if !lines.contains(line) {
                    lines.push(*line);
                }
            }
            let item = Match {
                lines,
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
    use std::fs;

    fn source(path: &Path) -> Source {
        Source {
            path: path.into(),
            paused: false,
        }
    }

    #[test]
    fn only_selected_sources_and_current_evidence() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let file = dir.join("notes.md");
        fs::write(&file, "apple\npear").unwrap();
        fs::write(dir.join("other.txt"), "sibling").unwrap();
        let catalog = Collection::scan(&[source(&file)], || false)
            .unwrap()
            .unwrap();
        assert!(catalog.search("sibling").unwrap().is_empty());
        let hit = catalog.search("pear").unwrap().pop().unwrap();
        assert_eq!(hit.passage(&hit.verified().unwrap(), 2), Some("pear"));
        fs::write(&file, "new\npear").unwrap();
        assert!(!hit.current());
        assert!(catalog.search("pear").unwrap().is_empty());
        fs::remove_file(&file).unwrap();
        assert!(!hit.current());
    }

    #[cfg(unix)]
    #[test]
    fn overlapping_sources_are_deduplicated_and_symlinks_are_excluded() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let file = dir.join("visible.txt");
        fs::write(&file, "apple").unwrap();
        fs::write(dir.join(".private.md"), "secret").unwrap();
        use std::os::unix::fs::symlink;
        symlink(&file, dir.join("link.txt")).unwrap();
        fs::write(dir.join("binary.txt"), b"a\0b").unwrap();
        let catalog = Collection::scan(&[source(&dir), source(&file)], || false)
            .unwrap()
            .unwrap();
        assert_eq!(catalog.report.files, 1);
        assert!(catalog.search("secret").unwrap().is_empty());
        let hit = catalog.search("apple").unwrap().pop().unwrap();
        fs::rename(&file, dir.join("moved.txt")).unwrap();
        symlink(dir.join("moved.txt"), &file).unwrap();
        assert!(!hit.current());
    }

    #[test]
    fn previews_and_citations_follow_only_current_matching_lines() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().canonicalize().unwrap().join("notes.md");
        fs::write(&file, "# Notes\r\nCafé bleu\r\n\r\nCafé vert").unwrap();
        let catalog = Collection::scan(&[source(&file)], || false)
            .unwrap()
            .unwrap();
        let hit = catalog.search("cafe").unwrap().pop().unwrap();
        assert_eq!(hit.lines, [2, 4]);
        let Preview::Text { start, lines } = hit.preview(Some(4), 0).unwrap() else {
            panic!()
        };
        assert_eq!(start, 1);
        assert_eq!(lines, ["# Notes", "Café bleu", "", "Café vert"]);
        let bytes = hit.verified().unwrap();
        assert_eq!(hit.passage(&bytes, 4), Some("Café vert"));
        assert_eq!(hit.passage(&bytes, 1), None);
        assert!(hit.preview(Some(3), 0).is_err());
        fs::write(&file, "Café jaune").unwrap();
        assert!(hit.preview(Some(2), 0).is_err());
    }

    #[test]
    fn only_explicit_media_can_be_previewed_and_invalid_data_is_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let image = dir.join("atlas.png");
        let bad = dir.join("empty.pdf");
        fs::write(&image, include_bytes!("../icons/icon.png")).unwrap();
        fs::write(&bad, b"broken").unwrap();
        let folder = Collection::scan(&[source(&dir)], || false)
            .unwrap()
            .unwrap();
        assert_eq!(folder.report.files, 0);
        let catalog = Collection::scan(&[source(&image), source(&bad)], || false)
            .unwrap()
            .unwrap();
        let hit = catalog.search("atlas").unwrap().pop().unwrap();
        let Preview::Image { src, pages } = hit.preview(None, 0).unwrap() else {
            panic!()
        };
        assert!(src.starts_with("data:image/png;base64,"));
        assert_eq!(pages, 1);
        assert!(
            catalog.search("empty").unwrap()[0]
                .preview(None, 0)
                .is_err()
        );
        fs::remove_file(image).unwrap();
        assert!(hit.preview(None, 0).is_err());
    }

    #[test]
    fn pause_and_cancel_prevent_publication() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        fs::write(dir.join("notes.md"), "answer").unwrap();
        let mut root = source(&dir);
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
