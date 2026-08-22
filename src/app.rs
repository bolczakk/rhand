use crate::applayout::AppLayout;
use crate::sysinfo::SystemState;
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
use std::io;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Proj {
    Rust,
    C,
    Cpp,
    React,
    Python,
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
    mode: Mode,
    input: String,
    console_lines: Vec<String>,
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
            mode: Mode::Menu,
            input: String::new(),
            console_lines: vec!["Oczekiwanie...".to_string()],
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
                KeyCode::Up => self.change_option(false),
                KeyCode::Down => self.change_option(true),
                KeyCode::Enter => self.start_input(),
                _ => {}
            },
            Mode::Input => match key_event.code {
                KeyCode::Esc => self.cancel_input(),
                KeyCode::Enter => self.create_project(),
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
        if self.choice.is_some() {
            self.mode = Mode::Input;
            self.input.clear();
        }
    }

    fn cancel_input(&mut self) {
        self.mode = Mode::Menu;
        self.input.clear();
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
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let main_block = Block::bordered()
            .title(Line::from(" Panel Główny ").centered().bold())
            .title_bottom(Line::from(" Wyjście: <Q> ").centered())
            .border_set(border::ROUNDED);

        let inner_area = main_block.inner(area);
        let layout = AppLayout::new(inner_area);

        self.render_sys_info(layout.sys_info, buf);
        self.render_gauge("CPU", self.system.cpu_usage, layout.cpu, buf);
        self.render_gauge("RAM", self.system.ram_usage, layout.ram, buf);
        self.render_weather(layout.weather, buf);
        self.render_todolist(layout.todo_list, buf);
        self.render_projects(layout.projects, buf);
        self.render_console(layout.console, buf);
    }
}

impl App {
    fn render_sys_info(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" About system ".red().bold())
            .border_set(border::ROUNDED);

        let ram_gb: f32 = self.system.ram_total as f32 / (1024.0 * 1024.0 * 1024.0);
        let ram_str = format!("{:.2} GB", ram_gb);

        let text = Text::from(vec![
            Line::from(""),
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

        Paragraph::new(text)
            .centered()
            .block(block)
            .render(area, buf);
    }

    fn render_gauge(&self, title: &'static str, usage: f32, area: Rect, buf: &mut Buffer) {
        let color = match usage {
            u if u < 60.0 => Color::Green,
            u if u < 85.0 => Color::Yellow,
            _ => Color::Red,
        };

        let ratio = (usage / 100.0).clamp(0.0, 1.0);

        let title_line = Line::from(vec![
            Span::styled(" ", Style::default()),
            Span::styled(title, Style::default().fg(Color::Cyan).bold()),
            Span::styled(" ", Style::default()),
        ]);

        let block = Block::bordered()
            .title(title_line)
            .border_set(border::ROUNDED)
            .border_style(Style::default().fg(Color::DarkGray))
            .padding(Padding::horizontal(1));

        let gauge = Gauge::default()
            .block(block)
            .ratio(ratio.into())
            .gauge_style(
                Style::default().fg(color).bg(Color::Rgb(30, 30, 40)), // Delikatne tło ścieżki
            )
            .label(Span::styled(
                format!("{:.1}%", usage),
                Style::default().fg(Color::White).bold(),
            ));
        gauge.render(area, buf);
    }

    fn render_projects(&self, area: Rect, buf: &mut Buffer) {
        let title = match self.mode {
            Mode::Menu => " Projects ",
            Mode::Input => " Enter project name:  ",
        };

        let block = Block::bordered()
            .title(title.red().bold())
            .border_set(border::ROUNDED)
            .padding(Padding::new(5, 0, 0, 0));

        let text = match self.mode {
            Mode::Menu => create_text(self.choice),
            Mode::Input => create_input_text(self.choice, &self.input),
        };

        Paragraph::new(text).block(block).render(area, buf);
    }

    fn render_weather(&self, area: Rect, buf: &mut Buffer) {
        self.weather.render_weather(area, buf);
    }

    fn render_todolist(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" ToDo list ".red().bold())
            .border_set(border::ROUNDED);
        let inner = block.inner(area);
        block.render(area, buf);
    }

    fn render_console(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" Console ".red().bold())
            .border_set(border::ROUNDED);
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
