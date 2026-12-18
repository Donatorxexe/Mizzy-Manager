use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct PlatformSnapshot {
    pub architecture: &'static str,
    pub motherboard_vendor: Option<String>,
    pub motherboard_model: Option<String>,
    pub firmware_version: Option<String>,
    pub power_source: Option<&'static str>,
    pub battery_percent: Option<u8>,
}

pub fn collect() -> PlatformSnapshot {
    let mut snapshot = PlatformSnapshot {
        architecture: std::env::consts::ARCH,
        motherboard_vendor: None,
        motherboard_model: None,
        firmware_version: None,
        power_source: None,
        battery_percent: None,
    };
    populate(&mut snapshot);
    snapshot
}

#[cfg(target_os = "linux")]
fn populate(snapshot: &mut PlatformSnapshot) {
    use std::{fs, path::Path};
    fn read(path: impl AsRef<Path>) -> Option<String> {
        fs::read_to_string(path)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
    }
    snapshot.motherboard_vendor = read("/sys/class/dmi/id/board_vendor");
    snapshot.motherboard_model = read("/sys/class/dmi/id/board_name");
    snapshot.firmware_version = read("/sys/class/dmi/id/bios_version");
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return;
    };
    let mut online = Vec::new();
    let mut batteries = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        match read(path.join("type")).as_deref() {
            Some("Mains") | Some("USB") | Some("USB_C") => {
                match read(path.join("online")).as_deref() {
                    Some("1") => online.push(true),
                    Some("0") => online.push(false),
                    _ => {}
                }
            }
            Some("Battery") => {
                if read(path.join("scope")).as_deref() == Some("Device")
                    || read(path.join("present")).as_deref() == Some("0")
                {
                    continue;
                }
                if let Some(value) = read(path.join("capacity"))
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|n| *n <= 100)
                {
                    batteries.push(value);
                }
            }
            _ => {}
        }
    }
    snapshot.power_source = if online.contains(&true) {
        Some("external")
    } else if !online.is_empty() && !batteries.is_empty() {
        Some("battery")
    } else {
        None
    };
    // Do not average batteries with different capacities.
    if batteries.len() == 1 {
        snapshot.battery_percent = batteries.first().copied();
    }
}

#[cfg(target_os = "windows")]
fn populate(snapshot: &mut PlatformSnapshot) {
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = root.open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS") {
        snapshot.motherboard_vendor = key.get_value("BaseBoardManufacturer").ok();
        snapshot.motherboard_model = key.get_value("BaseBoardProduct").ok();
        snapshot.firmware_version = key.get_value("BIOSVersion").ok();
    }
    #[repr(C)]
    struct PowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(status: *mut PowerStatus) -> i32;
    }
    let mut status = PowerStatus {
        ac_line_status: 255,
        battery_flag: 255,
        battery_life_percent: 255,
        system_status_flag: 0,
        battery_life_time: 0,
        battery_full_life_time: 0,
    };
    // SAFETY: the C-layout structure matches SYSTEM_POWER_STATUS and is writable.
    if unsafe { GetSystemPowerStatus(&mut status) } != 0 {
        snapshot.power_source = match status.ac_line_status {
            0 => Some("battery"),
            1 => Some("external"),
            _ => None,
        };
        if status.battery_flag != 255
            && status.battery_flag & 128 == 0
            && status.battery_life_percent <= 100
        {
            snapshot.battery_percent = Some(status.battery_life_percent);
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn populate(_: &mut PlatformSnapshot) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_snapshot_has_valid_ranges() {
        let snapshot = collect();
        assert!(!snapshot.architecture.is_empty());
        assert!(snapshot.battery_percent.is_none_or(|value| value <= 100));
        assert!(serde_json::to_value(snapshot).is_ok());
    }
}
