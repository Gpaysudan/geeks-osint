use crate::tui::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_key(app: &mut App, key: KeyEvent) {
    match app.input_mode {
        InputMode::Searching => match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                app.input_mode = InputMode::Normal;
            }
            KeyCode::Backspace => {
                app.search_query.pop();
                app.rebuild_visible();
            }
            KeyCode::Char(c) => {
                app.search_query.push(c);
                app.rebuild_visible();
            }
            _ => {}
        },
        InputMode::Normal => match key.code {
            KeyCode::Char('q') => app.should_quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.should_quit = true
            }
            KeyCode::Down | KeyCode::Char('j') => app.next(),
            KeyCode::Up | KeyCode::Char('k') => app.previous(),
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => app.activate_selected(),
            KeyCode::Left | KeyCode::Char('h') => {
                if let Some(item) = app.selected_node().cloned() {
                    if item.node.is_folder() && app.expanded_folders.contains(&item.id) {
                        app.expanded_folders.remove(&item.id);
                        app.rebuild_visible();
                    }
                }
            }
            KeyCode::Char('/') => {
                app.input_mode = InputMode::Searching;
                app.status_message = "وضع البحث الحي — اضغط Enter أو Esc للإنهاء".to_string();
            }
            KeyCode::Char('f') => app.toggle_favorite(),
            KeyCode::Char('y') => app.copy_url(),
            KeyCode::Tab => app.cycle_filter(),
            KeyCode::Char('t') => app.toggle_theme(),
            KeyCode::Esc => {
                if !app.search_query.is_empty() {
                    app.search_query.clear();
                    app.rebuild_visible();
                    app.status_message = "تم مسح البحث / Search cleared".to_string();
                }
            }
            _ => {}
        },
    }
}
