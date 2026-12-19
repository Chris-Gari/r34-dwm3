use crate::styles::BORDER_STYLE;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Block;

pub fn render_details_panel(frame: &mut Frame, area: Rect) {
    let details_panel: Block<'_> = Block::bordered().border_style(BORDER_STYLE);
    frame.render_widget(details_panel, area);
}
