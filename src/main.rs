mod controls;
mod core;
mod details;
mod navigation;
mod styles;

use styles::get_app_layout;

use color_eyre::{Result};
use core::config::Config;
use crossterm::event::{self, KeyCode};
use details::render_details_panel;
use navigation::render_nav_panel;

use ratatui::widgets::ListState;
use ratatui::{DefaultTerminal, Frame};
fn main() -> Result<()> {
    color_eyre::install()?;
    // ratatui::run(app)?;
    let config = Config::new();

    match config {
        Ok(config) => {
            dbg!(config);
        }
        Err(err) => {
            eprintln!("{}", err)
        }
    }

    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut nav_state = ListState::default().with_selected(Some(0));

    'main: loop {
        terminal.draw(|frame| render(frame, &mut nav_state))?;
        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Down => nav_state.select_next(),
                KeyCode::Up => nav_state.select_previous(),
                KeyCode::Enter => controls::enter(nav_state.selected()),
                KeyCode::Char('q') | KeyCode::Esc => break 'main Ok(()),
                _ => {}
            }
        }
    }
}

fn render(frame: &mut Frame, nav_state: &mut ListState) {
    let layout = get_app_layout(frame.area());
    render_nav_panel(frame, nav_state, layout[0]);
    render_details_panel(frame, layout[1]);
}
