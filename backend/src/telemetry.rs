use serde::Serialize;
use sysinfo::System;

pub(crate) struct Identity {
    pub hostname: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
}

impl Identity {
    pub fn collect() -> Self {
        Self {
            hostname: System::host_name(),
            os_name: System::name(),
            os_version: System::os_version(),
            kernel_version: System::kernel_version(),
        }
    }
}

pub(crate) fn nonnegative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Capability {
    pub module: &'static str,
    pub support: &'static str,
}

pub(crate) fn capabilities() -> Vec<Capability> {
    let platform = std::env::consts::OS;
    let support = match platform {
        "linux" => ["partial", "inventory", "inventory", "partial", "partial"],
        "windows" => [
            "registered",
            "registered",
            "partial",
            "unsupported",
            "registered",
        ],
        _ => ["unsupported"; 5],
    };
    let mut entries: Vec<_> = ["gpu", "usb", "displays", "cooling", "wireless"]
        .into_iter()
        .zip(support)
        .map(|(module, support)| Capability { module, support })
        .collect();
    entries.push(Capability {
        module: "block_devices",
        support: if matches!(platform, "linux" | "windows") {
            "partial"
        } else {
            "unsupported"
        },
    });
    entries.push(Capability {
        module: "platform",
        support: if matches!(platform, "linux" | "windows") {
            "partial"
        } else {
            "unsupported"
        },
    });
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_invalid_metrics() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0] {
            assert_eq!(nonnegative(value), 0.0);
        }
        assert_eq!(nonnegative(25.0), 25.0);
    }

    #[test]
    fn capability_names_are_unique() {
        let entries = capabilities();
        let names: std::collections::HashSet<_> =
            entries.iter().map(|entry| entry.module).collect();
        assert_eq!(names.len(), entries.len());
        assert_eq!(entries.len(), 7);
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HardwareMetric {
    pub source: &'static str,
    pub label: String,
    pub value: f64,
    pub unit: &'static str,
}

pub(crate) fn hardware_metrics(
    gpu: &[crate::devices::DeviceReading],
    cooling: &[crate::devices::DeviceReading],
) -> Vec<HardwareMetric> {
    let mut metrics = Vec::new();
    for (source, readings) in [("gpu", gpu), ("hwmon", cooling)] {
        for reading in readings {
            for (suffix, unit) in [
                (" bytes", "bytes"),
                ("%", "percent"),
                (" RPM", "rpm"),
                (" °C", "celsius"),
                (" W", "watts"),
                (" V", "volts"),
            ] {
                if let Some(raw) = reading.detail.strip_suffix(suffix) {
                    if let Ok(value) = raw.parse::<f64>() {
                        if value.is_finite()
                            && (unit == "celsius" || value >= 0.0)
                            && (unit != "percent" || value <= 100.0)
                        {
                            metrics.push(HardwareMetric {
                                source,
                                label: reading.title.clone(),
                                value,
                                unit,
                            });
                        }
                    }
                    break;
                }
            }
        }
    }
    metrics
}

#[cfg(test)]
mod hardware_tests {
    use super::*;
    use crate::devices::DeviceReading;

    #[test]
    fn extracts_numeric_metrics_without_inventing_missing_values() {
        let gpu = [
            DeviceReading {
                title: "VRAM".to_owned(),
                detail: "1024 bytes".to_owned(),
            },
            DeviceReading {
                title: "Driver".to_owned(),
                detail: "amdgpu".to_owned(),
            },
        ];
        let cooling = [DeviceReading {
            title: "Temperature".to_owned(),
            detail: "42.5 °C".to_owned(),
        }];
        let metrics = hardware_metrics(&gpu, &cooling);
        assert_eq!(metrics.len(), 2);
        assert_eq!(metrics[0].value, 1024.0);
        assert_eq!(metrics[1].unit, "celsius");
    }
}
