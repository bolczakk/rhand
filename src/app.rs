use crate::applayout::AppLayout;
use crate::header::render_header;
use crate::sysinfo::SystemState;
use crate::todo::Todo;
use crate::weather::WeatherWidget;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, Gauge, Padding, Paragraph, Widget},
};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::{io, time::SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Proj {
    Rust,
    C,
    Cpp,
    React,
    Python,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveWindow {
    Todo,
    Projects,
    Console,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Menu,
    Input,
}

impl Proj {
    const ALL: [Proj; 5] = [Proj::Rust, Proj::C, Proj::Cpp, Proj::React, Proj::Python];
    pub fn next(self) -> Self {
        match self {
            Proj::Rust => Proj::C,
            Proj::C => Proj::Cpp,
            Proj::Cpp => Proj::React,
            Proj::React => Proj::Python,
            Proj::Python => Proj::Rust,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Proj::Rust => Proj::Python,
            Proj::C => Proj::Rust,
            Proj::Cpp => Proj::C,
            Proj::React => Proj::Cpp,
            Proj::Python => Proj::React,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Proj::Rust => "Rust",
            Proj::C => "C",
            Proj::Cpp => "C++",
            Proj::React => "React",
            Proj::Python => "Python",
        }
    }
}

#[derive(Debug)]
pub struct App {
    exit: bool,
    system: SystemState,
    choice: Option<Proj>,
    weather: WeatherWidget,
    todolist: Todo,
    mode: Mode,
    input: String,
    console_lines: Vec<String>,
    active_window: ActiveWindow,
    tx: Sender<String>,
    rx: Receiver<String>,
}

impl App {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            exit: false,
            system: SystemState::new(),
            choice: Some(Proj::Rust),
            weather: WeatherWidget::new(30),
            todolist: Todo::new(),
            mode: Mode::Menu,
            input: String::new(),
            console_lines: vec!["Oczekiwanie...".to_string()],
            active_window: ActiveWindow::Projects,
            tx,
            rx,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            let size = terminal.size()?;
            let inner_area = Rect::new(
                1,
                1,
                size.width.saturating_sub(2),
                size.height.saturating_sub(2),
            );
            let layout = AppLayout::new(inner_area);

            self.system.update();
            self.weather.update(layout.weather);
            self.drain_console_messages();
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn drain_console_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            self.console_lines.push(msg);
        }

        const MAX_LINES: usize = 200;
        if self.console_lines.len() > MAX_LINES {
            let overflow = self.console_lines.len() - MAX_LINES;
            self.console_lines.drain(0..overflow);
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(std::time::Duration::from_millis(80))? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.mode {
            Mode::Menu => match key_event.code {
                KeyCode::Char('q') => self.exit(),
                KeyCode::Tab => self.change_active(),
                _ => match self.active_window {
                    ActiveWindow::Projects => self.handle_projects_key_event(key_event),
                    ActiveWindow::Todo => self.handle_todolist_key_event(key_event),
                    ActiveWindow::Console => self.handle_console_key_event(key_event),
                },
            },
            Mode::Input => match key_event.code {
                KeyCode::Esc => self.cancel_input(),
                KeyCode::Enter => self.process_input(),
                KeyCode::Backspace => {
                    self.input.pop();
                }
                KeyCode::Char(c) => self.input.push(c),
                _ => {}
            },
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn change_option(&mut self, next: bool) {
        if let Some(choice) = self.choice {
            if next {
                self.choice = Some(Proj::next(choice))
            } else {
                self.choice = Some(Proj::previous(choice))
            }
        }
    }

    fn start_input(&mut self) {
        self.mode = Mode::Input;
        self.input.clear();
    }

    fn cancel_input(&mut self) {
        self.mode = Mode::Menu;
        self.input.clear();
    }

    fn process_input(&mut self) {
        match self.active_window {
            ActiveWindow::Projects => self.create_project(),
            ActiveWindow::Todo => self.add_task(),
            ActiveWindow::Console => {}
        }
    }

    fn create_project(&mut self) {
        let Some(proj) = self.choice else {
            self.cancel_input();
            return;
        };

        let name = self.input.trim().to_string();
        self.mode = Mode::Menu;
        self.input.clear();

        if name.is_empty() {
            self.console_lines
                .push("✘ Nazwa projektu nie może być pusta.".to_string());
            return;
        }

        self.console_lines
            .push(format!("Tworzenie projektu '{name}' ({})", proj.label()));

        let tx = self.tx.clone();
        thread::spawn(move || {
            let msg = spawn_projet_creation(proj, &name);
            let _ = tx.send(msg);
        });
    }

    fn add_task(&mut self) {
        let name = self.input.trim().to_string();
        self.mode = Mode::Menu;
        self.input.clear();

        self.todolist.add(&name);
    }

    fn change_active(&mut self) {
        self.active_window = match self.active_window {
            ActiveWindow::Todo => ActiveWindow::Projects,
            ActiveWindow::Projects => ActiveWindow::Console,
            ActiveWindow::Console => ActiveWindow::Todo,
        };
    }

    fn handle_projects_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Up => self.change_option(false),
            KeyCode::Down => self.change_option(true),
            KeyCode::Enter => self.start_input(),
            _ => {}
        }
    }

    fn handle_console_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Up => self.change_option(false),
            KeyCode::Down => self.change_option(true),
            KeyCode::Enter => self.start_input(),
            _ => {}
        }
    }

    fn handle_todolist_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('a') => self.start_input(),
            _ => {}
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(area);

        let layout = AppLayout::new(rows[1]);

        render_header(rows[0], buf);
        self.render_sys_info(layout.sys_info, buf);
        self.render_weather(layout.weather, buf);
        self.render_todolist(layout.todolist, buf);
        self.render_projects(layout.projects, buf);
        self.render_console(layout.console, buf);

        // self.render_gauge("CPU", self.system.cpu_usage, layout.cpu, buf);
        // self.render_gauge("RAM", self.system.ram_usage, layout.ram, buf);

        self.render_command_bar(rows[2], buf);
    }
}

