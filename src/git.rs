use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct GitInfo {
    pub branch: String,
    pub changes: HashMap<PathBuf, char>,
    pub count: usize,
}

pub fn repo_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().find(|a| a.join(".git").exists()).map(Path::to_path_buf)
}

pub fn status(dir: &Path) -> Option<GitInfo> {
    let root = repo_root(dir)?;
    let out = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["status", "--porcelain=v1", "-b", "-z", "--untracked-files=normal"])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(parse(&root, &String::from_utf8_lossy(&out.stdout)))
}

pub fn parse(root: &Path, text: &str) -> GitInfo {
    let mut branch = String::new();
    let mut changes = HashMap::new();
    let mut count = 0;
    let mut parts = text.split('\0').filter(|p| !p.is_empty());
    while let Some(entry) = parts.next() {
        if let Some(b) = entry.strip_prefix("## ") {
            branch = b.split("...").next().unwrap_or(b).trim_start_matches("No commits yet on ").to_string();
            continue;
        }
        if entry.len() < 4 {
            continue;
        }
        let (code, rel) = entry.split_at(3);
        let code = code.trim();
        if code.starts_with('R') || code.starts_with('C') {
            parts.next();
        }
        let mark = if code.contains('?') || code.contains('A') {
            'N'
        } else if code.contains('D') {
            'D'
        } else {
            'M'
        };
        count += 1;
        let path = root.join(rel.trim_end_matches('/').replace('/', "\\"));
        for a in path.ancestors().skip(1) {
            if a == root || !a.starts_with(root) {
                break;
            }
            changes.entry(a.to_path_buf()).or_insert('*');
        }
        changes.insert(path, mark);
    }
    GitInfo { branch, changes, count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_parsing() {
        let root = Path::new("C:\\repo");
        let text = "## main...origin/main [ahead 1]\0 M src/app.rs\0?? neu.txt\0R  alt.rs\0vorher.rs\0 D weg.md\0";
        let g = parse(root, text);
        assert_eq!(g.branch, "main");
        assert_eq!(g.count, 4);
        assert_eq!(g.changes[&PathBuf::from("C:\\repo\\src\\app.rs")], 'M');
        assert_eq!(g.changes[&PathBuf::from("C:\\repo\\src")], '*');
        assert_eq!(g.changes[&PathBuf::from("C:\\repo\\neu.txt")], 'N');
        assert_eq!(g.changes[&PathBuf::from("C:\\repo\\alt.rs")], 'M');
        assert_eq!(g.changes[&PathBuf::from("C:\\repo\\weg.md")], 'D');
    }
}
