use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;

pub const BORDER_STYLE: Style = Style::new().green();

pub fn get_app_layout(area: Rect) -> std::rc::Rc<[Rect]> {
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(area)
}
