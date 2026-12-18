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
                for (file, label, unit) in [
                    ("vendor", "PCI vendor", ""),
                    ("device", "PCI device", ""),
                    ("gpu_busy_percent", "GPU utilisation", "%"),
                    ("mem_info_vram_total", "VRAM capacity", " bytes"),
                    ("mem_info_vram_used", "VRAM used", " bytes"),
                ] {
                    if let Some(value) = read(device.join(file)) {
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

    pub fn cooling() -> Vec<DeviceReading> {
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
            for entry in entries.flatten() {
                let path = entry.path();
                let chip = read(path.join("name")).unwrap_or_default();
                if let Ok(files) = fs::read_dir(&path) {
                    for file in files.flatten() {
                        let name = file.file_name().to_string_lossy().into_owned();
                        if name.starts_with("fan") && name.ends_with("_input") {
                            if let Some(value) = read(file.path()) {
                                result.push(DeviceReading {
                                    title: format!("{chip} · {name}"),
                                    detail: format!("{value} RPM"),
                                });
                            }
                        }
                    }
                }
            }
        }
        result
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
