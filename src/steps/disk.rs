use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

#[derive(Default)]
pub struct DiskState {
    pub selected_disk: Option<String>,
    pub disks: Vec<String>,
}

impl DiskState {
    pub fn new() -> Self {
        Self {
            disks: vec![
                "/dev/sda - 500GB".to_string(),
                "/dev/nvme0n1 - 1TB".to_string(),
            ],
            selected_disk: None,
        }
    }
}

pub fn render(state: &DiskState, f: &mut Frame, area: Rect) {
    let block = Block::default()
        .title("Disk Selection")
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let items: Vec<ListItem> = state
        .disks
        .iter()
        .map(|d| ListItem::new(d.clone()))
        .collect();
    let list = List::new(items).block(
        Block::default()
            .title("Available Disks")
            .borders(Borders::ALL),
    );
    f.render_widget(list, inner);
}

pub fn handle_input(state: &mut DiskState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('s') => {
            if !state.disks.is_empty() {
                state.selected_disk = Some(state.disks[0].clone());
            }
            true
        }
        _ => false,
    }
}