impl App {
    fn render_sys_info(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" ABOUT SYSTEM ".red().bold())
            .border_set(border::ROUNDED)
            .padding(Padding::new(1, 1, 1, 0));

        // Obszar wewnątrz jednej wspólnej ramki
        let inner = block.inner(area);
        block.render(area, buf);

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(7), // Informacje systemowe
                Constraint::Length(1),
                Constraint::Length(3), // CPU
                Constraint::Length(3), // RAM
                Constraint::Min(0),
            ])
            .split(inner);

        let ram_gb = self.system.ram_total as f32 / (1024.0 * 1024.0 * 1024.0);

        let ram_str = format!("{:.2} GB", ram_gb);

        let text = Text::from(vec![
            Line::from(vec![
                "OS name: ".bold(),
                self.system.os_name.as_str().green(),
            ]),
            Line::from(vec![
                "OS version: ".bold(),
                self.system.os_version.as_str().green(),
            ]),
            Line::from(vec!["Kernel: ".bold(), self.system.kernel.as_str().green()]),
            Line::from(vec![
                "Wi-Fi ssid: ".bold(),
                self.system.wifi_ssid.as_str().green(),
            ]),
            Line::from(""),
            Line::from(vec!["RAM: ".bold(), ram_str.green()]),
        ]);

        Paragraph::new(text).centered().render(rows[0], buf);

        self.render_gauge("CPU", self.system.cpu_usage, rows[2], buf);

        self.render_gauge("RAM", self.system.ram_usage, rows[3], buf);
    }

    // fn render_gauge(&self, title: &'static str, usage: f32, area: Rect, buf: &mut Buffer) {
    //     let color = match usage {
    //         u if u < 60.0 => Color::Green,
    //         u if u < 85.0 => Color::Yellow,
    //         _ => Color::Red,
    //     };
    //
    //     let ratio = (usage / 100.0).clamp(0.0, 1.0);
    //
    //     let title_line = Line::from(vec![
    //         Span::styled(" ", Style::default()),
    //         Span::styled(title, Style::default().fg(Color::Cyan).bold()),
    //         Span::styled(" ", Style::default()),
    //     ]);
    //
    //     let block = Block::bordered()
    //         .title(title_line)
    //         .border_set(border::ROUNDED)
    //         .border_style(Style::default().fg(Color::DarkGray))
    //         .padding(Padding::horizontal(1));
    //
    //     let gauge = Gauge::default()
    //         .block(block)
    //         .ratio(ratio.into())
    //         .gauge_style(
    //             Style::default().fg(color).bg(Color::Rgb(100, 0, 0)), // Delikatne tło ścieżki
    //         )
    //         .label(Span::styled(
    //             format!("{:.1}%", usage),
    //             Style::default().fg(Color::White).bold(),
    //         ));
    //     gauge.render(area, buf);
    // }
    //
    //
    fn render_gauge(&self, title: &'static str, usage: f32, area: Rect, buf: &mut Buffer) {
        let usage = usage.clamp(0.0, 100.0);

        let title_line = Line::from(vec![
            Span::raw(" "),
            Span::styled(title, Style::default().fg(Color::Cyan).bold()),
            Span::raw(" "),
        ]);

        let block = Block::bordered()
            .title(title_line)
            .border_set(border::ROUNDED)
            .border_style(Style::default().fg(Color::DarkGray))
            .padding(Padding::horizontal(1));

        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        // Rezerwujemy miejsce na procent
        let label_width = 8;
        let bar_width = inner.width.saturating_sub(label_width);

        // Każdy segment: █ + spacja
        let segments = bar_width / 2;

        if segments == 0 {
            return;
        }

        let active = ((usage / 100.0) * segments as f32).round() as u16;

        let y = inner.y + inner.height / 2;

        for i in 0..segments {
            let x = inner.x + i * 2;

            let color = if i < active {
                let t = i as f32 / segments.max(1) as f32;

                // Gradient zielony -> żółty -> czerwony
                let (r, g, b) = if t < 0.6 {
                    let k = t / 0.6;

                    ((40.0 + 215.0 * k) as u8, (160.0 + 65.0 * k) as u8, 70)
                } else {
                    let k = (t - 0.6) / 0.4;
                    (255, (225.0 * (1.0 - k)) as u8, 50)
                };

                Color::Rgb(r, g, b)
            } else {
                Color::Rgb(45, 50, 55)
            };

            buf.set_string(x, y, "■", Style::default().fg(color));
        }

        let label = format!("{:>5.1}%", usage);

        let label_color = match usage {
            u if u < 60.0 => Color::Green,
            u if u < 85.0 => Color::Yellow,
            _ => Color::Red,
        };

        buf.set_string(
            inner.x + bar_width + 1,
            y,
            label,
            Style::default().fg(label_color).bold(),
        );
    }

    fn render_projects(&self, area: Rect, buf: &mut Buffer) {
        let title = " PROJECTS ";

        let block = Block::bordered()
            .title(title.red().bold())
            .border_set(border::ROUNDED)
            .border_style(self.window_border_style(ActiveWindow::Projects))
            .padding(Padding::new(5, 0, 0, 0));

        let text = create_text(self.choice);

        Paragraph::new(text).block(block).render(area, buf);
    }

    fn render_weather(&self, area: Rect, buf: &mut Buffer) {
        self.weather.render(area, buf);
    }

    fn render_todolist(&self, area: Rect, buf: &mut Buffer) {
        let focused = self.active_window == ActiveWindow::Todo;
        self.todolist.render(area, buf, focused);
    }

    fn render_console(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" CONSOLE ".red().bold())
            .border_set(border::ROUNDED)
            .border_style(self.window_border_style(ActiveWindow::Console));
        let inner = block.inner(area);
        block.render(area, buf);

        let visible = inner.height as usize;
        let start = self.console_lines.len().saturating_sub(visible);
        let lines: Vec<Line> = self.console_lines[start..]
            .iter()
            .map(|l| Line::from(l.as_str()))
            .collect();

        Paragraph::new(Text::from(lines)).render(inner, buf);
    }

    fn render_command_bar(&self, area: Rect, buf: &mut Buffer) {
        let line = match self.mode {
            Mode::Menu => Line::from(" Tab: Switch window | Q: Quit ".dark_gray()),
            Mode::Input => {
                let prompt = match self.active_window {
                    ActiveWindow::Todo => "Enter task: ",
                    ActiveWindow::Console => "Enter command",
                    ActiveWindow::Projects => "Enter project name: ",
                };
                Line::from(vec![
                    Span::styled(prompt, Style::default().fg(Color::Cyan).bold()),
                    Span::raw(self.input.as_str()),
                    Span::raw("█"),
                ])
            }
        };
        Paragraph::new(line).render(area, buf);
    }

    fn window_border_style(&self, window: ActiveWindow) -> Style {
        if self.active_window == window {
            Style::default().fg(Color::Rgb(255, 255, 255))
        } else {
            Style::default().fg(Color::DarkGray)
        }
    }
}

