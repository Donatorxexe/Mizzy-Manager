use std::process::Command;

fn backend() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mizzy-manager-backend"))
}

#[test]
fn default_command_emits_one_json_snapshot() {
    let output = backend().output().expect("launch backend");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert_eq!(stdout.lines().count(), 1);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(value["schema_version"], 1);
    assert!(value["collection_duration_ms"].as_f64().unwrap() >= 0.0);
    assert!(value["capabilities"].is_array());
    assert!(value["cpu_usage_percent"].as_f64().is_some());
    assert!(value["memory_total_bytes"].as_u64().unwrap_or(0) > 0);
    for field in [
        "disks",
        "networks",
        "processes",
        "sensors",
        "gpu",
        "usb",
        "displays",
        "cooling",
        "gaming",
        "wireless",
        "diagnostics",
    ] {
        assert!(value[field].is_array(), "missing array: {field}");
    }
}

#[test]
fn invalid_arguments_exit_with_usage_error() {
    for args in [
        vec!["--unknown"],
        vec!["--samples", "3"],
        vec!["--watch", "--samples", "0"],
        vec!["--watch", "--samples"],
        vec!["--interval-ms"],
        vec!["--interval-ms", "abc"],
        vec!["--interval-ms", "249"],
    ] {
        let output = backend().args(args).output().expect("launch backend");
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Argument error"));
    }
}

#[test]
fn help_exits_successfully() {
    let output = backend().arg("--help").output().expect("launch backend");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("--watch"));
}

#[test]
fn bounded_watch_emits_three_snapshots() {
    let output = backend()
        .args(["--watch", "--interval-ms", "250", "--samples", "3"])
        .output()
        .expect("launch backend");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    let snapshots: Vec<serde_json::Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSON"))
        .collect();
    assert_eq!(snapshots.len(), 3);
    assert!(snapshots.iter().all(|value| value["schema_version"] == 1));
}
