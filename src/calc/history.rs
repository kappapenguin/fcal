use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_ENTRIES: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub expr: String,
    pub result: String,
    #[serde(default)]
    pub angle: String,
    #[serde(default)]
    pub ts: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    pub entries: Vec<Entry>,
}

impl History {
    pub fn push(&mut self, entry: Entry) {
        if let Some(first) = self.entries.first() {
            if first.expr == entry.expr && first.result == entry.result {
                return;
            }
        }
        self.entries.insert(0, entry);
        self.entries.truncate(MAX_ENTRIES);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn load_from(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_to(&self, path: &PathBuf) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("FCAL_DATA_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(dir).join("fcal");
        }
    }
    #[cfg(target_os = "android")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join("fcal");
        }
        return PathBuf::from("/data/data/com.kappapenguin.fcal/files/fcal");
    }
    #[allow(unreachable_code)]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".local/share/fcal");
        }
        PathBuf::from(".fcal")
    }
}

pub fn history_path() -> PathBuf {
    data_dir().join("history.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(expr: &str) -> Entry {
        Entry {
            expr: expr.to_string(),
            result: "1".to_string(),
            angle: "DEG".to_string(),
            ts: 0,
        }
    }

    #[test]
    fn keeps_newest_first_and_caps() {
        let mut h = History::default();
        for i in 0..(MAX_ENTRIES + 20) {
            h.push(entry(&format!("{i}+1")));
        }
        assert_eq!(h.entries.len(), MAX_ENTRIES);
        assert_eq!(h.entries[0].expr, format!("{}+1", MAX_ENTRIES + 19));
    }

    #[test]
    fn skips_immediate_duplicates() {
        let mut h = History::default();
        h.push(entry("1+1"));
        h.push(entry("1+1"));
        assert_eq!(h.entries.len(), 1);
    }

    #[test]
    fn roundtrips_json() {
        let mut h = History::default();
        h.push(entry("2*3"));
        let text = serde_json::to_string(&h).unwrap();
        let back: History = serde_json::from_str(&text).unwrap();
        assert_eq!(back.entries, h.entries);
    }
}
