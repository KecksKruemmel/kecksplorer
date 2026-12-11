use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Key, Modifiers, TextureHandle, TextureOptions};

use crate::fsops::{self, Item};
use crate::icons::Icon;
use crate::index::{self, Hit, Index, Query};
use crate::settings::{Settings, ViewMode};
use crate::shell::Loader;
use crate::bulk::Rule;
use crate::treemap::Block;
use crate::{archive, clipboard, theme};

pub const SEARCH_LIMIT: usize = 1000;
const INDEX_MAX_AGE: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone, Copy, PartialEq)]
pub enum SortKey {
    Name,
    Modified,
    Kind,
    Size,
}

type Listing = (u64, std::io::Result<Vec<Item>>);

pub struct Tab {
    pub path: Option<PathBuf>,
    pub items: Vec<Item>,
    pub view: Vec<usize>,
    pub error: Option<String>,
    pub loading: bool,
    load_gen: u64,
    load_rx: Option<Receiver<Listing>>,
    pub back: Vec<Option<PathBuf>>,
    pub forward: Vec<Option<PathBuf>>,
    pub selection: HashSet<PathBuf>,
    pub cursor: Option<usize>,
    pub anchor: Option<usize>,
    pub sort: SortKey,
    pub ascending: bool,
    pub scroll_to_cursor: bool,
    pub select_after_load: Option<PathBuf>,
    pub address: String,
    pub editing_address: bool,
}

impl Tab {
    pub fn new(path: Option<PathBuf>) -> Tab {
        Tab {
            address: address_of(&path),
            path,
            items: Vec::new(),
            view: Vec::new(),
            error: None,
            loading: false,
            load_gen: 0,
            load_rx: None,
            back: Vec::new(),
            forward: Vec::new(),
            selection: HashSet::new(),
            cursor: None,
            anchor: None,
            sort: SortKey::Name,
            ascending: true,
            scroll_to_cursor: false,
            select_after_load: None,
            editing_address: false,
        }
    }

    pub fn title(&self) -> String {
        match &self.path {
            None => "Dieser PC".into(),
            Some(p) => display_name(p),
        }
    }

    pub fn reload(&mut self, ctx: &egui::Context) {
        self.load_gen += 1;
        self.error = None;
        self.address = address_of(&self.path);
        self.loading = true;
        let (tx, rx) = channel();
        self.load_rx = Some(rx);
        let generation = self.load_gen;
        let path = self.path.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = match path {
                Some(p) => match archive::split(&p) {
                    Some((a, inner)) => archive::list(&a)
                        .map(|e| archive::children(&a, &e, &inner))
                        .map_err(std::io::Error::other),
                    None => fsops::list_dir(&p),
                },
                None => Ok(fsops::drive_items()),
            };
            let _ = tx.send((generation, result));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self, show_hidden: bool) -> bool {
        let Some(rx) = &self.load_rx else { return false };
        let Ok((generation, result)) = rx.try_recv() else { return false };
        if generation != self.load_gen {
            return false;
        }
        self.load_rx = None;
        self.loading = false;
        match result {
            Ok(items) => self.items = items,
            Err(e) => {
                self.items.clear();
                self.error = Some(e.to_string());
            }
        }
        let alive: HashSet<&PathBuf> = self.items.iter().map(|i| &i.path).collect();
        self.selection.retain(|p| alive.contains(p));
        self.resort(show_hidden);
        if let Some(target) = self.select_after_load.take() {
            self.select_only(&target);
        }
        true
    }

    pub fn resort(&mut self, show_hidden: bool) {
        let (key, asc) = (self.sort, self.ascending);
        let cursor_path = self.cursor_item().map(|i| i.path.clone());
        self.items.sort_by(|a, b| {
            b.is_dir.cmp(&a.is_dir).then_with(|| {
                let o = match key {
                    SortKey::Name => natural_cmp(&a.name, &b.name),
                    SortKey::Modified => a.modified.cmp(&b.modified),
                    SortKey::Kind => fsops::type_label(a).cmp(&fsops::type_label(b)),
                    SortKey::Size => a.size.cmp(&b.size),
                };
                if asc { o } else { o.reverse() }
            })
        });
        self.view = (0..self.items.len())
            .filter(|&i| show_hidden || !self.items[i].hidden)
            .collect();
        self.cursor = cursor_path.and_then(|p| self.row_of(&p));
        self.anchor = self.cursor;
    }

    fn row_of(&self, target: &Path) -> Option<usize> {
        self.view.iter().position(|&i| self.items[i].path == target)
    }

    pub fn select_only(&mut self, target: &Path) {
        self.selection.clear();
        self.cursor = self.row_of(target);
        if self.cursor.is_some() {
            self.selection.insert(target.to_path_buf());
        }
        self.anchor = self.cursor;
        self.scroll_to_cursor = self.cursor.is_some();
    }

    pub fn item_at(&self, row: usize) -> Option<&Item> {
        self.view.get(row).map(|&i| &self.items[i])
    }

    pub fn cursor_item(&self) -> Option<&Item> {
        self.cursor.and_then(|r| self.item_at(r))
    }

    pub fn click(&mut self, row: usize, ctrl: bool, shift: bool) {
        let Some(path) = self.item_at(row).map(|i| i.path.clone()) else {
            if !ctrl && !shift {
                self.selection.clear();
                self.cursor = None;
            }
            return;
        };
        if shift {
            let a = self.anchor.unwrap_or(row);
            if !ctrl {
                self.selection.clear();
            }
            for r in a.min(row)..=a.max(row) {
                if let Some(it) = self.item_at(r) {
                    self.selection.insert(it.path.clone());
                }
            }
        } else if ctrl {
            if !self.selection.remove(&path) {
                self.selection.insert(path);
            }
            self.anchor = Some(row);
        } else {
            self.selection.clear();
            self.selection.insert(path);
            self.anchor = Some(row);
        }
        self.cursor = Some(row);
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        self.view
            .iter()
            .map(|&i| &self.items[i].path)
            .filter(|p| self.selection.contains(*p))
            .cloned()
            .collect()
    }
}

pub struct IndexState {
    pub index: Option<Arc<Index>>,
    pub building: bool,
    pub version: u64,
}

pub enum Dialog {
    Rename {
        path: PathBuf,
        name: String,
        focus: bool,
    },
    Bulk {
        files: Vec<(PathBuf, String)>,
        rule: Rule,
    },
    Hash {
        path: PathBuf,
        total: u64,
        done: Arc<std::sync::atomic::AtomicU64>,
        cancel: Arc<AtomicBool>,
        rx: Receiver<Result<String, String>>,
        result: Option<Result<String, String>>,
        compare: String,
    },
    Dupes {
        root: PathBuf,
        scanned: Arc<std::sync::atomic::AtomicU64>,
        cancel: Arc<AtomicBool>,
        rx: Receiver<Vec<crate::hash::Dupes>>,
        groups: Option<Vec<crate::hash::Dupes>>,
        marked: HashSet<PathBuf>,
    },
}

