pub mod devices;
pub mod gaming;
pub mod platform;
pub mod storage;
pub mod telemetry;

use serde::Serialize;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{Components, Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System};

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize)]
pub struct DiskSnapshot {
    pub name: String,
    pub mount_point: String,
    pub filesystem: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkSnapshot {
    pub name: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub rx_bytes_per_second: f64,
    pub tx_bytes_per_second: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub parent_pid: Option<u32>,
    pub runtime_seconds: u64,
    pub read_bytes_delta: u64,
    pub written_bytes_delta: u64,
    pub read_bytes: u64,
    pub written_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SensorSnapshot {
    pub label: String,
    pub temperature_c: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    pub schema_version: u32,
    pub timestamp_unix_ms: u128,
    pub hostname: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
    pub cpu_count: usize,
    pub cpu_brand: String,
    pub cpu_frequency_mhz: Vec<u64>,
    pub platform: platform::PlatformSnapshot,
    pub cpu_usage_percent: f32,
    pub memory_total_bytes: u64,
    pub memory_used_bytes: u64,
    pub process_count: usize,
    pub uptime_seconds: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub disks: Vec<DiskSnapshot>,
    pub block_devices: Vec<storage::BlockDevice>,
    pub networks: Vec<NetworkSnapshot>,
    pub processes: Vec<ProcessSnapshot>,
    pub gaming_activity: Vec<gaming::Activity>,
    pub sensors: Vec<SensorSnapshot>,
    pub core_usage: Vec<f32>,
    pub gpu: Vec<devices::DeviceReading>,
    pub usb: Vec<devices::DeviceReading>,
    pub displays: Vec<devices::DeviceReading>,
    pub cooling: Vec<devices::DeviceReading>,
    pub gaming: Vec<devices::DeviceReading>,
    pub wireless: Vec<devices::DeviceReading>,
    pub diagnostics: Vec<devices::DeviceReading>,
    pub hardware_metrics: Vec<telemetry::HardwareMetric>,
    pub collector_cpu_percent: Option<f32>,
    pub collector_memory_bytes: Option<u64>,
    pub collection_duration_ms: f64,
    pub capabilities: Vec<telemetry::Capability>,
}

const INVENTORY_INTERVAL: Duration = Duration::from_secs(5);

struct DeviceInventory {
    #[cfg(target_os = "windows")]
    gpu: Vec<devices::DeviceReading>,
    usb: Vec<devices::DeviceReading>,
    displays: Vec<devices::DeviceReading>,
    gaming: Vec<devices::DeviceReading>,
    wireless: Vec<devices::DeviceReading>,
    diagnostics: Vec<devices::DeviceReading>,
}

impl DeviceInventory {
    fn collect() -> Self {
        Self {
            #[cfg(target_os = "windows")]
            gpu: devices::gpu(),
            usb: devices::usb(),
            displays: devices::displays(),
            gaming: devices::gaming(),
            wireless: devices::wireless(),
            diagnostics: devices::diagnostics(),
        }
    }
}

/// Keeps sysinfo's cache alive between samples in watch mode.
pub struct SystemCollector {
    system: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    last_network_sample: Instant,
    inventory: DeviceInventory,
    last_inventory_sample: Instant,
    identity: telemetry::Identity,
    last_slow_sample: Instant,
    platform: platform::PlatformSnapshot,
    storage: storage::Collector,
}

impl SystemCollector {
    pub fn new() -> Self {
        // Load only what this dashboard slice needs; defer expensive process
        // details and thread enumeration until a dedicated module requests them.
        let mut system = System::new();
        system.refresh_cpu_all();
        system.refresh_memory();
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .without_tasks(),
        );

        // CPU usage is calculated from two measurements, not one.
        thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_usage();

        Self {
            system,
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            components: Components::new_with_refreshed_list(),
            last_network_sample: Instant::now(),
            inventory: DeviceInventory::collect(),
            last_inventory_sample: Instant::now(),
            identity: telemetry::Identity::collect(),
            last_slow_sample: Instant::now(),
            platform: platform::collect(),
            storage: storage::Collector::default(),
        }
    }

    pub fn snapshot(&mut self) -> SystemSnapshot {
        let started = Instant::now();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .without_tasks(),
        );

        if self.last_inventory_sample.elapsed() >= INVENTORY_INTERVAL {
            self.inventory = DeviceInventory::collect();
            self.platform = platform::collect();
            self.last_inventory_sample = Instant::now();
        }

        if self.last_slow_sample.elapsed() >= Duration::from_secs(3) {
            self.system.refresh_cpu_frequency();
            self.disks.refresh(true);
            self.components.refresh(true);
            self.last_slow_sample = Instant::now();
        }
        self.networks.refresh(true);
        let elapsed = self.last_network_sample.elapsed().as_secs_f64().max(0.001);
        self.last_network_sample = Instant::now();
        let disks = self
            .disks
            .iter()
            .map(|disk| DiskSnapshot {
                name: disk.name().to_string_lossy().into_owned(),
                mount_point: disk.mount_point().to_string_lossy().into_owned(),
                filesystem: disk.file_system().to_string_lossy().into_owned(),
                total_bytes: disk.total_space(),
                available_bytes: disk.available_space().min(disk.total_space()),
            })
            .collect();
        let networks = self
            .networks
            .iter()
            .map(|(name, data)| NetworkSnapshot {
                name: name.clone(),
                received_bytes: data.total_received(),
                transmitted_bytes: data.total_transmitted(),
                rx_bytes_per_second: data.received() as f64 / elapsed,
                tx_bytes_per_second: data.transmitted() as f64 / elapsed,
            })
            .collect();

        let mut processes: Vec<_> = self
            .system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessSnapshot {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                cpu_percent: telemetry::nonnegative(process.cpu_usage()),
                memory_bytes: process.memory(),
                parent_pid: process.parent().map(|pid| pid.as_u32()),
                runtime_seconds: process.run_time(),
                read_bytes_delta: process.disk_usage().read_bytes,
                written_bytes_delta: process.disk_usage().written_bytes,
                read_bytes: process.disk_usage().total_read_bytes,
                written_bytes: process.disk_usage().total_written_bytes,
            })
            .collect();
        let own_pid = sysinfo::Pid::from_u32(std::process::id());
        let own = self.system.process(own_pid);
        let collector_cpu_percent = own.map(|p| telemetry::nonnegative(p.cpu_usage()));
        let collector_memory_bytes = own.map(|p| p.memory());
        let gaming_activity = gaming::summarize(&processes);
        processes = select_processes(processes);
        let sensors = self
            .components
            .iter()
            .filter_map(|component| {
                component
                    .temperature()
                    .filter(|t| t.is_finite())
                    .map(|temperature_c| SensorSnapshot {
                        label: component.label().to_owned(),
                        temperature_c,
                    })
            })
            .collect();
        let core_usage = self
            .system
            .cpus()
            .iter()
            .map(|cpu| telemetry::nonnegative(cpu.cpu_usage()).min(100.0))
            .collect();

