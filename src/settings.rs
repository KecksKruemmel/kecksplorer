use std::path::PathBuf;

use crate::fsops::data_dir;

#[derive(Clone, Copy, PartialEq)]
pub enum ViewMode {
    List,
    Grid,
    Map,
}

pub struct Settings {
    pub view: ViewMode,
    pub show_hidden: bool,
    pub preview: bool,
    pub favorites: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub theme: usize,
    pub folder_sizes: bool,
    pub update_check: bool,
    pub onedrive: bool,
    pub frozen: bool,
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings {
            view: ViewMode::List,
            show_hidden: false,
            preview: true,
            favorites: Vec::new(),
            recent: Vec::new(),
            theme: 0,
            folder_sizes: true,
            update_check: false,
            onedrive: true,
            frozen: false,
        };
        let Ok(text) = std::fs::read_to_string(data_dir().join("settings.txt")) else {
            return s;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key {
                "view" => s.view = if value == "grid" { ViewMode::Grid } else { ViewMode::List },
                "hidden" => s.show_hidden = value == "1",
                "preview" => s.preview = value == "1",
                "fav" => s.favorites.push(PathBuf::from(value)),
                "recent" => s.recent.push(PathBuf::from(value)),
                "theme" => s.theme = value.parse().unwrap_or(0),
                "folder_sizes" => s.folder_sizes = value == "1",
                "update_check" => s.update_check = value == "1",
                "onedrive" => s.onedrive = value == "1",
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        if self.frozen {
            return;
        }
        let mut out = vec![
            format!("view={}", if self.view == ViewMode::Grid { "grid" } else { "list" }),
            format!("hidden={}", u8::from(self.show_hidden)),
            format!("preview={}", u8::from(self.preview)),
            format!("theme={}", self.theme),
            format!("folder_sizes={}", u8::from(self.folder_sizes)),
            format!("update_check={}", u8::from(self.update_check)),
            format!("onedrive={}", u8::from(self.onedrive)),
        ];
        out.extend(self.favorites.iter().map(|p| format!("fav={}", p.display())));
        out.extend(self.recent.iter().map(|p| format!("recent={}", p.display())));
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("settings.txt"), out.join("\n"));
    }

    pub fn remember(&mut self, path: &PathBuf) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.clone());
        self.recent.truncate(15);
    }
}