pub struct MapState {
    pub dir: PathBuf,
    pub blocks: Option<Vec<Block>>,
    pub done: Arc<std::sync::atomic::AtomicU64>,
    pub cancel: Arc<AtomicBool>,
    rx: Receiver<Vec<Block>>,
}

#[derive(Default)]
pub struct Palette {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub entries: Vec<(Icon, String, PathBuf)>,
    pub focus: bool,
}

pub enum Tex {
    Pending,
    Ready(TextureHandle),
    Missing,
}

pub enum Action {
    Click { row: usize, ctrl: bool, shift: bool },
    ContextSelect(usize),
    ResultClick(usize),
    Open(PathBuf, bool),
    OpenInTab(PathBuf),
    Navigate(Option<PathBuf>),
    Reveal(PathBuf),
    SystemExplorer(PathBuf),
    CopyPath(Vec<PathBuf>),
    Rename(PathBuf),
    Recycle(Vec<PathBuf>),
    Favorite(PathBuf),
    NewFolder,
    Terminal(PathBuf),
    Clip(Vec<PathBuf>, bool),
    Paste(PathBuf),
    Properties(PathBuf),
    OpenWith(PathBuf),
    Zip(Vec<PathBuf>),
    Extract(PathBuf, bool),
    BulkRename(Vec<PathBuf>),
    Hash(PathBuf),
    FindDupes(PathBuf),
}

pub struct Preview {
    pub path: PathBuf,
    pub text: Option<String>,
    rx: Option<Receiver<Option<String>>>,
}

pub struct Shot {
    out: PathBuf,
    search: Option<String>,
    palette: Option<String>,
    grid: bool,
    select: Option<String>,
    wait_index: bool,
    here: bool,
    map: bool,
    settings: bool,
    bulk: Option<String>,
    tabs: Vec<PathBuf>,
    split: Option<PathBuf>,
    theme: Option<usize>,
    quick: bool,
    dupes: bool,
    frame: u32,
    taken: Arc<AtomicBool>,
}

impl Shot {
    pub fn from_env() -> Option<Shot> {
        let spec = std::env::var("KECKSPLORER_SHOT").ok()?;
        let mut shot = Shot {
            out: PathBuf::new(),
            search: None,
            palette: None,
            grid: false,
            select: None,
            wait_index: false,
            here: false,
            map: false,
            settings: false,
            bulk: None,
            tabs: Vec::new(),
            split: None,
            theme: None,
            quick: false,
            dupes: false,
            frame: 0,
            taken: Arc::new(AtomicBool::new(false)),
        };
        for part in spec.split(';') {
            match part.split_once('=') {
                Some(("out", v)) => shot.out = PathBuf::from(v),
                Some(("search", v)) => shot.search = Some(v.to_string()),
                Some(("palette", v)) => shot.palette = Some(v.to_string()),
                Some(("select", v)) => shot.select = Some(v.to_string()),
                Some(("grid", v)) => shot.grid = v == "1",
                Some(("wait_index", v)) => shot.wait_index = v == "1",
                Some(("here", v)) => shot.here = v == "1",
                Some(("map", v)) => shot.map = v == "1",
                Some(("settings", v)) => shot.settings = v == "1",
                Some(("bulk", v)) => shot.bulk = Some(v.to_string()),
                Some(("tabs", v)) => shot.tabs = v.split('|').map(|t| PathBuf::from(t.replace('/', "\\"))).collect(),
                Some(("split", v)) => shot.split = Some(PathBuf::from(v.replace('/', "\\"))),
                Some(("theme", v)) => shot.theme = v.parse().ok(),
                Some(("quick", v)) => shot.quick = v == "1",
                Some(("dupes", v)) => shot.dupes = v == "1",
                _ => {}
            }
        }
        (!shot.out.as_os_str().is_empty()).then_some(shot)
    }
}

