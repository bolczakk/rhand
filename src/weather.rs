use rand::{Rng, RngExt};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    symbols::border,
    widgets::{Block, Widget},
};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::time::{Duration, sleep};

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: u16,
    pub y: u16,
    pub speed: u16,
    pub symbol: char,
}

#[derive(Debug, Deserialize)]
pub struct MainData {
    temp: f32,
}

#[derive(Debug, Deserialize)]
pub struct Response {
    main: MainData,
    name: String,
}

#[derive(Debug)]
pub struct WeatherData {
    temp: f32,
    city: String,
    api_key: String,
}

#[derive(Debug)]
pub struct WeatherWidget {
    drops: Vec<Drop>,
    tick: u64,
    weather: Arc<Mutex<WeatherData>>,
}

impl WeatherData {
    async fn fetch(city: &str, api_key: &str) -> Result<(f32, String), reqwest::Error> {
        let url = format!(
            "https://api.openweathermap.org/data/2.5/weather?q={city}&appid={api_key}&units=metric&lang=pl"
        );
        let response = reqwest::get(&url).await?.json::<Response>().await?;
        Ok((response.main.temp, response.name))
    }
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

        let weather = Arc::new(Mutex::new(WeatherData {
            temp: 0.0,
            city: "Poznan".to_string(),
            api_key: "99d207a1aad1e42a4948673d914d4b9c".to_string(),
        }));

        let weather_bg = Arc::clone(&weather);

        tokio::spawn(async move {
            let (city, api_key) = {
                let w = weather_bg.lock().unwrap();
                (w.city.clone(), w.api_key.clone())
            };

            loop {
                match WeatherData::fetch(&city, &api_key).await {
                    Ok((temp, _name)) => {
                        weather_bg.lock().unwrap().temp = temp;
                    }
                    Err(e) => eprintln!("Error: {e}"),
                }
                sleep(Duration::from_secs(15 * 60)).await;
            }
        });

        Self {
            drops,
            tick: 0,
            weather,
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
            .title(" Weather ".red().bold())
            .border_set(border::ROUNDED);
        let inner_area = block.inner(area);
        block.render(area, buf);

        let weather = self.weather.lock().unwrap();

        buf.set_string(
            inner_area.x + 2,
            inner_area.y + 1,
            format!("Miasto: {}", weather.city),
            Style::default().fg(Color::Gray),
        );

        buf.set_string(
            inner_area.x + 2,
            inner_area.y + 2,
            format!("Temp: {} C", weather.temp),
            Style::default().fg(Color::Cyan),
        );

        drop(weather);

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
