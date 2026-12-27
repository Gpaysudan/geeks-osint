use crate::config::AppConfig;
use crate::data::flatten_all;
use crate::models::{DatasetMeta, FlatNode, OsintNode};
use crate::search::{filter_nodes, FilterMode};
use ratatui::widgets::ListState;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Searching,
}

pub struct App {
    pub root: OsintNode,
    pub meta: DatasetMeta,
    pub config: AppConfig,
    pub all_nodes: Vec<FlatNode>,
    pub visible_nodes: Vec<FlatNode>,
    pub expanded_folders: HashSet<String>,
    pub list_state: ListState,
    pub input_mode: InputMode,
    pub search_query: String,
    pub filter_mode: FilterMode,
    pub status_message: String,
    pub should_quit: bool,
}

impl App {
    pub fn new(root: OsintNode, meta: DatasetMeta, config: AppConfig) -> Self {
        let all_nodes = flatten_all(&root);
        let mut expanded_folders = HashSet::new();
        // Expand top-level categories by default
        if let Some(children) = &root.children {
            for c in children {
                expanded_folders.insert(c.name.clone());
            }
        }

        let mut app = Self {
            root,
            meta,
            config,
            all_nodes,
            visible_nodes: Vec::new(),
            expanded_folders,
            list_state: ListState::default(),
            input_mode: InputMode::Normal,
            search_query: String::new(),
            filter_mode: FilterMode::All,
            status_message: "جاهز | Ready — اضغط / للبحث أو ? للمساعدة".to_string(),
            should_quit: false,
        };
        app.rebuild_visible();
        if !app.visible_nodes.is_empty() {
            app.list_state.select(Some(0));
        }
        app
    }

    pub fn rebuild_visible(&mut self) {
        if !self.search_query.trim().is_empty() || self.filter_mode != FilterMode::All {
            self.visible_nodes = filter_nodes(
                &self.all_nodes,
                &self.search_query,
                self.filter_mode,
                &self.config.favorites,
            );
        } else {
            let mut out = Vec::new();
            if let Some(children) = &self.root.children {
                for child in children {
                    self.collect_expanded(child, 0, "", &mut out);
                }
            }
            self.visible_nodes = out;
        }

        let len = self.visible_nodes.len();
        if len == 0 {
            self.list_state.select(None);
        } else if let Some(sel) = self.list_state.selected() {
            if sel >= len {
                self.list_state.select(Some(len - 1));
            }
        } else {
            self.list_state.select(Some(0));
        }
    }

    fn collect_expanded(
        &self,
        node: &OsintNode,
        depth: usize,
        parent_path: &str,
        out: &mut Vec<FlatNode>,
    ) {
        let id = if parent_path.is_empty() {
            node.name.clone()
        } else {
            format!("{} > {}", parent_path, node.name)
        };
        out.push(FlatNode {
            id: id.clone(),
            depth,
            category_path: parent_path.to_string(),
            node: node.clone(),
        });
        if node.is_folder() && self.expanded_folders.contains(&id) {
            if let Some(children) = &node.children {
                for child in children {
                    self.collect_expanded(child, depth + 1, &id, out);
                }
            }
        }
    }

    pub fn selected_node(&self) -> Option<&FlatNode> {
        self.list_state
            .selected()
            .and_then(|i| self.visible_nodes.get(i))
    }

    pub fn next(&mut self) {
        if self.visible_nodes.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => (i + 1) % self.visible_nodes.len(),
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.visible_nodes.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.visible_nodes.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn activate_selected(&mut self) {
        let Some(item) = self.selected_node().cloned() else {
            return;
        };
        if item.node.is_folder() {
            if self.expanded_folders.contains(&item.id) {
                self.expanded_folders.remove(&item.id);
            } else {
                self.expanded_folders.insert(item.id);
            }
            self.rebuild_visible();
        } else if let Some(url) = &item.node.url {
            match open::that(url) {
                Ok(_) => self.status_message = format!("تم الفتح / Opened: {}", item.node.name),
                Err(e) => self.status_message = format!("خطأ فتح الرابط / Error: {}", e),
            }
        }
    }

    pub fn toggle_favorite(&mut self) {
        let Some(item) = self.selected_node().cloned() else {
            return;
        };
        if item.node.is_folder() {
            return;
        }
        let added = self.config.toggle_favorite(&item.id);
        let _ = self.config.save();
        self.status_message = if added {
            format!("★ تمت الإضافة للمفضلة: {}", item.node.name)
        } else {
            format!("تمت الإزالة من المفضلة: {}", item.node.name)
        };
        if self.filter_mode == FilterMode::Favorites {
            self.rebuild_visible();
        }
    }

    pub fn copy_url(&mut self) {
        let Some(item) = self.selected_node().cloned() else {
            return;
        };
        let Some(url) = item.node.url else {
            self.status_message = "لا يوجد رابط للنسخ / No URL".to_string();
            return;
        };
        #[cfg(not(target_os = "android"))]
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(url.clone())) {
            Ok(_) => self.status_message = format!("تم نسخ الرابط / Copied: {}", url),
            Err(_) => {
                self.status_message = format!("تعذر الوصول للحافظة (Clipboard) | URL: {}", url)
            }
        }
        #[cfg(target_os = "android")]
        {
            self.status_message = format!("Termux/Android URL: {}", url);
        }
    }

    pub fn cycle_filter(&mut self) {
        self.filter_mode = self.filter_mode.next();
        self.status_message = format!("الفلتر / Filter: {}", self.filter_mode.label());
        self.rebuild_visible();
    }

    pub fn toggle_theme(&mut self) {
        self.config.dark_mode = !self.config.dark_mode;
        let _ = self.config.save();
        self.status_message = if self.config.dark_mode {
            "الوضع الداكن / Dark mode".to_string()
        } else {
            "الوضع الفاتح / Light mode".to_string()
        };
    }
}