fn create_text(choice: Option<Proj>) -> Text<'static> {
    let mut lines = vec![Line::from("")];

    if choice.is_none() {
        return Text::from(vec![Line::from(Span::styled(
            "Tworzenie",
            Style::default().dark_gray(),
        ))]);
    }

    for proj in Proj::ALL {
        let selected = Some(proj) == choice;
        let style = if selected {
            Style::default().green().bold()
        } else {
            Style::default().dark_gray()
        };
        let prefix = if selected { "▶ " } else { "  " };

        lines.push(Line::from(Span::styled(
            format!("{prefix}{}", proj.label()),
            style,
        )));
    }

    Text::from(lines)
}

fn create_input_text(choice: Option<Proj>, input: &str) -> Text<'static> {
    let label = choice.map(Proj::label).unwrap_or("");
    Text::from(vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("Typ: {label}"),
            Style::default().dark_gray(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("> ", Style::default().bold()),
            Span::styled(format!("{input}█"), Style::default().white()),
        ]),
    ])
}

fn spawn_projet_creation(proj: Proj, name: &str) -> String {
    let result = match proj {
        Proj::Rust => Command::new("cargo")
            .args(["new", name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
        Proj::C => Command::new("cargo")
            .args(["new", name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
        Proj::Cpp => Command::new("cargo")
            .args(["new", name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
        Proj::React => Command::new("cargo")
            .args(["new", name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
        Proj::Python => Command::new("cargo")
            .args(["new", name])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
    };

    match result {
        Ok(output) if output.status.success() => {
            format!("Created project '{name}' ({})", proj.label())
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stderr = stderr.lines().next().unwrap_or("Unknown error");
            format!("Error in creating '{name}' project: {stderr}")
        }
        Err(e) => {
            format!("Error in creating '{name}' project: {e}")
        }
    }
}
