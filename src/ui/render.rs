use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::Paragraph,
    Frame,
};

use super::mascot::{frame_index_from_angle, FRAMES};

pub fn render(frame: &mut Frame, angle: f64) {
    let [title_area, mascot_area, footer_area] = split_layout(frame.area());

    let title = Paragraph::new("~ wiggly ~")
        .style(
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    frame.render_widget(title, title_area);

    let mascot_frame_index = frame_index_from_angle(angle);
    let mascot_text = Text::from(FRAMES[mascot_frame_index]);
    let mascot = Paragraph::new(mascot_text)
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);
    frame.render_widget(mascot, mascot_area);

    let footer_lines = vec![
        Line::from("Press 'q' to quit").style(Style::default().fg(Color::DarkGray)),
        Line::from("Wiggling your mouse...").style(Style::default().fg(Color::Gray)),
    ];
    let footer = Paragraph::new(footer_lines).alignment(Alignment::Center);
    frame.render_widget(footer, footer_area);
}

fn split_layout(area: Rect) -> [Rect; 3] {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(6),
        Constraint::Length(2),
    ])
    .split(area);

    [chunks[0], chunks[1], chunks[2]]
}
