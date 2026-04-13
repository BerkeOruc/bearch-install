use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

#[derive(Default)]
pub struct UserState {
    pub username: String,
    pub password: String,
    pub hostname: String,
    pub is_root: bool,
}

impl UserState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn render(state: &UserState, f: &mut Frame, area: Rect) {
    let block = Block::default()
        .title("User Creation")
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let text = Paragraph::new(format!(
        "Username: {}\nHostname: {}\nRoot: {}",
        state.username,
        state.hostname,
        if state.is_root { "Yes" } else { "No" }
    ));
    f.render_widget(text, inner);
}

pub fn handle_input(state: &mut UserState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('r') => {
            state.is_root = !state.is_root;
            true
        }
        _ => false,
    }
}
