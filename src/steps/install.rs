use crossterm::event::KeyEvent;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Gauge},
    Frame,
};

#[derive(Default)]
pub struct InstallState {
    pub progress: u16,
    pub status: String,
    pub complete: bool,
}

impl InstallState {
    pub fn new() -> Self {
        Self {
            progress: 0,
            status: "Ready to install".to_string(),
            complete: false,
        }
    }
}

pub fn render(state: &InstallState, f: &mut Frame, area: Rect) {
    let block = Block::default().title("Installation").borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let gauge = Gauge::default()
        .percent(state.progress)
        .label(state.status.clone());
    f.render_widget(gauge, inner);
}

pub fn handle_input(state: &mut InstallState, key: &KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char('i') => {
            if !state.complete {
                state.progress = if state.progress < 100 {
                    state.progress + 10
                } else {
                    100
                };
                state.status = format!("Installing... {}%", state.progress);
                if state.progress >= 100 {
                    state.complete = true;
                    state.status = "Installation complete!".to_string();
                }
            }
            true
        }
        _ => false,
    }
}
