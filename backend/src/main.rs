use mizzy_manager_backend::SystemCollector;
use std::env;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

struct Options {
    watch: bool,
    interval: Duration,
    samples: Option<u64>,
}

fn parse_options() -> Result<Options, String> {
    let mut watch = false;
    let mut samples = None;
    let mut interval_ms = 1_000_u64;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--watch" => watch = true,
            "--interval-ms" => {
                let value = args.next().ok_or("--interval-ms requires a number")?;
                interval_ms = value
                    .parse::<u64>()
                    .map_err(|_| "interval must be a positive integer")?;
                if interval_ms < 250 {
                    return Err("minimum supported interval is 250 ms".to_owned());
                }
            }
            "--samples" => {
                let value = args.next().ok_or("--samples requires a number")?;
                let count = value.parse::<u64>().map_err(|_| "invalid sample count")?;
                if count == 0 {
                    return Err("sample count must be positive".to_owned());
                }
                samples = Some(count);
            }
            "--help" | "-h" => {
                println!(
                    "Mizzy Manager backend prototype

Usage:
  mizzy-manager-backend [--watch] [--interval-ms N] [--samples N]

Options:
  --watch             Emit newline-delimited JSON snapshots continuously
  --interval-ms N     Sampling interval in milliseconds (minimum 250; default 1000)
  --samples N         Stop after N snapshots (requires --watch)
  -h, --help          Show this help"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if samples.is_some() && !watch {
        return Err("--samples requires --watch".to_owned());
    }

    Ok(Options {
        watch,
        samples,
        interval: Duration::from_millis(interval_ms),
    })
}

fn remaining_delay(interval: Duration, work: Duration) -> Duration {
    interval.saturating_sub(work)
}

fn main() {
    let options = match parse_options() {
        Ok(options) => options,
        Err(error) => {
            eprintln!("Argument error: {error}");
            std::process::exit(2);
        }
    };

    let mut collector = SystemCollector::new();
    let mut remaining = options.samples;
    loop {
        let cycle = Instant::now();
        let snapshot = collector.snapshot();
        let stdout = io::stdout();
        let mut output = stdout.lock();

        let json = match serde_json::to_vec(&snapshot) {
            Ok(json) => json,
            Err(error) => {
                eprintln!("Serialization error: {error}");
                std::process::exit(1);
            }
        };

        if let Err(error) = output
            .write_all(&json)
            .and_then(|_| output.write_all(b"\n"))
            .and_then(|_| output.flush())
        {
            eprintln!("Output error: {error}");
            std::process::exit(1);
        }

        drop(output);
        if !options.watch {
            break;
        }
        if let Some(count) = remaining.as_mut() {
            *count -= 1;
            if *count == 0 {
                break;
            }
        }
        // Include encoding and pipe backpressure. Never replay missed ticks.
        let delay = remaining_delay(options.interval, cycle.elapsed());
        if !delay.is_zero() {
            thread::sleep(delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cadence_accounts_for_work_and_overruns() {
        for ms in [500, 1000, 2000, 3000] {
            let interval = Duration::from_millis(ms);
            let work = Duration::from_millis(37);
            assert_eq!(remaining_delay(interval, work) + work, interval);
            assert_eq!(remaining_delay(interval, interval), Duration::ZERO);
            assert_eq!(remaining_delay(interval, interval + work), Duration::ZERO);
        }
    }
}
