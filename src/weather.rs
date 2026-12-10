use rand::RngExt;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    symbols::border,
    widgets::{Block, Padding, Paragraph, Widget},
};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::time::{Duration, sleep};

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: u16,
    pub y: u16,
    pub speed: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeatherType {
    Clear,
    Rain,
    HeavyRain,
    Snow,
    Cloudy,
    Thunderstorm,
    Other,
}

impl WeatherType {
    fn color(self) -> Color {
        match self {
            Self::Clear => Color::Yellow,
            Self::Cloudy => Color::DarkGray,
            Self::Rain => Color::Cyan,
            Self::HeavyRain => Color::Blue,
            Self::Thunderstorm => Color::Magenta,
            Self::Snow => Color::White,
            Self::Other => Color::Reset,
        }
    }

    fn symbol(self) -> char {
        match self {
            Self::Clear => ' ',
            Self::Cloudy => '~',
            Self::Rain => '|',
            Self::HeavyRain => '/',
            Self::Thunderstorm => '⚡',
            Self::Snow => '*',
            Self::Other => ' ',
        }
    }

    fn has_precipitation(self) -> bool {
        matches!(
            self,
            Self::Rain | Self::HeavyRain | Self::Thunderstorm | Self::Snow
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct Precipitation {
    #[serde(rename = "1h")]
    pub one_hour: Option<f64>,
    #[serde(rename = "3h")]
    pub three_hour: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Clouds {
    all: Option<u8>,
}

#[derive(Debug, Deserialize)]
struct Weather {
    id: u16,
    main: String,
    description: String,
}

#[derive(Debug, Deserialize)]
pub struct MainData {
    temp: f32,
}

#[derive(Debug, Deserialize)]
pub struct Response {
    main: MainData,
    weather: Vec<Weather>,
    rain: Option<Precipitation>,
    snow: Option<Precipitation>,
    clouds: Option<Clouds>,
    name: String,
}

#[derive(Debug)]
pub struct WeatherData {
    temp: Option<f32>,
    weather_type: Option<WeatherType>,
    rain_1h: Option<f64>,
    snow_1h: Option<f64>,
    description: Option<String>,
    main: Option<String>,

    city: &'static str,
    api_key: &'static str,
}

#[derive(Debug)]
pub struct WeatherWidget {
    drops: Vec<Drop>,
    tick: u64,
    weather: Arc<Mutex<WeatherData>>,
}

impl WeatherData {
    async fn fetch(city: &str, api_key: &str) -> Result<Response, reqwest::Error> {
        let url = format!(
            "https://api.openweathermap.org/data/2.5/weather?q={city}&appid={api_key}&units=metric&lang=eng"
        );
        let response = reqwest::get(&url)
            .await?
            .error_for_status()?
            .json::<Response>()
            .await?;
        Ok(response)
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
            })
        }

        let weather = Arc::new(Mutex::new(WeatherData {
            temp: None,
            weather_type: None,
            rain_1h: None,
            snow_1h: None,
            description: None,
            main: None,
            city: "Poznan",
            api_key: "your_key",
        }));

        let weather_bg = Arc::clone(&weather);

        tokio::spawn(async move {
            let (city, api_key) = {
                let w = weather_bg.lock().unwrap();
                (w.city, w.api_key)
            };

            loop {
                match WeatherData::fetch(city, api_key).await {
                    Ok(response) => {
                        let mut w = weather_bg.lock().unwrap();
                        w.temp = Some(response.main.temp);
                        w.weather_type = Some(get_weather_type(&response));
                        // w.weather_type = Some(WeatherType::Snow);
                        w.description = response
                            .weather
                            .first()
                            .map(|weather| weather.description.clone());

                        w.rain_1h = response.rain.and_then(|r| r.one_hour);
                        w.snow_1h = response.snow.and_then(|s| s.one_hour);
                        w.main = response.weather.first().map(|weather| weather.main.clone());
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

    fn target_drop_count(&self, area: Rect, weather_type: WeatherType) -> usize {
        let surface = (area.width as usize) * (area.height as usize);

        match weather_type {
            WeatherType::HeavyRain => surface / 8,
            WeatherType::Rain => surface / 18,
            WeatherType::Snow => surface / 14,
            WeatherType::Thunderstorm => surface / 7,
            _ => 0,
        }
    }

    pub fn update(&mut self, area: Rect) {
        if area.width < 4 || area.height < 4 {
            return;
        }
        let mut rng = rand::rng();
        self.tick += 1;

        let weather_type = self
            .weather
            .lock()
            .unwrap()
            .weather_type
            .unwrap_or(WeatherType::Other);

        let target_count = self.target_drop_count(area, weather_type);

        if self.drops.len() < target_count {
            for _ in 0..(target_count - self.drops.len()) {
                self.drops.push(Drop {
                    x: rng.random_range(1..area.width.saturating_sub(1)),
                    y: rng.random_range(1..area.height.saturating_sub(1)),
                    speed: if weather_type == WeatherType::HeavyRain {
                        2
                    } else {
                        1
                    },
                });
            }
        }

        if self.drops.len() > target_count {
            self.drops.truncate(target_count);
        }

        let is_snow = weather_type == WeatherType::Snow;

        for drop in &mut self.drops {
            if is_snow && !self.tick.is_multiple_of(2) {
                continue;
            }
            drop.y += drop.speed;
            if drop.y >= area.height.saturating_sub(1) || drop.x >= area.width.saturating_sub(1) {
                drop.y = 1;
                drop.x = rng.random_range(1..area.width.saturating_sub(1).max(2));
            }
            if is_snow {
                drop.x = drop.x.saturating_add_signed(rng.random_range(-1..=1));
            } else if !is_snow && !self.tick.is_multiple_of(2) {
                // drop.x = drop.x.saturating_add_signed(1);
            }
        }
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let weather = self.weather.lock().unwrap();

        // Paragraph::new(weather.city)
        //     .centered()
        //     .block(Block::bordered().title("Pogoda".red().bold()))
        //     .render(area, buf);

        let block = Block::bordered()
            .title(" WEATHER ".red().bold())
            .border_set(border::ROUNDED)
            .padding(Padding::new(1, 1, 1, 0));
        let inner_area = block.inner(area);
        block.render(area, buf);

        let weather_type = weather.weather_type.unwrap_or(WeatherType::Other);

        if weather_type.has_precipitation() {
            let symbol = weather_type.symbol();
            let color = weather_type.color();
            for drop in &self.drops {
                let drop_x = inner_area.x + drop.x;
                let drop_y = inner_area.y + drop.y;

                if drop_x < inner_area.right() && drop_y < inner_area.bottom() {
                    if let Some(cell) = buf.cell_mut((drop_x, drop_y)) {
                        cell.set_char(symbol).set_fg(color);
                    }
                }
            }
        }

        let info_text = format!(
            "{}: {}, {}",
            weather.city,
            weather
                .temp
                .map(|t| format!("{t}°C"))
                .unwrap_or_else(|| "No internet connection".to_string()),
            weather.description.as_deref().unwrap_or("")
        );

        buf.set_string(
            inner_area.x + 1,
            inner_area.y,
            info_text,
            Style::default().fg(Color::Cyan),
        );

        // buf.set_string(
        //     inner_area.x + 2,
        //     inner_area.y + 1,
        //     format!("Miasto: {}", weather.city),
        //     Style::default().fg(Color::Gray),
        // );
        //
        // buf.set_string(
        //     inner_area.x + 2,
        //     inner_area.y + 2,
        //     format!(
        //         "{} C, {}",
        //         weather.temp.unwrap_or(0.0),
        //         weather.description.as_deref().unwrap_or("")
        //     ),
        //     Style::default().fg(Color::Cyan),
        // );
        drop(weather);
    }
}

fn get_weather_type(response: &Response) -> WeatherType {
    let weather_id = match response.weather.first() {
        Some(w) => w.id,
        None => return WeatherType::Other,
    };

    match weather_id {
        200..=232 => WeatherType::Thunderstorm,
        300..=321 => WeatherType::Rain,
        500 | 520 => WeatherType::Rain,
        501..=531 => WeatherType::HeavyRain,
        600..=622 => WeatherType::Snow,
        800 => WeatherType::Clear,
        801..=804 => WeatherType::Cloudy,
        _ => WeatherType::Other,
    }
}
