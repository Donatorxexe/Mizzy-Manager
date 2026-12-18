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
    ["gpu", "usb", "displays", "cooling", "wireless"]
        .into_iter()
        .zip(support)
        .map(|(module, support)| Capability { module, support })
        .collect()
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
        assert_eq!(entries.len(), 5);
    }
}
