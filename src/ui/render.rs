use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::strings::{UI_QUIT_INSTRUCTION, UI_STATUS_WIGGLING, UI_TIME_REMAINING_LABEL, UI_TITLE};

const BORDER_GRAY: Color = Color::Rgb(100, 100, 100);

pub fn render(frame: &mut Frame, remaining_duration: Option<Duration>) {
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER_GRAY));

    let inner_area = outer_block.inner(frame.area());
    frame.render_widget(outer_block, frame.area());

    let footer_height: u16 = if remaining_duration.is_some() { 3 } else { 2 };
    let [title_area, _, footer_area] = split_layout(inner_area, footer_height);

    let title = Paragraph::new(UI_TITLE)
        .style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    frame.render_widget(title, title_area);

    let mut footer_lines = vec![
        Line::from(UI_QUIT_INSTRUCTION).style(Style::default().fg(Color::DarkGray)),
        Line::from(UI_STATUS_WIGGLING).style(Style::default().fg(Color::Gray)),
    ];
    if let Some(remaining_duration) = remaining_duration {
        let remaining_text = format_remaining_duration(remaining_duration);
        footer_lines.push(
            Line::from(format!("{UI_TIME_REMAINING_LABEL} {remaining_text}"))
                .style(Style::default().fg(Color::Gray)),
        );
    }
    let footer = Paragraph::new(footer_lines).alignment(Alignment::Center);
    frame.render_widget(footer, footer_area);
}

fn format_remaining_duration(remaining_duration: Duration) -> String {
    let total_seconds = remaining_duration.as_secs();

    if total_seconds >= 3600 {
        let hours_value = total_seconds / 3600;
        let minutes_value = (total_seconds % 3600) / 60;
        format!("{hours_value}h {minutes_value:02}m")
    } else if total_seconds >= 60 {
        let minutes_value = total_seconds / 60;
        let seconds_value = total_seconds % 60;
        format!("{minutes_value}m {seconds_value:02}s")
    } else {
        format!("{total_seconds}s")
    }
}

pub fn split_layout(area: Rect, footer_height: u16) -> [Rect; 3] {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(12),
        Constraint::Length(footer_height),
    ])
    .split(area);

    chunks
        .as_ref()
        .try_into()
        .expect("layout produces 3 chunks")
}
