use crate::wifiname::get_wifi_ssid;
use sysinfo::{Components, Disks, Networks, System};

#[derive(Debug)]
pub struct SystemState {
    pub os_name: String,
    pub os_version: String,
    pub kernel: String,

    pub cpu_usage: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub ram_usage: f32,

    pub wifi_ssid: String,

    pub sys: System,
}

impl SystemState {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let ram_used = sys.used_memory();
        let ram_total = sys.total_memory();

        Self {
            os_name: System::name().unwrap_or("Unknown".to_string()),
            os_version: System::os_version().unwrap_or("Unknown".to_string()),
            kernel: System::kernel_version().unwrap_or("Unknown".to_string()),
            cpu_usage: sys.cpus()[0].cpu_usage(),
            ram_used,
            ram_total,
            ram_usage: (ram_used as f32) * 100.0 / ram_total as f32,
            wifi_ssid: get_wifi_ssid().unwrap_or("No wifi connection".to_string()),
            sys,
        }
    }

    pub fn update(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();

        self.cpu_usage = self.sys.global_cpu_usage() * 10.0;

        let used = self.sys.used_memory();
        let total = self.sys.total_memory();

        if total > 0 {
            self.ram_usage = (used as f32 / total as f32) * 100.0;
        } else {
            self.ram_usage = 0.0;
        }
    }
}

pub fn print_rest() {
    let components = Components::new_with_refreshed_list();

    println!("=== TEMPERATURY ===");
    if components.is_empty() {
        println!("Brak wspieranych sensorów temperatury.");
    }

    let mut disks = Disks::new();
    disks.refresh(false);

    for disk in disks.list() {
        println!("{disk:?}");
    }
}