        let cpu_brand = self
            .system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().trim().to_owned())
            .filter(|brand| !brand.is_empty())
            .unwrap_or_else(|| "Unknown".to_owned());

        let timestamp_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or_default();

        #[cfg(target_os = "windows")]
        let gpu = self.inventory.gpu.clone();
        #[cfg(not(target_os = "windows"))]
        let gpu = devices::gpu();
        let cooling = devices::cooling();
        let hardware_metrics = telemetry::hardware_metrics(&gpu, &cooling);

        SystemSnapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            timestamp_unix_ms,
            hostname: self.identity.hostname.clone(),
            os_name: self.identity.os_name.clone(),
            os_version: self.identity.os_version.clone(),
            kernel_version: self.identity.kernel_version.clone(),
            cpu_count: self.system.cpus().len(),
            cpu_brand,
            cpu_frequency_mhz: self
                .system
                .cpus()
                .iter()
                .map(|cpu| cpu.frequency())
                .collect(),
            platform: self.platform.clone(),
            cpu_usage_percent: telemetry::nonnegative(self.system.global_cpu_usage()).min(100.0),
            memory_total_bytes: self.system.total_memory(),
            memory_used_bytes: self.system.used_memory().min(self.system.total_memory()),
            process_count: self.system.processes().len(),
            uptime_seconds: System::uptime(),
            swap_total_bytes: self.system.total_swap(),
            swap_used_bytes: self.system.used_swap().min(self.system.total_swap()),
            disks,
            block_devices: self.storage.sample(),
            networks,
            processes,
            gaming_activity,
            sensors,
            core_usage,
            gpu,
            usb: self.inventory.usb.clone(),
            displays: self.inventory.displays.clone(),
            cooling,
            hardware_metrics,
            gaming: self.inventory.gaming.clone(),
            wireless: self.inventory.wireless.clone(),
            diagnostics: self.inventory.diagnostics.clone(),
            collector_cpu_percent,
            collector_memory_bytes,
            collection_duration_ms: started.elapsed().as_secs_f64() * 1000.0,
            capabilities: telemetry::capabilities(),
        }
    }
}

