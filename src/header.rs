use chrono::Local;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    text::{Line, Span},
    widgets::Widget,
};

pub fn render_header(area: Rect, buf: &mut Buffer) {
    let now = Local::now();
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(area);

    let columns =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[0]);

    let username = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string());

    Line::from("─".repeat(area.width as usize))
        .fg(Color::DarkGray)
        .render(rows[1], buf);

    Line::from(vec![
        Span::raw("RHAND ").fg(Color::Magenta).bold(),
        Span::raw(username),
    ])
    .render(columns[0], buf);

    Line::from(vec![
        Span::raw(now.format("%A, %d %B").to_string()),
        Span::raw(" │ "),
        Span::raw(now.format("%H:%M:%S").to_string()).fg(Color::Green),
    ])
    .right_aligned()
    .render(columns[1], buf);

    // let date = now.format("%d.%m.%Y").to_string();
}
