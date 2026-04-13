use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

#[derive(Default)]
pub struct WifiState {
    pub ssid: String,
    pub password: String,
    pub connected: bool,
    pub selected_network: Option<usize>,
}

impl WifiState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn render(state: &WifiState, f: &mut Frame, area: Rect) {
    let block = Block::default()
        .title("WiFi Connection")
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if state.connected {
        let text =
            Paragraph::new("Connected to network!").block(Block::default().borders(Borders::NONE));
        f.render_widget(text, inner);
    } else {
        let networks = vec![
            ListItem::new("Network 1"),
            ListItem::new("Network 2"),
            ListItem::new("Network 3"),
        ];
        let list = List::new(networks).block(
            Block::default()
                .title("Available Networks")
                .borders(Borders::ALL),
        );
        f.render_widget(list, inner);
    }
}

pub fn handle_input(state: &mut WifiState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('c') => {
            state.connected = true;
            true
        }
        _ => false,
    }
}
