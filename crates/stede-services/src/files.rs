// SPDX-License-Identifier: GPL-3.0-or-later
//! Folder listings for the file tree.

use std::cmp::Ordering;
use std::io::Read;
use std::path::Path;

use stede_core::io::{Document, Entry, TreeFilter};
use stede_core::render::{Block, BlockKind, LineRange, RenderModel};
use stede_markdown::{Flavor, line_count, render};

/// Files larger than this aren't opened: the reader holds the whole file.
pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;

/// Extensions read as Markdown; other text files show as one code block.
const MARKDOWN: &[&str] = &["md", "markdown", "mdown", "mkd", "mkdn", "mdx", "mdtext"];

/// Reads a file and builds its render model. Markdown files are parsed in
/// `flavor` (GFM if it's `None` or unknown, since config already reported
/// an unknown name); other text files become a single code block, labeled
/// by their extension. Binary files and very large ones are refused.
pub fn open_file(path: &Path, flavor: Option<&str>) -> Result<Document, String> {
    // Only regular files: opening a named pipe would block until a writer
    // came, and a device could stream forever. (Links are followed.)
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a regular file".into());
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    if size > MAX_FILE_BYTES {
        // One decimal, rounded up, so a file just over the limit never
        // reads as the limit itself.
        let tenths = (size * 10).div_ceil(1024 * 1024);
        return Err(format!(
            "too large to open ({}.{} MiB; the limit is {} MiB)",
            tenths / 10,
            tenths % 10,
            MAX_FILE_BYTES / (1024 * 1024)
        ));
    }
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    // It may have grown since its size was read.
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!(
            "too large to open (over {} MiB)",
            MAX_FILE_BYTES / (1024 * 1024)
        ));
    }
    // A NUL near the start is the usual sign of a binary file.
    if bytes.iter().take(8192).any(|&b| b == 0) {
        return Err("it looks like a binary file".into());
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let markdown = MARKDOWN.contains(&ext.as_str());
    let model = if markdown {
        let flavor = flavor
            .and_then(|f| f.parse::<Flavor>().ok())
            .unwrap_or_default();
        render(&text, flavor)
    } else {
        RenderModel {
            blocks: vec![Block {
                kind: BlockKind::Code {
                    lang: (!ext.is_empty()).then(|| ext.clone()),
                    text: text
                        .trim_end_matches(['\n', '\r'])
                        .replace("\r\n", "\n")
                        .replace('\r', "\n"),
                },
                source: LineRange {
                    start: 1,
                    end: line_count(&text),
                },
                containers: Vec::new(),
            }],
        }
    };
    Ok(Document {
        path: path.to_path_buf(),
        text,
        model,
        markdown,
    })
}

/// A walk from `dir` that skips what the tree hides by `filter`: dotfiles,
/// what `.gitignore`, `.ignore` or git's excludes leave out (in or out of a
/// git repo), and `.git` always. Symlinks aren't followed.
pub(crate) fn tree_walker(dir: &Path, filter: TreeFilter) -> ignore::WalkBuilder {
    let mut walker = ignore::WalkBuilder::new(dir);
    walker
        .hidden(!filter.show_hidden)
        .ignore(!filter.show_ignored)
        .git_ignore(!filter.show_ignored)
        .git_exclude(!filter.show_ignored)
        .git_global(!filter.show_ignored)
        .parents(true)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|e| e.depth() == 0 || e.file_name() != ".git");
    walker
}

/// Orders names as people count them: a run of digits compares by its
/// value, so `f2` comes before `f10`. Everything else compares by character.
fn natural(a: &str, b: &str) -> Ordering {
    /// Splits off the digits `s` starts with.
    fn digits(s: &str) -> (&str, &str) {
        s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()))
    }
    let (mut a, mut b) = (a, b);
    loop {
        let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) else {
            return a.len().cmp(&b.len());
        };
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let ((first, rest_a), (second, rest_b)) = (digits(a), digits(b));
            // By value, however long: without leading zeros, the longer
            // number is bigger.
            let (first, second) = (
                first.trim_start_matches('0'),
                second.trim_start_matches('0'),
            );
            let by_value = first.len().cmp(&second.len()).then(first.cmp(second));
            if by_value != Ordering::Equal {
                return by_value;
            }
            (a, b) = (rest_a, rest_b);
        } else if x != y {
            return x.cmp(&y);
        } else {
            (a, b) = (&a[x.len_utf8()..], &b[y.len_utf8()..]);
        }
    }
}

