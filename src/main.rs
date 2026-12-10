use chrono::Local;
use std::io;

mod app;
mod applayout;
mod header;
mod sysinfo;
mod todo;
mod weather;
mod wifiname;

use app::App;

use crate::sysinfo::print_rest;

#[tokio::main]
async fn main() -> io::Result<()> {
    let now = Local::now();
    println!("=== CZAS SYSTEMOWY ===");
    println!("Data i godzina: {}\n", now.format("%Y-%m-%d %H:%M:%S"));
    print_rest();
    ratatui::run(|terminal| App::new().run(terminal))
}
