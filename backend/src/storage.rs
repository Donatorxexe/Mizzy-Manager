use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BlockDevice {
    pub name: String,
    pub model: Option<String>,
    pub rotational: Option<bool>,
    pub device_kind: Option<&'static str>,
    pub removable: Option<bool>,
    pub transport: Option<&'static str>,
    pub capacity_bytes: Option<u64>,
    pub logical_sector_bytes: Option<u64>,
    pub physical_sector_bytes: Option<u64>,
    pub read_ops_per_second: Option<f64>,
    pub write_ops_per_second: Option<f64>,
    pub in_flight: Option<u64>,
    pub read_bytes: Option<u64>,
    pub written_bytes: Option<u64>,
    pub read_bytes_per_second: Option<f64>,
    pub write_bytes_per_second: Option<f64>,
    pub busy_percent: Option<f64>,
}

#[derive(Default)]
pub struct Collector {
    #[cfg(target_os = "windows")]
    windows: windows::Collector,
    #[cfg(target_os = "linux")]
    previous: std::collections::BTreeMap<String, Counters>,
    #[cfg(target_os = "linux")]
    sampled: Option<std::time::Instant>,
    #[cfg(target_os = "linux")]
    inventory: std::collections::BTreeMap<String, DeviceInfo>,
    #[cfg(target_os = "linux")]
    inventory_sampled: Option<std::time::Instant>,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
struct Counters {
    read: u64,
    written: u64,
    busy_ms: u64,
    read_ops: u64,
    write_ops: u64,
    in_flight: u64,
    diskseq: Option<u64>,
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct DeviceInfo {
    model: Option<String>,
    rotational: Option<bool>,
    device_kind: Option<&'static str>,
    removable: Option<bool>,
    transport: Option<&'static str>,
    capacity_bytes: Option<u64>,
    logical_sector_bytes: Option<u64>,
    physical_sector_bytes: Option<u64>,
}

#[cfg(target_os = "linux")]
fn device_kind(name: &str, rotational: Option<bool>) -> Option<&'static str> {
    if name.starts_with("dm-") || name.starts_with("md") || name.starts_with("zram") {
        Some("Virtual")
    } else if name.starts_with("nvme") {
        Some("NVMe")
    } else {
        rotational.map(|value| if value { "HDD" } else { "Non-rotational" })
    }
}

#[cfg(target_os = "linux")]
fn flag(value: &str) -> Option<bool> {
    match value {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn transport(path: &std::path::Path) -> Option<&'static str> {
    let parts: Vec<_> = path.iter().filter_map(|part| part.to_str()).collect();
    if parts.iter().any(|part| {
        part.strip_prefix("usb")
            .is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
    }) {
        Some("USB")
    } else if parts.contains(&"nvme") {
        Some("NVMe")
    } else if parts.iter().any(|part| {
        part.strip_prefix("ata")
            .is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
    }) {
        Some("ATA")
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn device_info(name: &str) -> DeviceInfo {
    let root = std::path::Path::new("/sys/block").join(name);
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path))
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let rotational = read("queue/rotational").as_deref().and_then(flag);
    let transport = root.canonicalize().ok().and_then(|path| transport(&path));
    DeviceInfo {
        model: read("device/model"),
        rotational,
        device_kind: device_kind(name, rotational),
        removable: read("removable").as_deref().and_then(flag),
        transport,
        logical_sector_bytes: read("queue/logical_block_size").and_then(|s| s.parse().ok()),
        physical_sector_bytes: read("queue/physical_block_size").and_then(|s| s.parse().ok()),
        capacity_bytes: read("size")
            .and_then(|value| value.parse::<u64>().ok())
            .and_then(|sectors| sectors.checked_mul(512)),
    }
}

#[cfg(target_os = "linux")]
fn parse(line: &str) -> Option<(String, Counters)> {
    let fields: Vec<_> = line.split_whitespace().collect();
    let name = fields.get(2)?.to_string();
    Some((
        name,
        Counters {
            read: fields.get(5)?.parse::<u64>().ok()?.checked_mul(512)?,
            written: fields.get(9)?.parse::<u64>().ok()?.checked_mul(512)?,
            busy_ms: fields.get(12)?.parse().ok()?,
            read_ops: fields.get(3)?.parse().ok()?,
            write_ops: fields.get(7)?.parse().ok()?,
            in_flight: fields.get(11)?.parse().ok()?,
            diskseq: None,
        },
    ))
}

#[cfg(target_os = "linux")]
fn rate(current: u64, previous: u64, elapsed: f64) -> Option<f64> {
    if !elapsed.is_finite() || elapsed <= 0.0 {
        return None;
    }
    current
        .checked_sub(previous)
        .map(|delta| delta as f64 / elapsed)
}

impl Collector {
    #[cfg(target_os = "linux")]
    pub fn sample(&mut self) -> Vec<BlockDevice> {
        let Ok(raw) = std::fs::read_to_string("/proc/diskstats") else {
            self.previous.clear();
            self.sampled = None;
            self.inventory.clear();
            self.inventory_sampled = None;
            return Vec::new();
        };
        let now = std::time::Instant::now();
        let elapsed = self
            .sampled
            .map(|time| now.duration_since(time).as_secs_f64());
        let mut current: std::collections::BTreeMap<_, _> = raw
            .lines()
            .filter_map(parse)
            .filter(|(name, _)| {
                std::path::Path::new("/sys/block").join(name).exists()
                    && !name.starts_with("loop")
                    && !name.starts_with("ram")
            })
            .collect();
        for (name, counters) in &mut current {
            counters.diskseq = std::fs::read_to_string(
                std::path::Path::new("/sys/block")
                    .join(name)
                    .join("diskseq"),
            )
            .ok()
            .and_then(|value| value.trim().parse().ok());
        }
        let replaced = current.iter().any(|(name, counters)| {
            self.previous
                .get(name)
                .is_some_and(|prior| prior.diskseq != counters.diskseq)
        });
        let inventory_expired = match self.inventory_sampled {
            Some(time) => time.elapsed() >= std::time::Duration::from_secs(5),
            None => true,
        };
        if inventory_expired || replaced || current.keys().ne(self.inventory.keys()) {
            self.inventory = current
                .keys()
                .map(|name| (name.clone(), device_info(name)))
                .collect();
            self.inventory_sampled = Some(now);
        }
        let result = current
            .iter()
            .map(|(name, counters)| {
                let prior = self
                    .previous
                    .get(name)
                    .filter(|prior| prior.diskseq == counters.diskseq)
                    .zip(elapsed);
                BlockDevice {
                    name: name.clone(),
                    model: self.inventory.get(name).and_then(|info| info.model.clone()),
                    rotational: self.inventory.get(name).and_then(|info| info.rotational),
                    device_kind: self.inventory.get(name).and_then(|info| info.device_kind),
                    removable: self.inventory.get(name).and_then(|info| info.removable),
                    transport: self.inventory.get(name).and_then(|info| info.transport),
                    capacity_bytes: self
                        .inventory
                        .get(name)
                        .and_then(|info| info.capacity_bytes),
                    logical_sector_bytes: self
                        .inventory
                        .get(name)
                        .and_then(|info| info.logical_sector_bytes),
                    physical_sector_bytes: self
                        .inventory
                        .get(name)
                        .and_then(|info| info.physical_sector_bytes),
                    read_ops_per_second: prior
                        .and_then(|(p, t)| rate(counters.read_ops, p.read_ops, t)),
                    write_ops_per_second: prior
                        .and_then(|(p, t)| rate(counters.write_ops, p.write_ops, t)),
                    in_flight: Some(counters.in_flight),
                    read_bytes: Some(counters.read),
                    written_bytes: Some(counters.written),
                    read_bytes_per_second: prior.and_then(|(p, t)| rate(counters.read, p.read, t)),
                    write_bytes_per_second: prior
                        .and_then(|(p, t)| rate(counters.written, p.written, t)),
                    busy_percent: prior
                        .and_then(|(p, t)| rate(counters.busy_ms, p.busy_ms, t))
                        .map(|value| (value / 10.0).min(100.0)),
                }
            })
            .collect();
        self.previous = current;
        self.sampled = Some(now);
        result
    }

    #[cfg(target_os = "windows")]
    pub fn sample(&mut self) -> Vec<BlockDevice> {
        self.windows.sample()
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    pub fn sample(&mut self) -> Vec<BlockDevice> {
        Vec::new()
    }
}

#[cfg(target_os = "windows")]
mod windows;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn converts_diskstats_sectors() {
        let (name, counters) = parse("8 0 sda 1 0 20 0 2 0 40 0 0 50 0").unwrap();
        assert_eq!(name, "sda");
        assert_eq!(counters.read, 10240);
        assert_eq!(counters.written, 20480);
        assert_eq!(counters.busy_ms, 50);
        assert_eq!(counters.read_ops, 1);
        assert_eq!(counters.write_ops, 2);
        assert_eq!(counters.in_flight, 0);
        assert!(parse("8 0 sda").is_none());
    }

    #[test]
    fn classifies_devices_without_guessing_transport() {
        assert_eq!(device_kind("nvme0n1", Some(false)), Some("NVMe"));
        assert_eq!(device_kind("sda", Some(true)), Some("HDD"));
        assert_eq!(device_kind("sdb", Some(false)), Some("Non-rotational"));
        assert_eq!(device_kind("dm-0", Some(true)), Some("Virtual"));
        assert_eq!(device_kind("sdc", None), None);
        assert_eq!(flag("1"), Some(true));
        assert_eq!(flag("0"), Some(false));
        assert_eq!(flag("2"), None);
    }

    #[test]
    fn handles_counter_reset_and_invalid_interval() {
        assert_eq!(rate(200, 100, 2.0), Some(50.0));
        assert_eq!(rate(100, 200, 2.0), None);
        assert_eq!(rate(200, 100, 0.0), None);
    }
}
