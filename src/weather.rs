use rand::{Rng, RngExt};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    symbols::border,
    widgets::{Block, Widget},
};

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: u16,
    pub y: u16,
    pub speed: u16,
    pub symbol: char,
}

#[derive(Debug)]
pub struct WeatherData {
    temp: f32,
    city: String,
}

#[derive(Debug)]
pub struct WeatherWidget {
    drops: Vec<Drop>,
    tick: u64,
    weather: WeatherData,
    area: Option<Rect>,
}

impl WeatherWidget {
    pub fn new(drop_count: usize) -> Self {
        let mut rng = rand::rng();
        let mut drops = Vec::with_capacity(drop_count);

        for _ in 0..drop_count {
            drops.push(Drop {
                x: rng.random_range(1..30),
                y: rng.random_range(1..10),
                speed: 1,
                symbol: '|',
            })
        }
        Self {
            drops,
            tick: 0,
            weather: WeatherData {
                temp: 0.0,
                city: "Warszawa".to_string(),
            },
            area: None,
        }
    }

    pub fn update(&mut self, area: Rect) {
        let mut rng = rand::rng();
        self.tick += 1;

        for drop in &mut self.drops {
            drop.y += drop.speed;
            if drop.y >= area.height - 1 {
                drop.y = 1;
                drop.x = rng.random_range(1..area.width - 1);
            }
        }
    }

    pub fn render_weather(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" Deszcz ")
            .border_set(border::ROUNDED);
        let inner_area = block.inner(area);
        block.render(area, buf);

        buf.set_string(
            inner_area.x + 2,
            inner_area.y + 1,
            format!("Miasto: {}", self.weather.city),
            Style::default().fg(Color::Gray),
        );

        buf.set_string(
            inner_area.x + 2,
            inner_area.y + 2,
            format!("Temp: {} C", self.weather.temp),
            Style::default().fg(Color::Cyan),
        );

        for drop in &self.drops {
            let drop_x = inner_area.x + drop.x;
            let drop_y = inner_area.y + drop.y;

            if drop_x < inner_area.right() && drop_y < inner_area.bottom() {
                if let Some(cell) = buf.cell_mut((drop_x, drop_y)) {
                    cell.set_char(drop.symbol).set_fg(Color::Blue);
                }
            }
        }
    }
}