pub struct App {
    pub tabs: Vec<Tab>,
    pub current: usize,
    pub settings: Settings,
    pub search: String,
    pub search_here: bool,
    search_gen: u64,
    search_tx: Sender<(u64, Vec<Hit>, usize, u128)>,
    search_rx: Receiver<(u64, Vec<Hit>, usize, u128)>,
    pub results: Vec<Hit>,
    pub result_total: usize,
    pub result_ms: u128,
    pub result_selected: Option<usize>,
    pub searching_now: bool,
    searched_version: u64,
    pub index: Arc<Mutex<IndexState>>,
    pub progress: Arc<AtomicUsize>,
    pub places: Vec<(String, PathBuf)>,
    pub focus_search: bool,
    pub dialog: Option<Dialog>,
    pub palette: Palette,
    pub status: Option<(String, Instant)>,
    pub loader: Loader,
    pub textures: HashMap<String, Tex>,
    pub preview: Option<Preview>,
    pub grid_cols: usize,
    typeahead: (String, Instant),
    ops_tx: Sender<(PathBuf, Vec<PathBuf>, bool)>,
    ops_rx: Receiver<(PathBuf, Vec<PathBuf>, bool)>,
    shot: Option<Shot>,
    styled: bool,
    pub settings_open: bool,
    pub explorer_on: bool,
    pub update: Option<String>,
    pub quick: bool,
    pub other: Option<Tab>,
    pub right_active: bool,
    pub git: Option<(PathBuf, Option<crate::git::GitInfo>)>,
    git_rx: Option<Receiver<(PathBuf, Option<crate::git::GitInfo>)>>,
    pub sizes: crate::sizes::FolderSizes,
    pub quick_text: Option<(PathBuf, Option<String>)>,
    update_rx: Option<Receiver<Option<String>>>,
    pub map: Option<MapState>,
    jobs_tx: Sender<(Option<PathBuf>, String)>,
    jobs_rx: Receiver<(Option<PathBuf>, String)>,
    pub logo: TextureHandle,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, start: Option<PathBuf>, shot: Option<Shot>) -> App {
        let settings = Settings::load();
        theme::set(settings.theme);
        theme::apply(&cc.egui_ctx);
        let places = known_places(settings.onedrive);
        let (search_tx, search_rx) = channel();
        let (ops_tx, ops_rx) = channel();
        let (jobs_tx, jobs_rx) = channel();
        let start = start.map(|p| PathBuf::from(p.to_string_lossy().replace('/', "\\")));
        let (start_dir, start_select) = match start {
            Some(p) if archive::is_archive(&p) && p.is_file() => (Some(p), None),
            Some(p) if p.is_file() => (p.parent().map(Path::to_path_buf), Some(p)),
            Some(p) if p.is_dir() => (Some(p), None),
            _ => (None, None),
        };
        let mut first = Tab::new(start_dir);
        first.select_after_load = start_select;
        let mut app = App {
            tabs: vec![first],
            current: 0,
            settings,
            search: String::new(),
            search_here: false,
            search_gen: 0,
            search_tx,
            search_rx,
            results: Vec::new(),
            result_total: 0,
            result_ms: 0,
            result_selected: None,
            searching_now: false,
            searched_version: 0,
            index: Arc::new(Mutex::new(IndexState {
                index: None,
                building: false,
                version: 0,
            })),
            progress: Arc::new(AtomicUsize::new(0)),
            places,
            focus_search: false,
            dialog: None,
            palette: Palette::default(),
            status: None,
            loader: Loader::new(cc.egui_ctx.clone(), 3),
            textures: HashMap::new(),
            preview: None,
            grid_cols: 1,
            typeahead: (String::new(), Instant::now()),
            ops_tx,
            ops_rx,
            shot,
            styled: false,
            settings_open: false,
            explorer_on: crate::explorer::is_enabled(),
            update: None,
            quick: false,
            other: None,
            right_active: false,
            git: None,
            git_rx: None,
            sizes: crate::sizes::FolderSizes::new(cc.egui_ctx.clone()),
            quick_text: None,
            update_rx: None,
            map: None,
            jobs_tx,
            jobs_rx,
            logo: cc.egui_ctx.load_texture("logo", theme::icon_image(), egui::TextureOptions::LINEAR),
        };
        if let Some(shot) = &app.shot {
            app.settings.frozen = true;
            app.settings.favorites.clear();
            app.explorer_on = false;
            app.settings.recent = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .map(|home| ["Desktop", "Documents", "Downloads", "Pictures"].iter().map(|d| home.join(d)).collect())
                .unwrap_or_default();
            if shot.grid {
                app.settings.view = ViewMode::Grid;
            }
            if shot.map {
                app.settings.view = ViewMode::Map;
            }
            app.settings_open = shot.settings;
            if let Some(t) = shot.theme {
                theme::set(t);
                theme::apply_colors(&cc.egui_ctx);
            }
            if let Some(p) = shot.split.clone() {
                let mut t = Tab::new(Some(p));
                t.reload(&cc.egui_ctx);
                app.other = Some(t);
            }
            app.quick = shot.quick;
            for t in shot.tabs.clone() {
                let mut tab = Tab::new(Some(t));
                tab.reload(&cc.egui_ctx);
                app.tabs.push(tab);
            }
            if let Some(q) = &shot.search {
                app.search = q.clone();
            }
            app.search_here = shot.here;
            if let Some(q) = &shot.palette {
                app.palette.open = true;
                app.palette.query = q.clone();
            }
            if let Some(name) = &shot.select
                && let Some(dir) = &app.tabs[0].path
            {
                app.tabs[0].select_after_load = Some(dir.join(name));
            }
        }
        app.tabs[0].reload(&cc.egui_ctx);
        app.start_index(&cc.egui_ctx, false);
        if app.settings.update_check && app.shot.is_none() {
            app.check_update(&cc.egui_ctx);
        }
        app
    }

    pub fn tab(&mut self) -> &mut Tab {
        &mut self.tabs[self.current]
    }

    pub fn cur(&self) -> &Tab {
        &self.tabs[self.current]
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), Instant::now()));
    }

    pub fn navigate(&mut self, ctx: &egui::Context, path: Option<PathBuf>) {
        self.search.clear();
        self.loader.drop_queued();
        if let Some(p) = &path {
            self.settings.remember(p);
            self.settings.save();
        }
        let tab = self.tab();
        tab.editing_address = false;
        if tab.path == path {
            tab.reload(ctx);
            return;
        }
        let old = std::mem::replace(&mut tab.path, path);
        tab.back.push(old);
        tab.forward.clear();
        tab.selection.clear();
        tab.cursor = None;
        tab.reload(ctx);
    }

    pub fn go_back(&mut self, ctx: &egui::Context) {
        let tab = self.tab();
        if let Some(prev) = tab.back.pop() {
            let old = std::mem::replace(&mut tab.path, prev);
            tab.select_after_load = old.clone();
            tab.forward.push(old);
            tab.reload(ctx);
        }
    }

    pub fn go_forward(&mut self, ctx: &egui::Context) {
        let tab = self.tab();
        if let Some(next) = tab.forward.pop() {
            let old = std::mem::replace(&mut tab.path, next);
            tab.back.push(old);
            tab.reload(ctx);
        }
    }

    pub fn go_up(&mut self, ctx: &egui::Context) {
        let Some(current) = self.cur().path.clone() else { return };
        let parent = current.parent().map(Path::to_path_buf);
        self.navigate(ctx, parent);
        self.tab().select_after_load = Some(current);
    }

    pub fn open_item(&mut self, ctx: &egui::Context, path: PathBuf, is_dir: bool) {
        if is_dir || archive::is_archive(&path) && path.is_file() {
            self.navigate(ctx, Some(path));
        } else if archive::split(&path).is_some() {
            self.job(ctx, move || archive::extract_temp(&path).map(|f| {
                fsops::open(&f);
                (None, String::new())
            }));
        } else {
            fsops::open(&path);
        }
    }

    pub fn swap_panes(&mut self) {
        if let Some(o) = &mut self.other {
            std::mem::swap(&mut self.tabs[self.current], o);
        }
    }

    pub fn toggle_split(&mut self, ctx: &egui::Context) {
        if self.other.is_some() {
            if self.right_active {
                self.swap_panes();
            }
            self.other = None;
            self.right_active = false;
        } else {
            let mut t = Tab::new(self.cur().path.clone());
            t.reload(ctx);
            self.other = Some(t);
        }
    }

    pub fn send_to_other(&mut self, ctx: &egui::Context, cut: bool) {
        let Some(dest) = self.other.as_ref().and_then(|o| o.path.clone()) else {
            self.notify("Im anderen Fenster ist kein Ordner offen");
            return;
        };
        let ps = self.selected_paths();
        if ps.is_empty() || archive::split(&dest).is_some() {
            return;
        }
        self.paste_into(ctx, dest, Some((ps, cut)));
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        if let Some(p) = self.cur().path.clone() {
            self.sizes.forget_under(&p);
        }
        self.git = None;
        self.tab().reload(ctx);
    }

    fn poll_git(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.git_rx
            && let Ok((dir, info)) = rx.try_recv()
        {
            self.git_rx = None;
            if self.git.as_ref().is_some_and(|(d, _)| d == &dir) {
                self.git = Some((dir, info));
            }
        }
        let Some(dir) = self.cur().path.clone() else {
            self.git = None;
            return;
        };
        if self.git.as_ref().is_some_and(|(d, _)| d == &dir) || self.git_rx.is_some() || archive::split(&dir).is_some() {
            return;
        }
        self.git = Some((dir.clone(), None));
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let info = crate::git::status(&dir);
            let _ = tx.send((dir, info));
            ctx.request_repaint();
        });
        self.git_rx = Some(rx);
    }

    pub fn git_mark(&self, path: &Path) -> Option<char> {
        self.git.as_ref()?.1.as_ref()?.changes.get(path).copied()
    }

    pub fn check_update(&mut self, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::update::latest());
            ctx.request_repaint();
        });
        self.update_rx = Some(rx);
    }

    fn poll_update(&mut self) {
        if let Some(rx) = &self.update_rx
            && let Ok(v) = rx.try_recv()
        {
            self.update_rx = None;
            self.update = v.filter(|v| crate::update::newer(v, env!("CARGO_PKG_VERSION")));
        }
    }

    pub fn job(&self, ctx: &egui::Context, work: impl FnOnce() -> Result<(Option<PathBuf>, String), String> + Send + 'static) {
        let tx = self.jobs_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let msg = work().unwrap_or_else(|e| (None, format!("Fehler: {e}")));
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        while let Ok((dir, msg)) = self.jobs_rx.try_recv() {
            if let Some(d) = dir {
                for tab in self.tabs.iter_mut().chain(self.other.as_mut()) {
                    if tab.path.as_ref() == Some(&d) {
                        tab.reload(ctx);
                    }
                }
            }
            if !msg.is_empty() {
                self.notify(msg);
            }
        }
    }

    pub fn ensure_map(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.cur().path.clone() else { return };
        if let Some(m) = &mut self.map {
            if m.dir == dir {
                if m.blocks.is_none() && let Ok(b) = m.rx.try_recv() {
                    for blk in b.iter().filter(|x| x.is_dir) {
                        self.sizes.put(blk.path.clone(), blk.size);
                        for c in blk.children.iter().filter(|c| c.is_dir) {
                            self.sizes.put(c.path.clone(), c.size);
                        }
                    }
                    m.blocks = Some(b);
                }
                return;
            }
            m.cancel.store(true, Ordering::Relaxed);
        }
        let (tx, rx) = channel();
        let done = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let (d2, c2, dir2, ctx2) = (done.clone(), cancel.clone(), dir.clone(), ctx.clone());
        std::thread::spawn(move || {
            let blocks = crate::treemap::scan(&dir2, &d2, &c2);
            let _ = tx.send(blocks);
            ctx2.request_repaint();
        });
        self.map = Some(MapState { dir, blocks: None, done, cancel, rx });
    }

    pub fn new_tab(&mut self, ctx: &egui::Context, path: Option<PathBuf>) {
        let mut tab = Tab::new(path);
        tab.reload(ctx);
        self.tabs.push(tab);
        self.current = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self, i: usize) {
        if self.tabs.len() > 1 {
            self.tabs.remove(i);
            if self.current >= self.tabs.len() || self.current > i {
                self.current = self.current.saturating_sub(1);
            }
        }
    }

    pub fn start_index(&mut self, ctx: &egui::Context, force: bool) {
        {
            let mut st = self.index.lock().unwrap_or_else(|e| e.into_inner());
            if st.building {
                return;
            }
            st.building = true;
        }
        self.progress.store(0, Ordering::Relaxed);
        let state = self.index.clone();
        let progress = self.progress.clone();
        let cloud = if self.settings.onedrive { fsops::onedrive_roots() } else { Vec::new() };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            fsops::background_priority();
            let cache = fsops::data_dir().join("index.txt");
            let fresh = std::fs::metadata(&cache)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age < INDEX_MAX_AGE);
            if !force && let Ok(idx) = Index::load(&cache) {
                let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                st.index = Some(Arc::new(idx));
                st.version += 1;
                if fresh {
                    st.building = false;
                    ctx.request_repaint();
                    return;
                }
                ctx.request_repaint();
            }
            let roots = fsops::drives()
                .into_iter()
                .filter(|(_, kind)| *kind == fsops::DRIVE_FIXED)
                .map(|(p, _)| p)
                .collect();
            let idx = index::build(roots, cloud, progress);
            let _ = idx.save(&cache);
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            st.index = Some(Arc::new(idx));
            st.version += 1;
            st.building = false;
            ctx.request_repaint();
        });
    }

    pub fn index_ready(&self) -> bool {
        self.index.lock().map(|s| s.index.is_some()).unwrap_or(false)
    }

    pub fn run_search(&mut self, ctx: &egui::Context) {
        self.search_gen += 1;
        self.result_selected = None;
        let mut query = Query::parse(&self.search);
        if self.search_here {
            query.scope = self.cur().path.clone();
        }
        let st = self.index.lock().unwrap_or_else(|e| e.into_inner());
        self.searched_version = st.version;
        let Some(idx) = st.index.clone() else { return };
        drop(st);
        if query.is_empty() {
            self.results.clear();
            self.searching_now = false;
            return;
        }
        self.searching_now = true;
        let tx = self.search_tx.clone();
        let generation = self.search_gen;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let t = Instant::now();
            let (hits, total) = idx.search(&query, SEARCH_LIMIT);
            let _ = tx.send((generation, hits, total, t.elapsed().as_millis()));
            ctx.request_repaint();
        });
    }

    fn poll_search(&mut self, ctx: &egui::Context) {
        while let Ok((generation, hits, total, ms)) = self.search_rx.try_recv() {
            if generation == self.search_gen {
                self.results = hits;
                self.result_total = total;
                self.result_ms = ms;
                self.searching_now = false;
            }
        }
        let version = self.index.lock().map(|s| s.version).unwrap_or(0);
        if self.searching() && version != self.searched_version {
            self.run_search(ctx);
        }
    }

    pub fn searching(&self) -> bool {
        !self.search.trim().is_empty()
    }

    pub fn focused_path(&self) -> Option<(PathBuf, bool)> {
        if self.searching() {
            self.result_selected
                .and_then(|i| self.results.get(i))
                .map(|h| (h.path.clone(), h.is_dir))
        } else {
            self.cur().cursor_item().map(|it| (it.path.clone(), it.is_dir))
        }
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        if self.searching() {
            self.focused_path().map(|(p, _)| vec![p]).unwrap_or_default()
        } else {
            self.cur().selected_paths()
        }
    }

    pub fn toggle_favorite(&mut self, path: &Path) {
        let favs = &mut self.settings.favorites;
        if let Some(i) = favs.iter().position(|p| p == path) {
            favs.remove(i);
        } else {
            favs.push(path.to_path_buf());
        }
        self.settings.save();
    }

    pub fn texture(&mut self, ctx: &egui::Context, key: &str, path: &Path, size: i32, icon_only: bool) -> Option<TextureHandle> {
        match self.textures.get(key) {
            Some(Tex::Ready(t)) => Some(t.clone()),
            Some(_) => None,
            None if !path.exists() => {
                self.textures.insert(key.to_string(), Tex::Missing);
                None
            }
            None => {
                self.textures.insert(key.to_string(), Tex::Pending);
                self.loader.request(key, path, size, icon_only);
                let _ = ctx;
                None
            }
        }
    }

    pub fn icon_for(&mut self, ctx: &egui::Context, item_path: &Path, is_dir: bool) -> Option<TextureHandle> {
        let name = item_path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = fsops::extension(&name);
        let (key, source): (String, PathBuf) = if item_path.parent().is_none() {
            (format!("i:{}", item_path.display()), item_path.to_path_buf())
        } else if is_dir {
            ("i:<dir>".into(), std::env::temp_dir())
        } else if matches!(ext.as_str(), "exe" | "lnk" | "ico" | "url" | "msc" | "cpl" | "scr") || ext.is_empty() {
            (format!("i:{}", item_path.display()), item_path.to_path_buf())
        } else {
            (format!("i:.{ext}"), item_path.to_path_buf())
        };
        self.texture(ctx, &key, &source, 48, true)
    }

    pub fn thumb_for(&mut self, ctx: &egui::Context, path: &Path, size: i32) -> Option<TextureHandle> {
        let key = format!("t{size}:{}", path.display());
        self.texture(ctx, &key, path, size, false)
    }

    fn poll_textures(&mut self, ctx: &egui::Context) {
        for done in self.loader.poll() {
            let tex = match done.image {
                Some(img) => Tex::Ready(ctx.load_texture(&done.key, img, TextureOptions::LINEAR)),
                None => Tex::Missing,
            };
            self.textures.insert(done.key, tex);
        }
        if self.textures.len() > 1500 {
            self.textures.retain(|k, v| k.starts_with("i:") || matches!(v, Tex::Pending));
        }
    }

    fn update_preview(&mut self) {
        if !self.settings.preview {
            self.preview = None;
            return;
        }
        let target = self.focused_path();
        match (&target, &self.preview) {
            (None, _) => self.preview = None,
            (Some((p, _)), Some(pv)) if &pv.path == p => {}
            (Some((p, is_dir)), _) => {
                let mut pv = Preview {
                    path: p.clone(),
                    text: None,
                    rx: None,
                };
                if !is_dir && fsops::is_text(&p.to_string_lossy()) {
                    let (tx, rx) = channel();
                    let path = p.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(fsops::read_text_preview(&path, 64 * 1024, 300));
                    });
                    pv.rx = Some(rx);
                }
                self.preview = Some(pv);
            }
        }
        if let Some(pv) = &mut self.preview
            && let Some(rx) = &pv.rx
            && let Ok(text) = rx.try_recv()
        {
            pv.text = text;
            pv.rx = None;
        }
    }

    pub fn paste_into(&mut self, ctx: &egui::Context, dest: PathBuf, files: Option<(Vec<PathBuf>, bool)>) {
        let Some((paths, cut)) = files.or_else(clipboard::get_files) else {
            self.notify("Nichts zum Einfügen");
            return;
        };
        let tx = self.ops_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let ok = fsops::transfer(&paths, &dest, cut);
            let _ = tx.send((dest, paths, ok));
            ctx.request_repaint();
        });
    }

    fn poll_ops(&mut self, ctx: &egui::Context) {
        while let Ok((dest, sources, ok)) = self.ops_rx.try_recv() {
            let parents: HashSet<PathBuf> = sources.iter().filter_map(|p| p.parent().map(Path::to_path_buf)).collect();
            for tab in self.tabs.iter_mut().chain(self.other.as_mut()) {
                if let Some(p) = &tab.path
                    && (p == &dest || parents.contains(p))
                {
                    tab.reload(ctx);
                }
            }
            self.notify(if ok {
                if sources.len() == 1 { "1 Element eingefügt".to_string() } else { format!("{} Elemente eingefügt", sources.len()) }
            } else {
                "Vorgang abgebrochen".to_string()
            });
        }
    }

    pub fn apply(&mut self, ctx: &egui::Context, action: Option<Action>) {
        let Some(action) = action else { return };
        match action {
            Action::Click { row, ctrl, shift } => self.tab().click(row, ctrl, shift),
            Action::ContextSelect(row) => {
                let tab = self.tab();
                let already = tab.item_at(row).is_some_and(|i| tab.selection.contains(&i.path));
                if !already {
                    tab.click(row, false, false);
                }
            }
            Action::ResultClick(row) => self.result_selected = Some(row),
            Action::Open(p, d) => self.open_item(ctx, p, d),
            Action::OpenInTab(p) => self.new_tab(ctx, Some(p)),
            Action::Navigate(p) => self.navigate(ctx, p),
            Action::Reveal(p) => {
                let parent = p.parent().map(Path::to_path_buf);
                self.navigate(ctx, parent);
                self.tab().select_after_load = Some(p);
            }
            Action::SystemExplorer(p) => fsops::show_in_system_explorer(&p),
            Action::CopyPath(ps) => {
                let text: Vec<String> = ps.iter().map(|p| p.display().to_string()).collect();
                ctx.copy_text(text.join("\r\n"));
                self.notify("Pfad kopiert");
            }
            Action::Rename(p) => {
                self.dialog = Some(Dialog::Rename {
                    name: file_name(&p),
                    path: p,
                    focus: true,
                })
            }
            Action::Recycle(ps) => {
                if ps.iter().any(|p| p.parent().is_none()) {
                    return;
                }
                if fsops::recycle(&ps) {
                    self.notify(if ps.len() == 1 { "In den Papierkorb verschoben".to_string() } else { format!("{} Elemente im Papierkorb", ps.len()) });
                    self.results.retain(|h| !ps.contains(&h.path));
                    self.tab().reload(ctx);
                }
            }
            Action::Favorite(p) => self.toggle_favorite(&p),
            Action::NewFolder => {
                let Some(dir) = self.cur().path.clone() else { return };
                match fsops::new_folder(&dir) {
                    Ok(created) => {
                        let tab = self.tab();
                        tab.select_after_load = Some(created.clone());
                        tab.reload(ctx);
                        self.dialog = Some(Dialog::Rename {
                            name: file_name(&created),
                            path: created,
                            focus: true,
                        });
                    }
                    Err(e) => self.notify(format!("Fehler: {e}")),
                }
            }
            Action::Terminal(dir) => fsops::open_terminal(&dir),
            Action::Clip(ps, cut) => {
                if clipboard::set_files(&ps, cut) {
                    let verb = if cut { "ausgeschnitten" } else { "kopiert" };
                    self.notify(if ps.len() == 1 { format!("1 Element {verb}") } else { format!("{} Elemente {verb}", ps.len()) });
                }
            }
            Action::Paste(dest) => self.paste_into(ctx, dest, None),
            Action::Properties(p) => fsops::properties(&p),
            Action::OpenWith(p) => fsops::open_with(&p),
            Action::Zip(ps) => {
                let Some(base) = ps.first().and_then(|p| p.parent()).map(Path::to_path_buf) else { return };
                let stem = if ps.len() == 1 { display_name(&ps[0]) } else { display_name(&base) };
                let stem = Path::new(&stem).file_stem().map_or(stem.clone(), |s| s.to_string_lossy().into_owned());
                let target = archive::free_name(&base, &stem, ".zip");
                let names: Vec<String> = ps.iter().map(|p| file_name(p)).collect();
                self.notify("ZIP wird erstellt…");
                self.job(ctx, move || {
                    archive::create_zip(&target, &base, &names)?;
                    Ok((Some(base), format!("{} erstellt", file_name(&target))))
                });
            }
            Action::Extract(a, own_folder) => {
                let Some(parent) = a.parent().map(Path::to_path_buf) else { return };
                let dest = if own_folder {
                    let stem = a.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    archive::free_name(&parent, stem.trim_end_matches(".tar"), "")
                } else {
                    parent.clone()
                };
                self.notify("Wird entpackt…");
                self.job(ctx, move || {
                    archive::extract(&a, &dest, &[])?;
                    Ok((Some(parent), format!("Entpackt nach {}", display_name(&dest))))
                });
            }
            Action::Hash(p) => {
                let total = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                let done = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let cancel = Arc::new(AtomicBool::new(false));
                let (tx, rx) = channel();
                let (p2, d2, c2, ctx2) = (p.clone(), done.clone(), cancel.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let r = crate::hash::file(&p2, None, &d2, &c2).map_err(|e| e.to_string());
                    let _ = tx.send(r);
                    ctx2.request_repaint();
                });
                self.dialog = Some(Dialog::Hash { path: p, total, done, cancel, rx, result: None, compare: String::new() });
            }
            Action::FindDupes(root) => {
                let scanned = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let cancel = Arc::new(AtomicBool::new(false));
                let (tx, rx) = channel();
                let (r2, s2, c2, ctx2) = (root.clone(), scanned.clone(), cancel.clone(), ctx.clone());
                std::thread::spawn(move || {
                    fsops::background_priority();
                    let g = crate::hash::find_duplicates(&r2, 1024, &s2, &c2);
                    let _ = tx.send(g);
                    ctx2.request_repaint();
                });
                self.dialog = Some(Dialog::Dupes { root, scanned, cancel, rx, groups: None, marked: HashSet::new() });
            }
            Action::BulkRename(ps) => {
                let files = ps
                    .into_iter()
                    .map(|p| {
                        let date = std::fs::metadata(&p).and_then(|m| m.modified()).map(fsops::iso_date).unwrap_or_default();
                        (p, date)
                    })
                    .collect();
                self.dialog = Some(Dialog::Bulk { files, rule: Rule::default() });
            }
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));

        if pressed(Modifiers::CTRL, Key::P) {
            self.palette.open = !self.palette.open;
            self.palette.query.clear();
            self.palette.focus = true;
        }
        if self.palette.open {
            return;
        }
        if pressed(Modifiers::CTRL, Key::T) {
            let p = self.cur().path.clone();
            self.new_tab(ctx, p);
        }
        if pressed(Modifiers::CTRL, Key::W) {
            self.close_tab(self.current);
        }
        if pressed(Modifiers::CTRL, Key::Tab) {
            self.current = (self.current + 1) % self.tabs.len();
        }
        if pressed(Modifiers::CTRL, Key::F) {
            self.focus_search = true;
        }
        if pressed(Modifiers::CTRL, Key::L) {
            self.tab().editing_address = true;
        }
        if pressed(Modifiers::CTRL, Key::H) {
            self.settings.show_hidden = !self.settings.show_hidden;
            self.settings.save();
            let show = self.settings.show_hidden;
            self.tab().resort(show);
        }
        if pressed(Modifiers::CTRL, Key::Num1) {
            self.settings.view = ViewMode::List;
            self.settings.save();
        }
        if pressed(Modifiers::CTRL, Key::Num2) {
            self.settings.view = ViewMode::Grid;
            self.settings.save();
        }
        if pressed(Modifiers::CTRL, Key::Num3) {
            self.settings.view = ViewMode::Map;
        }
        if pressed(Modifiers::ALT, Key::P) {
            self.settings.preview = !self.settings.preview;
            self.settings.save();
        }
        if pressed(Modifiers::CTRL | Modifiers::SHIFT, Key::N) {
            self.apply(ctx, Some(Action::NewFolder));
        }
        if pressed(Modifiers::CTRL, Key::D) {
            self.toggle_split(ctx);
        }
        if pressed(Modifiers::NONE, Key::F5) {
            if self.other.is_some() {
                self.send_to_other(ctx, false);
            } else {
                self.refresh(ctx);
            }
        }
        if pressed(Modifiers::NONE, Key::F6) && self.other.is_some() {
            self.send_to_other(ctx, true);
        }
        if pressed(Modifiers::CTRL, Key::R) {
            self.refresh(ctx);
        }
        if pressed(Modifiers::NONE, Key::Tab) && self.other.is_some() {
            self.swap_panes();
            self.right_active = !self.right_active;
        }
        if pressed(Modifiers::ALT, Key::ArrowLeft) {
            self.go_back(ctx);
        }
        if pressed(Modifiers::ALT, Key::ArrowRight) {
            self.go_forward(ctx);
        }
        if pressed(Modifiers::ALT, Key::ArrowUp) {
            self.go_up(ctx);
        }
        let mouse_back = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra1));
        let mouse_fwd = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra2));
        if mouse_back {
            self.go_back(ctx);
        }
        if mouse_fwd {
            self.go_forward(ctx);
        }
        if typing {
            return;
        }

        if pressed(Modifiers::CTRL, Key::A) && !self.searching() {
            let tab = self.tab();
            tab.selection = tab.view.iter().map(|&i| tab.items[i].path.clone()).collect();
        }
        let copy = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
        let cut = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Cut)));
        let paste = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))))
            || pressed(Modifiers::CTRL, Key::V);
        if copy || cut {
            let ps = self.selected_paths();
            self.apply(ctx, Some(Action::Clip(ps, cut)));
        }
        if paste && let Some(dest) = self.cur().path.clone() {
            self.paste_into(ctx, dest, None);
        }
        if pressed(Modifiers::NONE, Key::Space) && self.focused_path().is_some() {
            self.quick = !self.quick;
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == " ")));
        }
        if self.quick && pressed(Modifiers::NONE, Key::Escape) {
            self.quick = false;
        }
        if pressed(Modifiers::NONE, Key::Backspace) {
            self.go_up(ctx);
        }
        if pressed(Modifiers::NONE, Key::Escape) {
            if self.searching() {
                self.search.clear();
            } else {
                self.tab().selection.clear();
            }
        }

        let grid = self.settings.view == ViewMode::Grid && !self.searching() && self.cur().path.is_some();
        let cols = if grid { self.grid_cols.max(1) as i64 } else { 1 };
        let mut step: i64 = 0;
        let shift = ctx.input(|i| i.modifiers.shift);
        for (key, s) in [
            (Key::ArrowDown, cols),
            (Key::ArrowUp, -cols),
            (Key::ArrowRight, if grid { 1 } else { 0 }),
            (Key::ArrowLeft, if grid { -1 } else { 0 }),
            (Key::PageDown, 20 * cols),
            (Key::PageUp, -20 * cols),
        ] {
            if s != 0 && (pressed(Modifiers::NONE, key) || pressed(Modifiers::SHIFT, key)) {
                step = s;
            }
        }
        let home = pressed(Modifiers::NONE, Key::Home);
        let end = pressed(Modifiers::NONE, Key::End);
        let len = if self.searching() { self.results.len() } else { self.cur().view.len() };
        if (step != 0 || home || end) && len > 0 {
            let cur = if self.searching() { self.result_selected } else { self.cur().cursor };
            let next = if home {
                0
            } else if end {
                len - 1
            } else {
                match cur {
                    None => 0,
                    Some(c) => (c as i64 + step).clamp(0, len as i64 - 1) as usize,
                }
            };
            if self.searching() {
                self.result_selected = Some(next);
            } else {
                let tab = self.tab();
                tab.click(next, false, shift);
                tab.scroll_to_cursor = true;
            }
        }

        if pressed(Modifiers::NONE, Key::Enter)
            && let Some((path, is_dir)) = self.focused_path()
        {
            self.open_item(ctx, path, is_dir);
        }
        if pressed(Modifiers::NONE, Key::Delete) {
            let ps = self.selected_paths();
            self.apply(ctx, Some(Action::Recycle(ps)));
        }
        if pressed(Modifiers::NONE, Key::F2) {
            let sel = self.selected_paths();
            if sel.len() > 1 {
                self.apply(ctx, Some(Action::BulkRename(sel)));
            } else if let Some((path, _)) = self.focused_path()
                && path.parent().is_some()
            {
                self.apply(ctx, Some(Action::Rename(path)));
            }
        }
        if pressed(Modifiers::ALT, Key::Enter)
            && let Some((path, _)) = self.focused_path()
        {
            fsops::properties(&path);
        }

        let typed: String = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Text(t) => Some(t.clone()),
                    _ => None,
                })
                .collect()
        });
        if !typed.is_empty() && !self.searching() && !ctx.input(|i| i.modifiers.ctrl || i.modifiers.alt) {
            if self.typeahead.1.elapsed() > Duration::from_millis(900) {
                self.typeahead.0.clear();
            }
            self.typeahead.0.push_str(&typed.to_lowercase());
            self.typeahead.1 = Instant::now();
            let prefix = self.typeahead.0.clone();
            let tab = self.tab();
            let start = tab.cursor.map_or(0, |c| if prefix.chars().count() == 1 { c + 1 } else { c });
            let n = tab.view.len();
            if let Some(row) = (0..n)
                .map(|k| (start + k) % n.max(1))
                .find(|&r| tab.item_at(r).is_some_and(|i| i.name.to_lowercase().starts_with(&prefix)))
            {
                tab.click(row, false, false);
                tab.scroll_to_cursor = true;
            }
        }
    }

    pub fn update_palette(&mut self) {
        let q = self.palette.query.trim().to_lowercase();
        let mut entries: Vec<(Icon, String, PathBuf)> = Vec::new();
        let mut seen = HashSet::new();
        let mut push = |icon: Icon, label: String, path: PathBuf, entries: &mut Vec<(Icon, String, PathBuf)>| {
            if seen.insert(path.clone()) {
                entries.push((icon, label, path));
            }
        };
        let matches = |label: &str, path: &Path| {
            q.is_empty() || index::contains_ci(label, &q) || index::contains_ci(&path.to_string_lossy(), &q)
        };
        for p in &self.settings.favorites {
            if matches(&display_name(p), p) {
                push(Icon::Star, display_name(p), p.clone(), &mut entries);
            }
        }
        for p in &self.settings.recent {
            if matches(&display_name(p), p) {
                push(Icon::Recent, display_name(p), p.clone(), &mut entries);
            }
        }
        for (label, p) in &self.places {
            if matches(label, p) {
                push(crate::icons::for_place(label), label.clone(), p.clone(), &mut entries);
            }
        }
        if !q.is_empty() {
            let idx = self.index.lock().ok().and_then(|s| s.index.clone());
            if let Some(idx) = idx {
                let mut query = Query::parse(&q);
                query.only_dirs = true;
                for hit in idx.search(&query, 40).0 {
                    push(Icon::Folder, display_name(&hit.path), hit.path, &mut entries);
                }
            }
        }
        entries.truncate(60);
        self.palette.entries = entries;
        self.palette.selected = self.palette.selected.min(self.palette.entries.len().saturating_sub(1));
    }

    fn handle_drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if dropped.is_empty() {
            return;
        }
        let Some(dest) = self.cur().path.clone() else {
            self.notify("Erst einen Ordner öffnen");
            return;
        };
        let cut = ctx.input(|i| i.modifiers.shift);
        self.paste_into(ctx, dest, Some((dropped, cut)));
    }

    fn run_shot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        if shot.taken.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        shot.frame += 1;
        let wait_index = shot.wait_index;
        let busy = self.tabs.iter().any(|t| t.loading)
            || self.searching_now
            || !self.loader_idle()
            || self.map.as_ref().is_some_and(|m| m.blocks.is_none())
            || matches!(&self.dialog, Some(Dialog::Dupes { groups: None, .. }))
            || self.git_rx.is_some()
            || (wait_index && (!self.index_ready() || (self.searching() && self.searched_version == 0)));
        let Some(shot) = &mut self.shot else { return };
        if shot.frame == 3 && self.palette.open {
            self.update_palette();
        }
        let Some(shot) = &mut self.shot else { return };
        if shot.frame == 20 && shot.dupes {
            let p = self.cur().path.clone();
            if let Some(p) = p {
                self.apply(ctx, Some(Action::FindDupes(p)));
            }
        }
        let Some(shot) = &mut self.shot else { return };
        if shot.frame == 20
            && let Some(pattern) = shot.bulk.clone()
        {
            let all: Vec<PathBuf> = self.cur().items.iter().filter(|i| !i.is_dir).map(|i| i.path.clone()).collect();
            self.apply(ctx, Some(Action::BulkRename(all)));
            if let Some(Dialog::Bulk { rule, .. }) = &mut self.dialog {
                let (find, rest) = pattern.split_once('>').unwrap_or(("", &pattern));
                rule.find = find.to_string();
                rule.pattern = rest.to_string();
            }
        }
        let Some(shot) = &mut self.shot else { return };
        let cap = if wait_index { 12_000 } else { 400 };
        if (shot.frame > 25 && !busy) || shot.frame > cap {
            if shot.frame < 10_000 {
                shot.frame = 10_000;
                let out = shot.out.clone();
                let taken = shot.taken.clone();
                let ctx2 = ctx.clone();
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(
                    move |img| {
                        let _ = write_bmp(&out, &img);
                        taken.store(true, Ordering::Relaxed);
                        ctx2.request_repaint();
                    },
                )));
            }
        }
        ctx.request_repaint_after(Duration::from_millis(30));
    }

    fn loader_idle(&self) -> bool {
        !self.textures.values().any(|t| matches!(t, Tex::Pending))
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.styled {
            crate::window::round_corners(frame);
            self.styled = true;
        }
        let show = self.settings.show_hidden;
        for tab in self.tabs.iter_mut().chain(self.other.as_mut()) {
            tab.poll(show);
        }
        self.poll_search(&ctx);
        self.poll_textures(&ctx);
        self.poll_ops(&ctx);
        self.poll_jobs(&ctx);
        self.poll_update();
        self.poll_git(&ctx);
        self.handle_drops(&ctx);
        if self.dialog.is_none() {
            self.handle_keys(&ctx);
        }
        self.update_preview();
        self.draw(ui);
        crate::window::resize_edges(&ctx);
        self.run_shot(&ctx);
    }
}

