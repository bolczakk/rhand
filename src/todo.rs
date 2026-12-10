use std::env;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    symbols::border,
    widgets::{Block, Borders, Padding, Paragraph, Widget},
};

#[derive(Debug)]
pub struct Todo {
    pub items: Vec<String>,
}

impl Todo {
    pub fn new() -> Self {
        let mut file = File::open("foo.txt").unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        let items: Vec<String> = contents
            .split(';')
            .filter(|item| !item.trim().is_empty())
            .map(String::from)
            .collect();
        Self { items }
    }

    pub fn refresh(&mut self) {
        let mut file = File::open("foo.txt").unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        let items: Vec<String> = contents
            .split(';')
            .filter(|item| !item.trim().is_empty())
            .map(String::from)
            .collect();
        self.items = items;
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer, focused: bool) {
        let border_color = if focused {
            Color::Rgb(255, 105, 145)
        } else {
            Color::DarkGray
        };
        let mut content = self
            .items
            .iter()
            .map(|item| format!(" → {}", item))
            .collect::<Vec<_>>()
            .join("\n");

        if content.is_empty() {
            // println!("Wektor pusty");
            content.push_str("Nothing to do");
        }

        let block = Block::default()
            .title(" TODO LIST ".red().bold())
            .borders(Borders::ALL)
            .border_set(border::ROUNDED)
            .border_style(Style::default().fg(border_color))
            .padding(Padding::new(1, 1, 1, 0));
        // .border_style(Style::default().fg(Color::Red));

        Paragraph::new(content).block(block).render(area, buf);
    }

    pub fn add(&mut self, thing: &str) {
        let mut file = fs::OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open("foo.txt")
            .unwrap();
        let formated = format!("{thing};");
        file.write_all(formated.as_bytes()).unwrap();
        self.refresh();
    }
}
