use ratatui::layout::{Constraint, Direction, Layout, Rect};

#[derive(Debug)]
pub struct AppLayout {
    pub sys_info: Rect,
    pub cpu: Rect,
    pub ram: Rect,
    pub weather: Rect,
    pub projects: Rect,
    pub console: Rect,
}

impl AppLayout {
    pub fn new(area: Rect) -> Self {
        let main_columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
            .split(area);

        let left_rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(10),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .split(main_columns[0]);

        let right_rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(10), Constraint::Min(0)])
            .split(main_columns[1]);

        Self {
            sys_info: left_rows[0],
            cpu: left_rows[1],
            ram: left_rows[2],
            weather: left_rows[3],
            projects: right_rows[0],
            console: right_rows[1],
        }
    }
}
