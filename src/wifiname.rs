use std::process::Command;

pub fn get_wifi_ssid() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        // Na Linuxie najprościej użyć `iwgetid -r` lub `nmcli`
        let output = Command::new("iwgetid").arg("-r").output().ok()?;

        if output.status.success() {
            let ssid = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !ssid.is_empty() {
                return Some(ssid);
            }
        }
        None
    }

    #[cfg(target_os = "windows")]
    {
        // Na Windowsie analizujemy wyjście z netsh
        let output = Command::new("netsh")
            .args(["wlan", "show", "interfaces"])
            .output()
            .ok()?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                // Szukamy linii zaczynającej się od "SSID" (omijając BSSID)
                if line.starts_with("SSID") && !line.starts_with("BSSID") {
                    if let Some((_, ssid)) = line.split_once(':') {
                        return Some(ssid.trim().to_string());
                    }
                }
            }
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        // Na macOS korzystamy z wbudowanego narzędzia airport
        let output = Command::new("/System/Library/PrivateFrameworks/Apple80211.framework/Versions/Current/Resources/airport")
            .arg("-I")
            .output()
            .ok()?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                if line.starts_with("SSID:") {
                    if let Some((_, ssid)) = line.split_once(':') {
                        return Some(ssid.trim().to_string());
                    }
                }
            }
        }
        None
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        None
    }
}
