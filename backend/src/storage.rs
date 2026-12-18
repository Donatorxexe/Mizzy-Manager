use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BlockDevice {
    pub name: String,
    pub read_bytes: u64,
    pub written_bytes: u64,
    pub read_bytes_per_second: Option<f64>,
    pub write_bytes_per_second: Option<f64>,
    pub busy_percent: Option<f64>,
}

#[derive(Default)]
pub struct Collector {
    #[cfg(target_os = "linux")]
    previous: std::collections::BTreeMap<String, Counters>,
    #[cfg(target_os = "linux")]
    sampled: Option<std::time::Instant>,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
struct Counters {
    read: u64,
    written: u64,
    busy_ms: u64,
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
            return Vec::new();
        };
        let now = std::time::Instant::now();
        let elapsed = self
            .sampled
            .map(|time| now.duration_since(time).as_secs_f64());
        let current: std::collections::BTreeMap<_, _> = raw
            .lines()
            .filter_map(parse)
            .filter(|(name, _)| {
                std::path::Path::new("/sys/block").join(name).exists()
                    && !name.starts_with("loop")
                    && !name.starts_with("ram")
            })
            .collect();
        let result = current
            .iter()
            .map(|(name, counters)| {
                let prior = self.previous.get(name).zip(elapsed);
                BlockDevice {
                    name: name.clone(),
                    read_bytes: counters.read,
                    written_bytes: counters.written,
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

    #[cfg(not(target_os = "linux"))]
    pub fn sample(&mut self) -> Vec<BlockDevice> {
        Vec::new()
    }
}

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
        assert!(parse("8 0 sda").is_none());
    }

    #[test]
    fn handles_counter_reset_and_invalid_interval() {
        assert_eq!(rate(200, 100, 2.0), Some(50.0));
        assert_eq!(rate(100, 200, 2.0), None);
        assert_eq!(rate(200, 100, 0.0), None);
    }
}
