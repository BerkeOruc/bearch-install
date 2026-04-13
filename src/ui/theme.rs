use ratatui::style::Color;

pub struct Theme;

impl Theme {
    pub fn primary() -> Color {
        Color::Cyan
    }

    pub fn secondary() -> Color {
        Color::Magenta
    }

    pub fn success() -> Color {
        Color::Green
    }

    pub fn error() -> Color {
        Color::Red
    }

    pub fn warning() -> Color {
        Color::Yellow
    }

    pub fn background() -> Color {
        Color::Black
    }

    pub fn foreground() -> Color {
        Color::White
    }
}
