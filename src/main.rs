mod actions;
mod controller;
mod core;
mod details;
mod navigation;
mod styles;

use styles::get_app_layout;

use crate::controller::Controller;
use color_eyre::Result;
use core::api::Backend;
use core::config::Config;
use crossterm::event::{self, KeyCode};
use details::render_details_panel;
use navigation::render_nav_panel;

use ratatui::widgets::ListState;
use ratatui::{DefaultTerminal, Frame};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let config = Config::new()?;
    let backend: Backend = core::api::Backend::new(&config).await?;
    ratatui::run(|t: &mut DefaultTerminal| app(t, &backend))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, backend: &Backend) -> std::io::Result<()> {
    let mut nav_state = ListState::default().with_selected(Some(0));
    let controller: &Controller = &Controller::new(backend);

    'main: loop {
        terminal.draw(|frame| render(frame, &mut nav_state))?;
        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Down => nav_state.select_next(),
                KeyCode::Up => nav_state.select_previous(),
                KeyCode::Enter => controller.enter(nav_state.selected()),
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
