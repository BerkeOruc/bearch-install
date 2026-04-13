use crate::app::App;
use crate::steps::{desktop, disk, encrypt, install, user, wifi, Step};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(app: &App, f: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.size());

    let header = Block::default().borders(Borders::ALL).title(format!(
        "BearchInstall - Step {}/7",
        app.current_step.index()
    ));
    f.render_widget(header, chunks[0]);

    match &app.current_step {
        Step::Wifi => {
            let state = wifi::WifiState::new();
            wifi::render(&state, f, chunks[1]);
        }
        Step::User => {
            let state = user::UserState::new();
            user::render(&state, f, chunks[1]);
        }
        Step::Disk => {
            let state = disk::DiskState::new();
            disk::render(&state, f, chunks[1]);
        }
        Step::Encryption => {
            let state = encrypt::EncryptState::new();
            encrypt::render(&state, f, chunks[1]);
        }
        Step::Desktop => {
            let state = desktop::DesktopState::new();
            desktop::render(&state, f, chunks[1]);
        }
        Step::Install => {
            let state = install::InstallState::new();
            install::render(&state, f, chunks[1]);
        }
        Step::PostInstall => {
            let block = Block::default().title("Post-install").borders(Borders::ALL);
            let inner = block.inner(chunks[1]);
            f.render_widget(block, chunks[1]);
            let text = Paragraph::new("Installation complete! Press q to exit.");
            f.render_widget(text, inner);
        }
    }

    let footer = Block::default()
        .borders(Borders::ALL)
        .title("Controls: j=next k=previous Enter=select q=quit");
    f.render_widget(footer, chunks[2]);
}
