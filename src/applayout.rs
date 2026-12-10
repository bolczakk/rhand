use ratatui::layout::{Constraint, Direction, Layout, Rect};

#[derive(Debug)]
pub struct AppLayout {
    pub sys_info: Rect,
    pub weather: Rect,
    pub todolist: Rect,
    pub projects: Rect,
    pub console: Rect,
}

impl AppLayout {
    pub fn new(area: Rect) -> Self {
        let main_columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
            .split(area);

        let right_rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(10), Constraint::Min(0)])
            .split(main_columns[1]);

        let left_rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(16), Constraint::Min(0)])
            .split(main_columns[0]);

        let right_top_cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(right_rows[0]);

        Self {
            sys_info: left_rows[0],
            weather: right_top_cols[0],
            todolist: right_top_cols[1],
            projects: left_rows[1],
            console: right_rows[1],
        }
    }
}
