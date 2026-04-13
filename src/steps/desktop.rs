use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

#[derive(Default)]
pub struct DesktopState {
    pub selected: Option<String>,
    pub options: Vec<String>,
}

impl DesktopState {
    pub fn new() -> Self {
        Self {
            options: vec![
                "DefneUI".to_string(),
                "KDE Plasma".to_string(),
                "GNOME".to_string(),
                "i3".to_string(),
            ],
            selected: None,
        }
    }
}

pub fn render(state: &DesktopState, f: &mut Frame, area: Rect) {
    let block = Block::default()
        .title("Desktop Selection")
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let items: Vec<ListItem> = state
        .options
        .iter()
        .map(|d| ListItem::new(d.clone()))
        .collect();
    let list = List::new(items).block(
        Block::default()
            .title("Available Desktops")
            .borders(Borders::ALL),
    );
    f.render_widget(list, inner);
}

pub fn handle_input(state: &mut DesktopState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('1') => {
            state.selected = Some(state.options[0].clone());
            true
        }
        KeyCode::Char('2') => {
            state.selected = Some(state.options[1].clone());
            true
        }
        KeyCode::Char('3') => {
            state.selected = Some(state.options[2].clone());
            true
        }
        KeyCode::Char('4') => {
            state.selected = Some(state.options[3].clone());
            true
        }
        _ => false,
    }
}
