use crate::ProcessSnapshot;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct Activity {
    pub category: &'static str,
    pub title: &'static str,
    pub instances: usize,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    pub longest_runtime_seconds: u64,
}

fn identify(name: &str) -> Option<(&'static str, &'static str)> {
    // Match executable basenames only. Never inspect command lines or infer
    // a game from its launcher, compatibility layer or overlay.
    let mut buffer = [0_u8; 32];
    let bytes = buffer.get_mut(..name.len())?;
    bytes.copy_from_slice(name.as_bytes());
    bytes.make_ascii_lowercase();
    let name = std::str::from_utf8(bytes).ok()?;
    match name.strip_suffix(".exe").unwrap_or(name) {
        "beamng.drive.x64" => Some(("Game", "BeamNG.drive")),
        "rocketleague" => Some(("Game", "Rocket League")),
        "fifa22" => Some(("Game", "FIFA 22")),
        "cs2" => Some(("Game", "Counter-Strike 2")),
        "steam" => Some(("Launcher", "Steam")),
        "heroic" => Some(("Launcher", "Heroic")),
        "lutris" => Some(("Launcher", "Lutris")),
        "faugus-launcher" => Some(("Launcher", "Faugus")),
        "beammp-launcher" => Some(("Launcher", "BeamMP")),
        "epicgameslauncher" => Some(("Launcher", "Epic Games")),
        "gamescope" => Some(("Tool", "Gamescope")),
        "gamemoded" => Some(("Tool", "GameMode")),
        "wine" | "wine64" | "wineserver" => Some(("Tool", "Wine")),
        _ => None,
    }
}

pub fn summarize(processes: &[ProcessSnapshot]) -> Vec<Activity> {
    // The catalog bounds both the map and wire size regardless of PID count.
    let mut groups = BTreeMap::new();
    for process in processes {
        let Some((category, title)) = identify(&process.name) else {
            continue;
        };
        let activity = groups.entry((category, title)).or_insert(Activity {
            category,
            title,
            instances: 0,
            cpu_percent: 0.0,
            memory_bytes: 0,
            longest_runtime_seconds: 0,
        });
        activity.instances += 1;
        activity.cpu_percent += f64::from(process.cpu_percent);
        activity.memory_bytes = activity.memory_bytes.saturating_add(process.memory_bytes);
        let longest = &mut activity.longest_runtime_seconds;
        *longest = (*longest).max(process.runtime_seconds);
    }
    groups.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(name: &str, pid: u32) -> ProcessSnapshot {
        ProcessSnapshot {
            pid,
            name: name.into(),
            cpu_percent: 75.0,
            memory_bytes: 1024,
            parent_pid: None,
            runtime_seconds: u64::from(pid),
            read_bytes_delta: 0,
            written_bytes_delta: 0,
            read_bytes: 0,
            written_bytes: 0,
        }
    }

    #[test]
    fn exact_names_only() {
        for name in ["", "SteamHelper", "FIFA22.exe.bak", "java", "wine game.exe"] {
            assert!(identify(name).is_none());
        }
        assert!(identify(&"x".repeat(256)).is_none());
        assert_eq!(identify("HEROIC.EXE"), Some(("Launcher", "Heroic")));
        let beam = identify("BeamNG.drive.x64.exe");
        assert_eq!(beam, Some(("Game", "BeamNG.drive")));
    }

    #[test]
    fn groups_instances_and_orders_games_first() {
        let rows = summarize(&[
            process("wine64", 1),
            process("Steam", 2),
            process("RocketLeague.EXE", 3),
            process("wineserver", 4),
        ]);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].title, "Rocket League");
        assert_eq!(rows[1].category, "Launcher");
        assert_eq!(rows[2].category, "Tool");
        assert_eq!(rows[2].instances, 2);
        assert_eq!(rows[2].cpu_percent, 150.0);
        assert_eq!(rows[2].memory_bytes, 2048);
        assert_eq!(rows[2].longest_runtime_seconds, 4);
    }

    #[test]
    fn idle_game_survives_dashboard_cutoff() {
        let mut processes: Vec<_> = (0..400).map(|pid| process("other", pid)).collect();
        let mut game = process("FIFA22.exe", 401);
        game.memory_bytes = 0;
        game.cpu_percent = 0.0;
        processes.push(game);
        assert_eq!(summarize(&processes)[0].title, "FIFA 22");
        let leaders = crate::select_processes(processes);
        assert!(summarize(&leaders).is_empty());
    }
}
