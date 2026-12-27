use crate::tui::app::{App, InputMode};
use crate::tui::theme::Theme;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let theme = if app.config.dark_mode {
        Theme::dark()
    } else {
        Theme::light()
    };

    let size = frame.area();
    let outer = Block::default().style(Style::default().bg(theme.bg).fg(theme.fg));
    frame.render_widget(outer, size);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Live search & filter bar
            Constraint::Min(8),    // Main content
            Constraint::Length(2), // Footer
        ])
        .split(size);

    // 1. Header
    let header_text = Line::from(vec![
        Span::styled(
            " ◈ Geeks OSINT ",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("v{} ", env!("CARGO_PKG_VERSION")),
            Style::default().fg(theme.muted),
        ),
        Span::raw("│ "),
        Span::styled(
            format!("Tools: {} ", app.meta.total_tools),
            Style::default().fg(theme.tool),
        ),
        Span::raw("│ "),
        Span::styled(
            format!("Updated: {} ({})", app.meta.last_updated, app.meta.source),
            Style::default().fg(theme.muted),
        ),
    ]);
    let header = Paragraph::new(header_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border)),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Search & Filter bar
    let search_border = if app.input_mode == InputMode::Searching {
        theme.accent
    } else {
        theme.border
    };
    let search_text = Line::from(vec![
        Span::styled(" 🔍 ", Style::default().fg(theme.accent)),
        Span::raw(if app.search_query.is_empty() && app.input_mode == InputMode::Normal {
            "اضغط / للبحث الفوري... (Press / to search)"
        } else {
            &app.search_query
        }),
        Span::raw("   "),
        Span::styled(
            format!(" [Filter: {}] ", app.filter_mode.label()),
            Style::default()
                .fg(theme.folder)
                .add_modifier(Modifier::BOLD),
        ),
    ]);
    let search_box = Paragraph::new(search_text).block(
        Block::default()
            .title(" Live Search ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(search_border)),
    );
    frame.render_widget(search_box, chunks[1]);

    // 3. Main Split: Tree (left) + Details (right)
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(chunks[2]);

    // Tree List
    let items: Vec<ListItem> = app
        .visible_nodes
        .iter()
        .map(|item| {
            let indent = "  ".repeat(if app.search_query.is_empty() {
                item.depth
            } else {
                0
            });
            let (icon, color) = if item.node.is_folder() {
                if app.expanded_folders.contains(&item.id) {
                    ("▾ 📁 ", theme.folder)
                } else {
                    ("▸ 📁 ", theme.folder)
                }
            } else {
                ("• ", theme.tool)
            };

            let mut spans = vec![
                Span::raw(indent),
                Span::styled(icon, Style::default().fg(color)),
                Span::styled(&item.node.name, Style::default().fg(color)),
            ];

            if !item.node.is_folder() && app.config.is_favorite(&item.id) {
                spans.push(Span::styled(" ★", Style::default().fg(theme.fav)));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(format!(" Explorer ({}) ", app.visible_nodes.len()))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border)),
        )
        .highlight_style(theme.selected_style())
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, body_chunks[0], &mut app.list_state);

    // Details Panel
    let mut details_lines = Vec::new();
    if let Some(sel) = app.selected_node() {
        let n = &sel.node;
        details_lines.push(Line::from(vec![Span::styled(
            &n.name,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]));
        if !sel.category_path.is_empty() {
            details_lines.push(Line::from(vec![
                Span::styled("Path: ", Style::default().fg(theme.muted)),
                Span::raw(&sel.category_path),
            ]));
        }
        details_lines.push(Line::from(""));

        let badges = n.badges();
        if !badges.is_empty() {
            let mut bspans = vec![Span::styled("Tags: ", Style::default().fg(theme.muted))];
            for b in badges {
                let c = match b {
                    "(T)" => theme.local_badge,
                    "(R)" => theme.reg_badge,
                    "(D)" => theme.dork_badge,
                    _ => theme.folder,
                };
                bspans.push(Span::styled(
                    format!("{} ", b),
                    Style::default().fg(c).add_modifier(Modifier::BOLD),
                ));
            }
            details_lines.push(Line::from(bspans));
        }

        if let Some(url) = &n.url {
            details_lines.push(Line::from(vec![
                Span::styled("URL: ", Style::default().fg(theme.muted)),
                Span::styled(url, Style::default().fg(theme.accent)),
            ]));
        }
        if let Some(desc) = &n.description {
            details_lines.push(Line::from(""));
            details_lines.push(Line::from(vec![
                Span::styled("Description: ", Style::default().fg(theme.muted)),
                Span::raw(desc),
            ]));
        }
        if let Some(p) = &n.pricing {
            details_lines.push(Line::from(vec![
                Span::styled("Pricing: ", Style::default().fg(theme.muted)),
                Span::raw(p),
            ]));
        }
        if let Some(s) = &n.status {
            details_lines.push(Line::from(vec![
                Span::styled("Status: ", Style::default().fg(theme.muted)),
                Span::raw(s),
            ]));
        }
        if let Some(bf) = &n.best_for {
            details_lines.push(Line::from(vec![
                Span::styled("Best For: ", Style::default().fg(theme.muted)),
                Span::raw(bf),
            ]));
        }
        if let Some(inp) = &n.input {
            details_lines.push(Line::from(vec![
                Span::styled("Input: ", Style::default().fg(theme.muted)),
                Span::raw(inp),
            ]));
        }
        if let Some(out) = &n.output {
            details_lines.push(Line::from(vec![
                Span::styled("Output: ", Style::default().fg(theme.muted)),
                Span::raw(out),
            ]));
        }
        if let Some(opsec) = &n.opsec {
            details_lines.push(Line::from(vec![
                Span::styled("OPSEC: ", Style::default().fg(theme.muted)),
                Span::styled(opsec, Style::default().fg(theme.reg_badge)),
            ]));
        }
        if let Some(note) = &n.opsec_note {
            details_lines.push(Line::from(vec![
                Span::styled("OPSEC Note: ", Style::default().fg(theme.muted)),
                Span::raw(note),
            ]));
        }
        if let Some(inst) = &n.local_install {
            details_lines.push(Line::from(vec![
                Span::styled("Install: ", Style::default().fg(theme.muted)),
                Span::styled(inst, Style::default().fg(theme.local_badge)),
            ]));
        }
        if let Some(dork) = &n.google_dork {
            details_lines.push(Line::from(vec![
                Span::styled("Dork: ", Style::default().fg(theme.muted)),
                Span::styled(dork, Style::default().fg(theme.dork_badge)),
            ]));
        }
    } else {
        details_lines.push(Line::from("لا توجد عناصر مطابقة / No items found."));
    }

    let details = Paragraph::new(details_lines)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" Details ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border)),
        );
    frame.render_widget(details, body_chunks[1]);

    // 4. Footer
    let footer_lines = vec![
        Line::from(Span::styled(
            format!(" {} ", app.status_message),
            Style::default().fg(theme.accent),
        )),
        Line::from(Span::styled(
            " ↑↓/jk: Navigate  Enter/→: Open/Toggle  /: Search  Tab: Filter  f: Fav  y: Copy URL  t: Theme  q: Quit ",
            Style::default().fg(theme.muted),
        )),
    ];
    frame.render_widget(Paragraph::new(footer_lines), chunks[3]);
}
