use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DeviceReading {
    pub title: String,
    pub detail: String,
}

#[cfg(target_os = "linux")]
mod linux {
    use super::DeviceReading;
    use std::{fs, path::Path};

    fn read(path: impl AsRef<Path>) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
    }

    fn valid_gpu_value(file: &str, value: &str) -> bool {
        match file {
            "vendor" | "device" => value
                .strip_prefix("0x")
                .is_some_and(|id| id.len() == 4 && id.bytes().all(|b| b.is_ascii_hexdigit())),
            "gpu_busy_percent" | "mem_busy_percent" => {
                value.parse::<u8>().is_ok_and(|number| number <= 100)
            }
            _ => value.parse::<u64>().is_ok(),
        }
    }

    pub fn gpu() -> Vec<DeviceReading> {
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with("card")
                    || name.len() == 4
                    || !name[4..].chars().all(|c| c.is_ascii_digit())
                {
                    continue;
                }
                let device = entry.path().join("device");
                if let Ok(driver) = fs::read_link(device.join("driver")) {
                    if let Some(driver) = driver.file_name() {
                        result.push(DeviceReading {
                            title: format!("{name} · Kernel driver"),
                            detail: driver.to_string_lossy().into_owned(),
                        });
                    }
                }
                for (file, label, unit) in [
                    ("vendor", "PCI vendor", ""),
                    ("device", "PCI device", ""),
                    ("gpu_busy_percent", "GPU utilisation", "%"),
                    ("mem_info_vram_total", "VRAM capacity", " bytes"),
                    ("mem_info_vram_used", "VRAM used", " bytes"),
                    ("mem_info_gtt_total", "GTT capacity", " bytes"),
                    ("mem_info_gtt_used", "GTT used", " bytes"),
                    ("mem_busy_percent", "Memory utilisation", "%"),
                ] {
                    if let Some(value) = read(device.join(file)) {
                        if !valid_gpu_value(file, &value) {
                            continue;
                        }
                        result.push(DeviceReading {
                            title: format!("{name} · {label}"),
                            detail: format!("{value}{unit}"),
                        });
                    }
                }
            }
        }
        result
    }

    pub fn usb() -> Vec<DeviceReading> {
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/bus/usb/devices") {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(product) = read(path.join("product")) {
                    result.push(DeviceReading {
                        title: product,
                        detail: read(path.join("manufacturer")).unwrap_or_default(),
                    });
                }
            }
        }
        result
    }

    pub fn displays() -> Vec<DeviceReading> {
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(status) = read(path.join("status")) {
                    result.push(DeviceReading {
                        title: entry.file_name().to_string_lossy().into_owned(),
                        detail: status,
                    });
                }
            }
        }
        result
    }

    fn sensor_reading(name: &str, value: Option<String>) -> Option<(String, String)> {
        let channel = name.strip_suffix("_input")?;
        let raw: i64 = value?.parse().ok()?;
        let (prefix, detail) = if channel.starts_with("fan") && raw >= 0 {
            ("fan", format!("{raw} RPM"))
        } else if channel.starts_with("temp") {
            ("temp", format!("{:.1} °C", raw as f64 / 1000.0))
        } else if channel.starts_with("power") && raw >= 0 {
            ("power", format!("{:.2} W", raw as f64 / 1_000_000.0))
        } else if channel.starts_with("in") && raw >= 0 {
            ("in", format!("{:.3} V", raw as f64 / 1000.0))
        } else {
            return None;
        };
        let index = channel.strip_prefix(prefix)?;
        if index.is_empty() || !index.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some((channel.to_owned(), detail))
    }

    pub fn cooling() -> Vec<DeviceReading> {
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
            for entry in entries.flatten() {
                let path = entry.path();
                let chip = read(path.join("name")).unwrap_or_default();
                if let Ok(files) = fs::read_dir(&path) {
                    for file in files.flatten() {
                        let name = file.file_name().to_string_lossy().into_owned();
                        if !name.ends_with("_input") {
                            continue;
                        }
                        if let Some((label, detail)) = sensor_reading(&name, read(file.path())) {
                            result.push(DeviceReading {
                                title: format!(
                                    "{} · {chip} · {label}",
                                    entry.file_name().to_string_lossy()
                                ),
                                detail,
                            });
                        }
                    }
                }
            }
        }
        result
    }

    #[cfg(test)]
    mod tests {
        use super::{sensor_reading, valid_gpu_value};

        #[test]
        fn validates_gpu_metrics() {
            assert!(valid_gpu_value("vendor", "0x1002"));
            assert!(valid_gpu_value("gpu_busy_percent", "100"));
            assert!(!valid_gpu_value("gpu_busy_percent", "101"));
            assert!(!valid_gpu_value("mem_info_vram_used", "-1"));
            assert!(!valid_gpu_value("device", "unknown"));
        }

        #[test]
        fn converts_hwmon_units() {
            for (name, raw, expected) in [
                ("temp1_input", "42500", "42.5 °C"),
                ("fan2_input", "1200", "1200 RPM"),
                ("power1_input", "75000000", "75.00 W"),
                ("in0_input", "1100", "1.100 V"),
            ] {
                assert_eq!(
                    sensor_reading(name, Some(raw.to_owned())).unwrap().1,
                    expected
                );
            }
        }

        #[test]
        fn rejects_invalid_sensor_values() {
            for (name, raw) in [
                ("fan1_input", "-1"),
                ("temp1_input", "invalid"),
                ("temp_input", "1000"),
                ("fan1_label", "1000"),
            ] {
                assert!(sensor_reading(name, Some(raw.to_owned())).is_none());
            }
            assert!(sensor_reading("temp1_input", None).is_none());
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::{cooling, displays, gpu, usb};

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn gpu() -> Vec<DeviceReading> {
    Vec::new()
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn usb() -> Vec<DeviceReading> {
    Vec::new()
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn displays() -> Vec<DeviceReading> {
    Vec::new()
}
#[cfg(not(target_os = "linux"))]
pub fn cooling() -> Vec<DeviceReading> {
    Vec::new()
}

pub fn gaming() -> Vec<DeviceReading> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    [
        "gamemoderun",
        "mangohud",
        "gamescope",
        "steam",
        "lutris",
        "heroic",
    ]
    .iter()
    .map(|name| DeviceReading {
        title: (*name).to_owned(),
        detail: if std::env::split_paths(&path).any(|p| executable_exists(&p, name)) {
            "Found on PATH".to_owned()
        } else {
            "Not found on PATH".to_owned()
        },
    })
    .collect()
}

#[cfg(target_os = "linux")]
pub fn diagnostics() -> Vec<DeviceReading> {
    use std::fs;
    [
        ("/proc/sys/kernel/osrelease", "Kernel release"),
        ("/sys/power/mem_sleep", "Supported suspend modes"),
        ("/proc/sys/vm/swappiness", "Swappiness"),
        ("/proc/sys/kernel/tainted", "Kernel taint flags"),
    ]
    .iter()
    .filter_map(|(path, label)| {
        fs::read_to_string(path).ok().map(|value| DeviceReading {
            title: (*label).to_owned(),
            detail: value.trim().to_owned(),
        })
    })
    .collect()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn diagnostics() -> Vec<DeviceReading> {
    Vec::new()
}

#[cfg(target_os = "linux")]
pub fn wireless() -> Vec<DeviceReading> {
    use std::fs;
    let mut result = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/rfkill") {
        for entry in entries.flatten() {
            let path = entry.path();
            let read = |name| fs::read_to_string(path.join(name)).unwrap_or_default();
            result.push(DeviceReading {
                title: format!("{} · {}", read("type").trim(), read("name").trim()),
                detail: format!(
                    "Soft blocked: {} · Hard blocked: {}",
                    read("soft").trim(),
                    read("hard").trim()
                ),
            });
        }
    }
    result
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn wireless() -> Vec<DeviceReading> {
    Vec::new()
}

#[cfg(target_os = "windows")]
fn executable_exists(directory: &std::path::Path, name: &str) -> bool {
    directory.join(name).is_file() || directory.join(format!("{name}.exe")).is_file()
}

#[cfg(not(target_os = "windows"))]
fn executable_exists(directory: &std::path::Path, name: &str) -> bool {
    directory.join(name).is_file()
}

#[cfg(target_os = "windows")]
pub fn diagnostics() -> Vec<DeviceReading> {
    [
        ("OS version", sysinfo::System::long_os_version()),
        ("Kernel version", sysinfo::System::kernel_version()),
    ]
    .into_iter()
    .filter_map(|(title, detail)| {
        detail.map(|detail| DeviceReading {
            title: title.to_owned(),
            detail,
        })
    })
    .collect()
}

#[cfg(target_os = "windows")]
pub fn displays() -> Vec<DeviceReading> {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }

    // SAFETY: GetSystemMetrics accepts integer metric identifiers and has no
    // pointer arguments. These calls only query the current desktop session.
    let (width, height, count) = unsafe {
        (
            GetSystemMetrics(0),
            GetSystemMetrics(1),
            GetSystemMetrics(80),
        )
    };
    let mut readings = Vec::new();
    if width > 0 && height > 0 {
        readings.push(DeviceReading {
            title: "Primary display (session metrics)".to_owned(),
            detail: format!("{width} × {height}"),
        });
    }
    if count > 0 {
        readings.push(DeviceReading {
            title: "Display count".to_owned(),
            detail: count.to_string(),
        });
    }
    readings
}

#[cfg(target_os = "windows")]
mod windows_inventory {
    use super::DeviceReading;
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    fn registered_devices(bus: &str, class: Option<&str>) -> Vec<DeviceReading> {
        let root = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(bus_key) = root.open_subkey(format!(r"SYSTEM\CurrentControlSet\Enum\{bus}")) else {
            return Vec::new();
        };
        let mut result = Vec::new();
        for device in bus_key.enum_keys().flatten() {
            let Ok(device_key) = bus_key.open_subkey(&device) else {
                continue;
            };
            for instance in device_key.enum_keys().flatten() {
                let Ok(key) = device_key.open_subkey(&instance) else {
                    continue;
                };
                if let Some(expected) = class {
                    let actual: String = key.get_value("Class").unwrap_or_default();
                    if !actual.eq_ignore_ascii_case(expected) {
                        continue;
                    }
                }
                let name: String = key
                    .get_value("FriendlyName")
                    .or_else(|_| key.get_value("DeviceDesc"))
                    .unwrap_or_else(|_| device.clone());
                let name = name.rsplit(';').next().unwrap_or(&name);
                result.push(DeviceReading {
                    title: name.to_owned(),
                    detail: format!("{bus} registry entry; presence not verified"),
                });
                if result.len() >= 128 {
                    return result;
                }
            }
        }
        result
    }

    pub fn gpu() -> Vec<DeviceReading> {
        registered_devices("PCI", Some("Display"))
    }

    pub fn usb() -> Vec<DeviceReading> {
        registered_devices("USB", None)
    }

    pub fn wireless() -> Vec<DeviceReading> {
        let mut result = registered_devices("BTH", None);
        result.extend(registered_devices("BTHENUM", None));
        result.truncate(128);
        result
    }
}

#[cfg(target_os = "windows")]
pub use windows_inventory::{gpu, usb, wireless};