/// A folder's entries: folders first, then files, each sorted by name
/// ignoring case, numbers by value (`f2`, then `f10`). Hidden entries (dotfiles) and anything `.gitignore`,
/// `.ignore` or git's excludes leave out are skipped, in or out of a git repo.
/// Symlinks to folders count as folders.
///
/// `filter` can show dotfiles and ignored files too; `.git` is always left out.
pub fn list_dir(dir: &Path, filter: TreeFilter) -> Result<Vec<Entry>, String> {
    // Reading the folder directly first turns "permission denied" and "not a
    // folder" into a clear error; the walker would only skip it.
    std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    let walker = tree_walker(dir, filter).max_depth(Some(1)).build();
    let mut entries = Vec::new();
    for item in walker {
        let Ok(item) = item else {
            continue;
        };
        if item.depth() == 0 {
            continue;
        }
        let path = item.into_path();
        let is_dir = std::fs::metadata(&path).is_ok_and(|m| m.is_dir());
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        entries.push(Entry { name, path, is_dir });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| natural(&a.name.to_lowercase(), &b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A fresh folder per test: tests run in parallel.
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("stede-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn names_with_numbers_sort_by_value() {
        let mut names = [
            "f10",
            "f2",
            "f1",
            "f01",
            "a",
            "f",
            "f2a",
            "f2.md",
            "10",
            "9",
            "chapter-10",
            "chapter-2",
            "v1.10",
            "v1.9",
            "x99999999999999999999999999",
            "x1",
        ];
        names.sort_by(|a, b| natural(a, b).then_with(|| a.cmp(b)));
        assert_eq!(
            names,
            [
                "9",
                "10",
                "a",
                "chapter-2",
                "chapter-10",
                "f",
                "f01",
                "f1",
                "f2",
                "f2.md",
                "f2a",
                "f10",
                "v1.9",
                "v1.10",
                "x1",
                "x99999999999999999999999999",
            ]
        );
    }

    #[test]
    fn folders_first_ignored_and_hidden_left_out() {
        let dir = temp("list");
        for f in ["b.md", "A.md", "secret.log", ".hidden"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        std::fs::create_dir(dir.join("zdocs")).unwrap();
        std::fs::create_dir(dir.join("build")).unwrap();
        std::fs::write(dir.join(".gitignore"), "*.log\nbuild/\n").unwrap();
        let names = |filter| -> Vec<(String, bool)> {
            list_dir(&dir, filter)
                .unwrap()
                .into_iter()
                .map(|e| (e.name, e.is_dir))
                .collect()
        };
        std::fs::create_dir(dir.join(".git")).unwrap();
        let all = names(TreeFilter {
            show_hidden: true,
            show_ignored: true,
        });
        let all_names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            all_names,
            vec![
                "build",
                "zdocs",
                ".gitignore",
                ".hidden",
                "A.md",
                "b.md",
                "secret.log"
            ],
            "everything but .git"
        );
        let dotfiles = names(TreeFilter {
            show_hidden: true,
            show_ignored: false,
        });
        assert!(dotfiles.iter().any(|(n, _)| n == ".hidden"));
        assert!(!dotfiles.iter().any(|(n, _)| n == "secret.log"));
        let names = names(TreeFilter::default());
        assert_eq!(
            names,
            vec![
                ("zdocs".into(), true),
                ("A.md".into(), false),
                ("b.md".into(), false),
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn opens_markdown_and_other_text_and_refuses_binaries() {
        let dir = temp("open");
        std::fs::write(dir.join("a.md"), "# Hi\n\nbody\n").unwrap();
        std::fs::write(dir.join("b.rs"), "fn main() {}\r\n").unwrap();
        std::fs::write(dir.join("c.bin"), b"PK\0\x03junk").unwrap();
        let md = open_file(&dir.join("a.md"), None).unwrap();
        assert!(md.markdown);
        assert_eq!(md.model.blocks.len(), 2);
        let rs = open_file(&dir.join("b.rs"), Some("gfm")).unwrap();
        assert!(!rs.markdown);
        assert_eq!(
            rs.model.blocks[0].kind,
            BlockKind::Code {
                lang: Some("rs".into()),
                text: "fn main() {}".into()
            }
        );
        assert!(
            open_file(&dir.join("c.bin"), None)
                .unwrap_err()
                .contains("binary")
        );
        assert!(open_file(&dir.join("none.md"), None).is_err());
        assert_eq!(open_file(&dir, None).unwrap_err(), "not a regular file");
        #[cfg(unix)]
        {
            let fifo = dir.join("pipe.md");
            let made = std::process::Command::new("mkfifo").arg(&fifo).status();
            if made.is_ok_and(|s| s.success()) {
                assert_eq!(open_file(&fifo, None).unwrap_err(), "not a regular file");
            }
        }
        // A CommonMark flavor turns tables off.
        std::fs::write(dir.join("t.md"), "| a |\n|---|\n| b |\n").unwrap();
        let gfm = open_file(&dir.join("t.md"), None).unwrap();
        let cm = open_file(&dir.join("t.md"), Some("commonmark")).unwrap();
        assert!(matches!(gfm.model.blocks[0].kind, BlockKind::Table(_)));
        assert!(matches!(cm.model.blocks[0].kind, BlockKind::Paragraph(_)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_folders_are_errors() {
        assert!(list_dir(Path::new("/no/such/folder/here"), TreeFilter::default()).is_err());
    }
}