// Include CPU and I/O leaders even when their memory footprint is small.
fn select_processes(mut processes: Vec<ProcessSnapshot>) -> Vec<ProcessSnapshot> {
    let mut selected = std::collections::BTreeMap::new();
    processes.sort_unstable_by_key(|p| (std::cmp::Reverse(p.memory_bytes), p.pid));
    for process in processes.iter().take(100) {
        selected.insert(process.pid, process.clone());
    }
    processes.sort_unstable_by(|a, b| {
        b.cpu_percent
            .total_cmp(&a.cpu_percent)
            .then(a.pid.cmp(&b.pid))
    });
    for process in processes.iter().take(100) {
        selected.insert(process.pid, process.clone());
    }
    processes.sort_unstable_by_key(|p| {
        (
            std::cmp::Reverse(p.read_bytes_delta.saturating_add(p.written_bytes_delta)),
            p.pid,
        )
    });
    for process in processes.iter().take(100) {
        selected.insert(process.pid, process.clone());
    }
    let mut result: Vec<_> = selected.into_values().collect();
    result.sort_unstable_by_key(|p| (std::cmp::Reverse(p.memory_bytes), p.pid));
    result
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_has_stable_schema_and_valid_ranges() {
        let mut collector = SystemCollector::new();
        let snapshot = collector.snapshot();
        assert_eq!(snapshot.schema_version, SNAPSHOT_SCHEMA_VERSION);
        assert_eq!(snapshot.cpu_frequency_mhz.len(), snapshot.cpu_count);
        assert!(snapshot.processes.len() <= 300);
        assert!(snapshot.cpu_usage_percent.is_finite());
        assert!((0.0..=100.0).contains(&snapshot.cpu_usage_percent));
        assert!(snapshot.memory_used_bytes <= snapshot.memory_total_bytes);
        assert!(snapshot.swap_used_bytes <= snapshot.swap_total_bytes);
        assert!(snapshot
            .disks
            .iter()
            .all(|d| d.available_bytes <= d.total_bytes));
    }

    #[test]
    fn process_selection_includes_cpu_and_io_leaders() {
        let processes = (0..400)
            .map(|pid| ProcessSnapshot {
                pid,
                name: String::new(),
                cpu_percent: if pid == 399 { 99.0 } else { 0.0 },
                memory_bytes: 400 - u64::from(pid),
                parent_pid: None,
                runtime_seconds: 0,
                read_bytes_delta: if pid == 398 { 4096 } else { 0 },
                written_bytes_delta: 0,
                read_bytes: 0,
                written_bytes: 0,
            })
            .collect();
        let selected = select_processes(processes);
        assert!(selected.len() <= 300);
        assert!(selected.iter().any(|p| p.pid == 399));
        assert!(selected.iter().any(|p| p.pid == 398));
    }

    #[test]
    fn inventory_is_cached_until_refresh_is_due() {
        let mut collector = SystemCollector::new();
        collector.inventory.usb = vec![devices::DeviceReading {
            title: "test sentinel".to_owned(),
            detail: String::new(),
        }];
        collector.last_inventory_sample = Instant::now();
        assert_eq!(collector.snapshot().usb[0].title, "test sentinel");

        collector.last_inventory_sample = Instant::now() - INVENTORY_INTERVAL;
        let snapshot = collector.snapshot();
        assert!(snapshot.usb.iter().all(|d| d.title != "test sentinel"));
    }

    #[test]
    fn snapshot_serializes_to_json() {
        let mut collector = SystemCollector::new();
        let json = serde_json::to_string(&collector.snapshot()).unwrap();
        assert!(json.contains("\"schema_version\":1"));
        assert!(json.contains("\"gaming_activity\":["));
        assert!(json.contains("\"memory_total_bytes\""));
    }
}
