use crate::controls::Actions;
use crate::styles::{BORDER_STYLE};

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::widgets::{Block, Padding};
use ratatui::widgets::{List, ListDirection, ListState};

pub fn render_nav_panel(frame: &mut Frame, nav_state: &mut ListState, area: Rect) {
    let navigation_panel = Block::bordered()
        .title("R34-DWM2")
        .border_style(BORDER_STYLE)
        .padding(Padding {
            left: 1,
            right: 1,
            top: 1,
            bottom: 1,
        });
    let navigation_controls = List::new(Actions::actions_str())
        .direction(ListDirection::TopToBottom)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");
    let navigation_panel_area = navigation_panel.inner(area);
    frame.render_widget(navigation_panel, area);
    frame.render_stateful_widget(navigation_controls, navigation_panel_area, nav_state);
}
