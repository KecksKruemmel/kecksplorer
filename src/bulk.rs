use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub struct Rule {
    pub find: String,
    pub replace: String,
    pub pattern: String,
    pub start: usize,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule {
            find: String::new(),
            replace: String::new(),
            pattern: "{name}".into(),
            start: 1,
        }
    }
}

pub struct Planned {
    pub from: PathBuf,
    pub to: String,
    pub problem: Option<&'static str>,
}

pub fn plan(files: &[(PathBuf, String)], rule: &Rule) -> Vec<Planned> {
    let width = (rule.start + files.len().saturating_sub(1)).to_string().len().max(2);
    let mut seen = HashSet::new();
    let moving: HashSet<String> = files.iter().map(|(p, _)| lower_name(p)).collect();
    files
        .iter()
        .enumerate()
        .map(|(i, (path, date))| {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let (stem, ext) = split(&name, path.is_dir());
            let stem = if rule.find.is_empty() { stem.to_string() } else { stem.replace(&rule.find, &rule.replace) };
            let num = format!("{:0width$}", rule.start + i);
            let base = rule.pattern.replace("{name}", &stem).replace("{n}", &num).replace("{date}", date);
            let to = format!("{}{ext}", base.trim());
            let key = to.to_lowercase();
            let problem = if base.trim().is_empty() || to.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
                Some("Ungültiger Name")
            } else if !seen.insert(key.clone()) {
                Some("Doppelt")
            } else if key != lower_name(path) && !moving.contains(&key) && path.with_file_name(&to).exists() {
                Some("Existiert schon")
            } else {
                None
            };
            Planned { from: path.clone(), to, problem }
        })
        .collect()
}

pub fn apply(planned: &[Planned]) -> Result<usize, String> {
    if planned.iter().any(|p| p.problem.is_some()) {
        return Err("Bitte zuerst die markierten Namen korrigieren".into());
    }
    let changes: Vec<&Planned> = planned.iter().filter(|p| file_name(&p.from) != p.to).collect();
    let mut temps = Vec::new();
    for (i, p) in changes.iter().enumerate() {
        let tmp = p.from.with_file_name(format!(".kecks-umbenennen-{i}-{}", std::process::id()));
        if let Err(e) = std::fs::rename(&p.from, &tmp) {
            for (orig, t) in temps.iter().rev() {
                let _ = std::fs::rename(t, orig);
            }
            return Err(format!("{}: {e}", file_name(&p.from)));
        }
        temps.push((p.from.clone(), tmp));
    }
    let mut failed = None;
    for ((orig, tmp), p) in temps.iter().zip(&changes) {
        if let Err(e) = std::fs::rename(tmp, p.from.with_file_name(&p.to)) {
            let _ = std::fs::rename(tmp, orig);
            failed.get_or_insert(format!("{}: {e}", p.to));
        }
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(changes.len()),
    }
}

fn split(name: &str, is_dir: bool) -> (&str, &str) {
    if is_dir {
        return (name, "");
    }
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn lower_name(p: &Path) -> String {
    file_name(p).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("kecks-bulk-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn pattern_numbers_and_keeps_extension() {
        let files = vec![(PathBuf::from("a/IMG_1.jpg"), "2026-12-01".into()), (PathBuf::from("a/IMG_2.png"), "2026-12-02".into())];
        let rule = Rule { find: "IMG_".into(), replace: "Urlaub ".into(), pattern: "{date} {name} {n}".into(), start: 9 };
        let out: Vec<String> = plan(&files, &rule).into_iter().map(|p| p.to).collect();
        assert_eq!(out, ["2026-12-01 Urlaub 1 09.jpg", "2026-12-02 Urlaub 2 10.png"]);
    }

    #[test]
    fn duplicates_are_flagged() {
        let files = vec![(PathBuf::from("a/x.txt"), String::new()), (PathBuf::from("a/y.txt"), String::new())];
        let rule = Rule { pattern: "gleich".into(), ..Rule::default() };
        let p = plan(&files, &rule);
        assert!(p[0].problem.is_none());
        assert_eq!(p[1].problem, Some("Doppelt"));
        assert!(apply(&p).is_err());
    }

    #[test]
    fn swap_names_on_disk() {
        let d = dir("swap");
        std::fs::write(d.join("a.txt"), "A").unwrap();
        std::fs::write(d.join("b.txt"), "B").unwrap();
        let p = vec![
            Planned { from: d.join("a.txt"), to: "b.txt".into(), problem: None },
            Planned { from: d.join("b.txt"), to: "a.txt".into(), problem: None },
        ];
        assert_eq!(apply(&p), Ok(2));
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "B");
        assert_eq!(std::fs::read_to_string(d.join("b.txt")).unwrap(), "A");
        let _ = std::fs::remove_dir_all(d);
    }
}
