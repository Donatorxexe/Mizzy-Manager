# Physical validation protocol

Status: planned, not executed. Applies only to Evolution 2.0 prototype.

## Preparation

- Record exact CI run, commit, OS version, Qt version and package hash.
- Extract into a fresh user-owned directory; keep the original Evolution untouched.
- Verify manifest using Python 3.11+ and tools/bundle_manifest.py.
- Do not run as administrator or root.
- Close the prototype to stop the backend; confirm no orphan process remains.

## Test matrix

| Area | Linux | Windows | Pass condition |
|---|---|---|---|
| Startup | KDE Wayland | Desktop session | UI opens and live metrics arrive |
| CPU/RAM | System monitor | Task Manager | Comparable readings under stable load |
| GPU | AMD sysfs | Registered inventory | Correctly labelled supported data; no fabricated live metrics |
| USB | Attach/remove ordinary device | Registered inventory | Linux refreshes; Windows does not claim presence |
| Displays | Current session | Current session | Reported scope is accurate |
| Network | Idle and normal traffic | Idle and normal traffic | Nonnegative rates and no crash |
| Restart | Stop/start backend | Stop/start backend | Live state recovers |
| Exit | Close window | Close window | Backend exits |
| Stability | 30-minute normal session | 30-minute normal session | No crash or persistent stall |

## Performance

Record idle baseline and prototype running under equivalent conditions. Measure frontend and backend CPU and memory separately using the OS monitor. Run the finite benchmark with 120 samples and retain benchmark JSON. Record startup time, median and maximum collection latency, and observed memory at start/end. No pass threshold is asserted until baseline measurements exist.

## Result template

Commit:
CI run:
OS / session:
Package SHA-256:
Hardware:
Test:
Expected:
Observed:
Pass / fail / not tested:
Evidence:
Next action:

Avoid including private hostnames, process names or other identifying details in shared reports.
