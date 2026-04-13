use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

#[derive(Default)]
pub struct EncryptState {
    pub enabled: bool,
    pub password: String,
}

impl EncryptState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn render(state: &EncryptState, f: &mut Frame, area: Rect) {
    let block = Block::default().title("Encryption").borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let text = Paragraph::new(format!(
        "Encryption: {}\nPress 'e' to toggle encryption",
        if state.enabled { "Enabled" } else { "Disabled" }
    ));
    f.render_widget(text, inner);
}

pub fn handle_input(state: &mut EncryptState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('e') => {
            state.enabled = !state.enabled;
            true
        }
        _ => false,
    }
}