fn write_bmp(path: &Path, img: &egui::ColorImage) -> std::io::Result<()> {
    let (w, h) = (img.resolution()[0] as u32, img.resolution()[1] as u32);
    let mut out = Vec::with_capacity((54 + w * h * 4) as usize);
    let size: u32 = 54 + w * h * 4;
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for p in img.pixels() {
        out.extend_from_slice(&[p.b(), p.g(), p.r(), 255]);
    }
    std::fs::write(path, out)
}

pub fn address_of(path: &Option<PathBuf>) -> String {
    path.as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Dieser PC".into())
}

pub fn resolve_address(text: &str) -> Option<String> {
    if text.starts_with('%') {
        let end = text[1..].find('%')? + 1;
        let var = std::env::var(&text[1..end]).ok()?;
        return Some(format!("{var}{}", &text[end + 1..]));
    }
    let text = text.replace('/', "\\");
    if text.len() == 2 && text.ends_with(':') {
        return Some(format!("{text}\\"));
    }
    Some(text)
}

pub fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

pub fn display_name(p: &Path) -> String {
    file_name(p)
}

pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut n = String::new();
                    while let Some(ch) = it.peek().copied().filter(char::is_ascii_digit) {
                        n.push(ch);
                        it.next();
                    }
                    n
                };
                let (n1, n2) = (take(&mut x), take(&mut y));
                let (t1, t2) = (n1.trim_start_matches('0'), n2.trim_start_matches('0'));
                let o = t1.len().cmp(&t2.len()).then_with(|| t1.cmp(t2));
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

