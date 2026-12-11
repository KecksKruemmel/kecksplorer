use std::os::windows::process::CommandExt;
use std::process::Command;

pub const RELEASES: &str = "https://github.com/KecksKruemmel/kecksplorer/releases/latest";
const API: &str = "https://api.github.com/repos/KecksKruemmel/kecksplorer/releases/latest";

pub fn latest() -> Option<String> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let out = Command::new(format!("{dir}\\System32\\curl.exe"))
        .args(["-s", "-m", "8", "-H", "User-Agent: Kecksplorer", "-H", "Accept: application/vnd.github+json", API])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    tag(&String::from_utf8_lossy(&out.stdout))
}

pub fn tag(json: &str) -> Option<String> {
    let rest = &json[json.find("\"tag_name\"")? + 10..];
    let start = rest.find('"')? + 1;
    let end = start + rest[start..].find('"')?;
    Some(rest[start..end].trim_start_matches('v').to_string())
}

pub fn newer(latest: &str, current: &str) -> bool {
    let parse = |v: &str| v.split('.').map(|p| p.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    parse(latest) > parse(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_and_compare() {
        assert_eq!(tag(r#"{"url":"x","tag_name": "v0.10.1","name":"y"}"#).as_deref(), Some("0.10.1"));
        assert!(tag("{}").is_none());
        assert!(newer("0.10.0", "0.9.3"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
    }
}
