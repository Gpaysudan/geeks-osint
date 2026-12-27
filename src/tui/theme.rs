use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone)]
pub struct Theme {
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub folder: Color,
    pub tool: Color,
    pub local_badge: Color,
    pub reg_badge: Color,
    pub dork_badge: Color,
    pub fav: Color,
    pub border: Color,
    pub highlight_bg: Color,
    pub muted: Color,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg: Color::Rgb(18, 20, 28),
            fg: Color::Rgb(220, 224, 232),
            accent: Color::Rgb(97, 175, 239),
            folder: Color::Rgb(229, 192, 123),
            tool: Color::Rgb(152, 195, 121),
            local_badge: Color::Rgb(86, 182, 194),
            reg_badge: Color::Rgb(224, 108, 117),
            dork_badge: Color::Rgb(198, 120, 221),
            fav: Color::Rgb(255, 215, 0),
            border: Color::Rgb(62, 68, 82),
            highlight_bg: Color::Rgb(44, 50, 64),
            muted: Color::Rgb(130, 138, 154),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color::Rgb(248, 249, 251),
            fg: Color::Rgb(36, 41, 47),
            accent: Color::Rgb(9, 105, 218),
            folder: Color::Rgb(154, 103, 0),
            tool: Color::Rgb(26, 127, 55),
            local_badge: Color::Rgb(17, 99, 114),
            reg_badge: Color::Rgb(207, 34, 46),
            dork_badge: Color::Rgb(130, 80, 223),
            fav: Color::Rgb(191, 135, 0),
            border: Color::Rgb(208, 215, 222),
            highlight_bg: Color::Rgb(220, 230, 245),
            muted: Color::Rgb(101, 109, 118),
        }
    }

    pub fn header_style(&self) -> Style {
        Style::default()
            .bg(self.highlight_bg)
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn selected_style(&self) -> Style {
        Style::default()
            .bg(self.highlight_bg)
            .fg(self.fg)
            .add_modifier(Modifier::BOLD)
    }
}