pub fn known_places(onedrive: bool) -> Vec<(String, PathBuf)> {
    let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (label, sub) in [
        ("Desktop", "Desktop"),
        ("Dokumente", "Documents"),
        ("Downloads", "Downloads"),
        ("Bilder", "Pictures"),
        ("Musik", "Music"),
        ("Videos", "Videos"),
    ] {
        let onedrive = home.join("OneDrive").join(sub);
        let local = home.join(sub);
        if onedrive.is_dir() {
            out.push((label.to_string(), onedrive));
        } else if local.is_dir() {
            out.push((label.to_string(), local));
        }
    }
    out.push(("Benutzerordner".into(), home));
    if onedrive {
        for root in fsops::onedrive_roots() {
            let label = root.file_name().map_or("OneDrive".into(), |n| n.to_string_lossy().into_owned());
            out.push((label, root));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> Item {
        Item {
            name: name.into(),
            path: PathBuf::from(format!("C:\\x\\{name}")),
            is_dir: false,
            size: 0,
            modified: None,
            hidden: false,
            drive: None,
        }
    }

    #[test]
    fn natural_sort() {
        let mut v = vec!["Clip10", "clip2", "Clip1", "a"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, vec!["a", "Clip1", "clip2", "Clip10"]);
    }

    #[test]
    fn thousands_sep() {
        assert_eq!(thousands(1234567), "1.234.567");
        assert_eq!(thousands(12), "12");
    }

    #[test]
    fn address() {
        assert_eq!(resolve_address("D:").as_deref(), Some("D:\\"));
        assert_eq!(resolve_address("\\\\nas\\share").as_deref(), Some("\\\\nas\\share"));
    }

    #[test]
    fn selection_ctrl_shift() {
        let mut t = Tab::new(Some(PathBuf::from("C:\\x")));
        t.items = ["a", "b", "c", "d"].iter().map(|n| item(n)).collect();
        t.resort(false);
        t.click(0, false, false);
        t.click(2, false, true);
        assert_eq!(t.selected_paths().len(), 3);
        t.click(1, true, false);
        assert_eq!(t.selected_paths().len(), 2);
        t.click(3, false, false);
        assert_eq!(t.selected_paths(), vec![PathBuf::from("C:\\x\\d")]);
    }
}
