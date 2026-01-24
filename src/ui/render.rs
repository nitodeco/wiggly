use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::strings::{UI_QUIT_INSTRUCTION, UI_STATUS_WIGGLING, UI_TITLE};

const BORDER_GRAY: Color = Color::Rgb(100, 100, 100);

pub fn render(frame: &mut Frame) {
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER_GRAY));

    let inner_area = outer_block.inner(frame.area());
    frame.render_widget(outer_block, frame.area());

    let [title_area, _, footer_area] = split_layout(inner_area);

    let title = Paragraph::new(UI_TITLE)
        .style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    frame.render_widget(title, title_area);

    let footer_lines = vec![
        Line::from(UI_QUIT_INSTRUCTION).style(Style::default().fg(Color::DarkGray)),
        Line::from(UI_STATUS_WIGGLING).style(Style::default().fg(Color::Gray)),
    ];
    let footer = Paragraph::new(footer_lines).alignment(Alignment::Center);
    frame.render_widget(footer, footer_area);
}

pub fn split_layout(area: Rect) -> [Rect; 3] {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(12),
        Constraint::Length(2),
    ])
    .split(area);

    chunks
        .as_ref()
        .try_into()
        .expect("layout produces 3 chunks")
}
