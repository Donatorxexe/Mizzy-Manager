# Prototype validation log

Do not mark a platform as supported until a native build and runtime test have been completed on that platform.

| Check | Linux | Windows |
|---|---|---|
| Rust stable toolchain | CI #39 passed | CI #39 passed |
| Backend compile | CI #39 passed | CI #39 passed |
| Backend JSON output | CI #39 serialization test passed | CI #39 serialization test passed |
| Qt 6 Quick / QuickControls2 | Pending | Pending |
| Frontend compile | CI #39 passed | New CI job pending |
| UI runtime | Pending | Pending |
| CPU/memory correctness | Pending | Pending |
| Idle resource benchmark | Pending | Pending |

## Benchmark method

Record, for each OS and build mode:
- Application/backend idle RAM after warm-up.
- Peak RAM during a defined monitoring workload.
- Average CPU usage over a fixed idle interval.
- CPU usage during refresh workload.
- Cold and warm startup time.
- Sampling interval and enabled collectors.
- OS version, CPU, RAM, Qt version, Rust version and build flags.

Compare equivalent features and sampling rates. Do not compare unlike workloads or infer that Rust is automatically more efficient than Go.

## 2026-12-18 audit

CI #39 validated commit `5110e97b9d08b994180e7888675658b3f8f92bf21bba57097a325f362e9c6c8b`. Later changes require fresh CI. Added Windows Qt 6.8.3/MSVC build job in `eaa1865b5127`; tightened missing/invalid memory metric rejection in `d99a7cbb0dbc`. Neither change has been independently runtime-tested. No physical platform validation claimed. Windows device adapters remain empty for GPU, USB, displays, cooling, wireless and diagnostics. Inventory refresh cadence and missing Cargo.lock need review. Add parser regression tests next.

## CI #45 — Qt regression evidence

Run 50279691351, commit `b99801529e51ee28adba6983348ed969398834e1028749e1a263ce95d6742e34`: Rust Linux and Windows formatting, tests, Clippy and release builds passed. Qt Ubuntu configuration, build and CTest passed. Qt Windows configuration failed before compilation; tests skipped. Runner correction in `37e67b48cf68` awaits CI #48. Inventory optimization CI #46/#47 pending at time of recording. No native physical runtime tests performed.

## Framing hardening block

CI #46 passed Rust Linux/Windows and Qt Linux; Windows Qt configuration failed before the runner correction. Added bounded incremental JSON framing, discard-until-newline recovery, history reset on restart and failed-start watchdog handling. Added fragmented/oversized frame regression coverage. New block requires CI validation; no native runtime tests performed.

## CI #48 Windows configuration

Job 155083380849 detected MSVC 19.44 and installed Qt successfully, then qmlimportscanner reported no such file or directory for the frontend path containing A vingança. Stage a copy at frontend-windows in CI only; Unicode path handling is a suspected cause, not proven. Repository paths unchanged. New CI pending.

## CLI integration block

Added executable-level integration tests for one-shot JSON, required array fields, invalid arguments and help. Existing cargo test --all-targets runs these on both CI platforms. Watch-mode lifecycle and physical UI/backend integration remain untested. CI #49 Rust both platforms and Qt Ubuntu passed; Windows pending at inspection. New tests not executed locally.

## Bounded watch integration

Added optional --samples N with --watch, allowing finite capture and automated NDJSON integration tests without terminating a child process externally. Existing unlimited watch remains default. Tests cover three snapshots and invalid sample options. CI pending; no local execution.

## Windows inventory phase 1

Added Windows desktop-session primary display dimensions and monitor count via GetSystemMetrics (not physical panel resolution or per-monitor enumeration), OS/kernel version via sysinfo, and .exe PATH detection. No subprocesses or elevated permissions introduced. GPU, USB, cooling and wireless Windows adapters remain unavailable. CI and physical validation pending.

## CI #51 and #53 follow-up

CI #51 completed successfully across all four jobs. CI #53 Ubuntu Rust job 155086255711 passed all seven tests but failed Clippy needless_bool in executable_exists. Split platform-specific implementations without suppressing lint. Other #53 jobs pending at inspection; correction requires CI. No local execution.

## Windows inventory phase 2

Read-only Windows registry inventory for registered PCI display adapters and USB entries via Windows-only winreg dependency. Results explicitly label presence as unverified: registry records can include disconnected devices. No GPU utilisation/VRAM data, no live USB presence claims. Results capped at 128 per category. GPU inventory currently follows existing GPU polling cadence; performance not measured. CI #53 Windows Rust passed before this change. New dependency and code require CI validation; no local or physical tests.

## Windows inventory phase 3

CI #52 completed successfully (all four jobs). Windows registered GPU inventory now shares five-second inventory cache; Linux live GPU cadence unchanged. Windows wireless category adds registered Bluetooth bus entries only, not Wi-Fi or radio state; presence remains unverified. CI pending, no physical measurements.

## Backend telemetry and sampling block

Static OS identity cached for collector lifetime; disks and temperatures refreshed every three seconds, network and CPU remain live. Deterministic process ordering, finite nonnegative CPU values and bounded memory/disk counters. Additive schema-1 fields collection_duration_ms and capabilities describe collection latency and implementation coverage (not hardware presence). Bluetooth inventory includes BTHENUM. Python benchmark captures finite NDJSON and reports median/max collection latency, wall time and payload size; excludes startup and serialization from collection_duration_ms. No benchmark or local tests executed. CI pending. GPU/VRAM Windows live metrics, Wi-Fi and cooling remain incomplete.

## Frontend telemetry integration

CI #54 green; #55 failed rustfmt on registry let-else (both Rust jobs), both Qt jobs passed. Fixed exact formatting diff. Frontend exposes live state, optional collection latency and capability list, handles absent telemetry for older schema-1 backends, rejects invalid swap ranges, and marks stopped state. Added Qt regression test and dashboard/diagnostic bindings. New CI pending; no local runtime or visual validation.

## Integrated distribution block

CI frontend jobs now depend on successful backend builds, download matching OS artifacts, assemble Linux tar.gz and Windows ZIP, deploy Qt Windows runtime with windeployqt and execute five-snapshot smoke benchmarks. Linux bundle uses system Qt, not AppImage. Windows unsigned, no installer. Packaging and benchmark results pending CI; no local runtime validation. Tools changes now trigger CI.

## Integrated runtime and integrity gates

Added UI --smoke-test mode (valid live snapshot within 15 seconds), software/offscreen execution on both CI platforms, Linux QML runtime packages, and SHA-256 manifest generator/verifier. Packaging gated on smoke success. CI #55/#56 both failed the same formatting diff already corrected in later revision. New gates not yet executed locally or in CI at submission.

## CI evidence update

CI #58 (50281516056): Rust Windows 155088726518, Rust Ubuntu 155088726546 and Qt Ubuntu 155088726664 passed; Qt Windows pending. CI #59 (50281628921): Rust Windows 155089117652 and Rust Ubuntu 155089118182 passed; integrated frontend packaging pending. CI #60 (50281776704) in progress. No physical validation. Do not treat package configuration as published artifacts.

## CI #58 verified checkpoint

All four jobs passed at 5b022194383c8bf26db9e6656d01c3c76240ae2131a85059727fefd680b69b3f: Rust Ubuntu 155088726546, Rust Windows 155088726518, Qt Ubuntu 155088726664, Qt Windows 155088726255. CI #59 packaging pending; CI #60 Rust Ubuntu passed, Windows pending. This is a build/test checkpoint, not a physical runtime certification.

## Distribution evidence

CI #59 all four jobs passed at 32d96cb06d3537796d2b4107b695f0d06cba33d69052283f516a6f15aeb0c986. CI #60 Rust both platforms and Qt Ubuntu passed; Windows frontend pending at observation. Artifact inventory:
```json
[
  {
    "id": 50281628921,
    "artifacts": [
      {
        "id": 17220206586,
        "name": "mizzy-manager-linux-bundle",
        "size": 352434,
        "expired": false
      },
      {
        "id": 17220191442,
        "name": "mizzy-manager-backend-Linux",
        "size": 289223,
        "expired": false
      },
      {
        "id": 17219956549,
        "name": "mizzy-manager-windows-bundle",
        "size": 34189804,
        "expired": false
      },
      {
        "id": 17218917864,
        "name": "mizzy-manager-backend-Windows",
        "size": 163361,
        "expired": false
      }
    ]
  },
  {
    "id": 50281776704,
    "artifacts": [
      {
        "id": 17220616231,
        "name": "mizzy-manager-backend-Linux",
        "size": 289223,
        "expired": false
      },
      {
        "id": 17219748892,
        "name": "mizzy-manager-backend-Windows",
        "size": 163362,
        "expired": false
      },
      {
        "id": 17219537327,
        "name": "mizzy-manager-windows-bundle",
        "size": 34231489,
        "expired": false
      },
      {
        "id": 17219423092,
        "name": "mizzy-manager-linux-bundle",
        "size": 353604,
        "expired": false
      }
    ]
  }
]
```
No physical tests performed. User explicitly chose to retain all project code and history in Mizzy-Memory; no repository migration.

## Native Linux sensor expansion

Read hwmon fan RPM, temperatures (millidegrees Celsius), power (microwatts) and voltage (millivolts) with explicit unit conversion. Reject malformed channel names and invalid numeric readings. Two unit tests added. Hardware availability varies by driver; Windows live sensors remain unsupported. CI and physical tests pending.

## GPU inventory expansion

Linux DRM reports kernel driver, GTT capacity/usage and memory utilisation when exposed by the driver. PCI IDs and numeric counters are validated; percentages above 100 are rejected. Added GPU validation unit test. GTT is not dedicated VRAM. No physical measurements or Windows live GPU support claimed. CI pending.

## Structured hardware metrics

Add optional-compatible hardware_metrics array to schema 1 with source, label, numeric value and explicit unit. Existing display strings retained. Derived from validated existing readings without duplicate hardware scans. This transitional adapter parses formatted readings and therefore retains their rounding; not a raw precision API. Added unit test. CI pending.

## Independent repository CI

CI #1 (50283229680) passed all four Rust/Qt Linux/Windows jobs. CI #4 (50283639513) passed Windows Rust and all 13 Linux tests (9 unit, 4 CLI), but Linux Clippy rejected items_after_test_module in devices.rs. Qt jobs skipped. Move test module to end of Linux module without suppressing lint. New CI pending.

## Sol comparison branch

Independent branch experiment/sol-backend from 7c51e9b. Added CPU frequency, process parent/runtime/cumulative disk I/O, platform architecture, motherboard/firmware and optional power/battery data on Linux and Windows. Reduced unnecessary hwmon reads, distinguished hwmon instances and bounded numeric percentage metrics. Additive schema 1. Tests authored; CI and physical validation pending. Windows live GPU and cooling remain unsupported. No merge to develop/main.

## CI #6 follow-up

CI #5 on develop passed all jobs. CI #6 on experiment/sol-backend failed formatting on both OSes solely on module ordering; tests and Qt did not run. Corrected order and cached platform inventory on existing five-second refresh cadence instead of reading registry/sysfs each snapshot. CI pending. Active development branch is experiment/sol-backend; user elected to continue Sol development independently. Main and develop unchanged.

## Storage telemetry

CI #7 on d41d84ec: both Rust jobs passed formatting, tests, Clippy and release build; Qt jobs still running at inspection. Added Linux whole-block-device counters from /proc/diskstats, per-second read/write rates and busy percentage, with first sample/reset represented as null. Excludes loop/ram and partitions; logical devices can overlap physical devices, so do not sum. Windows block-device rates not yet implemented. Tests authored, new CI pending. No physical validation. Next: verify CI, expose storage and platform telemetry in Qt.

## Qt telemetry integration

CI #7 confirmed green all four jobs; #8 in progress at inspection. Qt exposes optional platform details, CPU frequencies, block devices and numeric hardware metrics. Added disk activity page with throughput and busy bar, hardware identity/power rows, CPU frequencies and process runtime/parent display. Missing optional data remains unavailable; Windows disk activity remains unsupported. Hardware metrics exposed to QML but not yet used in charts. New CI pending; no physical validation.

## Extended telemetry validation

CI #8 Rust Linux/Windows and Qt Linux passed; Qt Windows pending at inspection. CI #9 Rust Linux/Windows passed; Qt pending. Added Qt regression coverage for optional platform, CPU frequency, disk and hardware metrics including clearing on legacy frames. Added platform and block device capability reporting and a Live metrics page. New revision not yet validated. No physical tests or Windows disk rates. Main/develop untouched.

## Development consolidation — 2026-12-18

User explicitly authorized integrating the Sol experiment into develop. Verified develop at 7c51e9b32959c9b1c7c01fb79744dabb53bf39402b428fe03f1f3942a294a105 and experiment at 1326e1381f6ec49d1f99e73dda6247ed105a92f3bec4778c8e1ccbe2b8693a54; comparison ahead 5, behind 0. CI #7 and #8 completed successfully. CI #9 Rust both platforms and Qt Ubuntu passed, Qt Windows pending; #10 Rust Ubuntu passed, remaining jobs pending at inspection. Consolidation preserves all five commits by ancestry; main remains unchanged. Active branch: develop. Historical experiment branch retained. Next: verify CI for consolidated revision, fix any failures, then continue megablocks on develop. No physical validation.

## Storage identity — develop

CI #9 completed all four jobs successfully. CI #10 Rust both platforms and Qt Ubuntu passed; #11 Rust both platforms passed, Qt pending. Added optional Linux block device model, rotational flag and capacity, cached for five seconds and refreshed on device-list changes. Qt disk activity displays model and capacity when available. No Windows disk rates or physical tests. New revision pending CI.

## CI #12 correction

CI #10 completed successfully on all four jobs. CI #12 failed both Rust formatting checks at storage.rs inventory refresh condition; Qt skipped. Simplified condition using explicit match compatible with Rust 1.80. No lint suppression. New CI pending; no physical validation.

## Disk activity history

CI #11 and #13 completed all four jobs successfully; #12 formatting failure resolved. Added bounded per-device busy history (60 samples), gaps for unavailable values, removal of disconnected devices, reset on backend restart, QML sparkline and Qt regression test. Read/write rates remain current values, not histories. New CI pending; no physical validation or Windows disk telemetry.

## Disk throughput history

CI #14 passed all four jobs. Added per-device read/write rate histories bounded to 60 samples, null gaps, shared-scale QML chart and regression assertions. Windows disk activity remains unsupported; new CI and physical visual validation pending.

## Storage classification

CI #15 Rust jobs passed on Linux and Windows; Qt jobs were still running at publication. Added optional device_kind and removable metadata, Linux classification and tests, QML labels. Non-rotational devices are not assumed to be SATA SSDs; virtual and NVMe names are Linux naming heuristics. Removable is the kernel flag, not USB transport detection. Windows live disk telemetry and same-name replacement detection remain pending. New CI pending.

## Backend megablock: process and storage coverage

Expanded process selection to union of top 100 memory, CPU and sample I/O leaders (maximum 300), added sample I/O deltas and UI sorting. Added Linux disk IOPS, in-flight operations and sector size metadata; UI displays IOPS and in-flight. Tests cover process selection and diskstats fields. No Windows physical disk activity yet. CI and physical validation pending; formatting may require follow-up. Previous CI states at publication: [{"n":16,"status":"in_progress","conclusion":null},{"n":15,"status":"completed","conclusion":"success"},{"n":14,"status":"completed","conclusion":"success"}].

## CI #17

Both Rust jobs failed formatting before compilation. Applied exact rustfmt diff from Ubuntu job; no checks disabled. CI #16 Rust both and Qt Ubuntu passed; Windows Qt pending at observation. New CI pending.

## Windows disk activity prototype

CI #16 passed; #18 Rust both passed, Qt pending at observation. Added native Windows PDH physical disk counter collector (English paths, wildcard instances, excludes aggregate, bounded aligned buffer, RAII handle, warm-up, missing values null). Rates and IOPS plus idle-derived busy percentage; no invented totals or model/sector metadata. Linux cumulative fields now serialize as optional values (same numeric JSON when present). Windows runtime counter availability and localization behavior need physical validation; new CI pending. GPU live telemetry remains incomplete.

## CI #19 correction

Both Rust jobs failed rustfmt before compilation. Applied exact formatting diff to Windows PDH module. New CI pending; no runtime validation yet.

## Functional backend baseline and next phase

CI #20 Rust Linux/Windows and Qt Linux passed; Qt Windows pending at observation. Linux storage now uses diskseq when available to reset rates and refresh inventory on device replacement; transport is inferred only from USB/NVMe/ATA sysfs path components. Windows transport remains unknown. New CI pending. Prioritize a usable dashboard and gaming workflow over exhaustive sensor coverage; advanced GPU and Windows hardware identity remain explicit follow-up work. Do not mark the baseline validated until CI completes.

## Interface foundation

Added searchable navigation, consistent overview card heights, two-column summary layout, overview-only welcome banner to free space on detail pages, and unavailable labels for disconnected CPU/RAM/process readings. Existing pages retained. Visual inspection and CI of this revision pending; not a completed redesign.

## Interface navigation and inventory usability

Grouped navigation with searchable categories, per-page inventory filtering, matching-results empty state, visible process count, disk transport label and explicit throughput color legend. No new privileges or backend commands. CI and physical visual validation pending.

## CI #21–23

All three runs failed on the same rustfmt diskseq path wrapping before compilation. CI #20 completed all four jobs successfully. Applied exact formatting correction; subsequent UI changes remain unvalidated until new CI completes.

## Overview live charts

Added CPU/RAM history cards using existing bounded 60-sample histories, fixed percentage scale, invalid sample gaps and tap navigation to Performance. Charts hidden below 760 px window height to preserve compact layout. Clamped memory bar. CI #24 pending at observation; new revision and visual layout unvalidated.

## Compact layout and process readability

Responsive sidebar/workspace margins, compact welcome banner, tighter overview spacing, process column headers and empty state, live collector footer instead of stale build number. CI #24 both Rust jobs passed; Qt pending; #25 pending. New UI revision requires visual validation.

## Keyboard navigation and reconnect

Added Ctrl+1–5 shortcuts for Overview, Performance, Processes, Disk activity and Gaming, Ctrl+F for navigation search, accessible names for navigation buttons, and reconnect action on disconnected detail pages. Renamed overview Refresh to Reconnect to reflect collector restart. New revision not yet validated in CI or on physical hardware.

## Gaming workspace foundation

Gaming page now shows live system-wide CPU/RAM/process summary alongside existing tool inventory. Explicitly distinguishes tool detection from game activity or FPS. No game detection or launcher execution added. CI #24 all four jobs passed; #25 Rust both and Qt Linux passed, Qt Windows pending; #26 Rust both passed, Qt pending; #27 pending. New revision not validated yet.

## Gaming GPU summary

Added GPU percentage metric summary from existing typed telemetry and direct navigation to GPU details. Missing readings explicitly unavailable; no FPS or active game claim. CI/visual validation pending.

## Gaming process observations

Added exact case-insensitive matching of known launcher, compatibility runtime and selected game process names in existing sampled process list. Deduplicated names, explicit non-exhaustive limitation; no active-game, FPS or session duration inference. New CI and visual validation pending.

## Local interface preferences

Added Settings page with QtCore Settings persistence for overview charts and compact sidebar, plus restore defaults. No OS settings modified. Requires Qt 6.5+ already declared by project. CI and persistence runtime validation pending.

## Accent preference

Added persisted choice of Lavender, Blue, Green or Peach accent for accent-bound controls and charts. Fixed theme surfaces remain Catppuccin Mocha. Restore defaults includes accent. CI and persistence validation pending.

## Settings identity and window size

Set stable application organization for Qt settings. Added optional persistence of normal window size, clamped to available screen dimensions and minimum window size, with reset defaults. No window position or maximized geometry persisted. Existing settings from pre-organization builds may not migrate. CI and runtime validation pending.

## Expanded UI smoke test

Existing --smoke-test now traverses all 18 named pages at 100 ms intervals after collector connects, verifies activePage property writes, and retains 15-second deadline. This exercises navigation bindings but does not assert rendered pixels or absence of all QML warnings. CI #29 and #30 completed successfully; newer runs pending. New revision not yet validated.

## Strict QML smoke validation

Capture QQmlEngine warnings before module load and throughout 18-page smoke traversal; exit 4 if warnings observed. Normal application behavior unchanged. CI #30–32 successful; #33–34 pending at inspection. New strict test may expose existing runtime binding warnings; inspect logs before further features.

## CPU core visualization and network rate formatting

Added per-logical-CPU utilization bars, clamped to 0–100, and reused validated rate formatter for network throughput (MiB/s, unavailable for invalid or missing values). CI #33 Linux Qt and both Rust jobs passed; Windows Qt and newer runs pending. New revision not validated.

## Hidden-page model optimization

Skip process filtering/sorting outside Processes and inventory model construction when inventory panel is hidden. Models repopulate from current snapshot when navigated to. No change to collection cadence or backend resource use. CI #33 successful, #34–36 pending. Performance benefit not benchmarked; new revision pending validation.

## Configurable sampling cadence

Added persisted 500/1000/2000/3000 ms sampling selection, bounded C++ setter, restart on live interval change and watchdog scaled to at least three intervals (minimum 5 seconds). Default remains 1 second. Changing interval resets histories; 60 samples no longer imply 60 seconds. CI #34 all jobs passed, #35–37 pending. New revision not validated or benchmarked.

## CI #35 Windows smoke diagnostic

CI #35 Windows frontend failed after deployment during smoke execution; workflow reports exit 1, no QML error text captured. Exact cause unconfirmed. Enable Qt stderr logging and redirect/print both streams and actual process exit code in Windows workflow. Strict QML test retained. Defer feature work until diagnostic run. CI #34 successful; #36–38 pending.

## Consolidated sampling and validation corrections

Expose effective sampling interval to QML, use it for history labels (59 intervals across 60 samples), scale watchdog after every valid frame, add Qt regression test for bounds, no-op signal and watchdog duration. Accept both percent unit spellings for GPU summary. Log smoke page names and QML warnings explicitly; strict failure remains. Update agent granularity and roadmap. CI #34 last fully green; #35–37 Windows smoke failures, #38–39 pending. Windows root cause remains unconfirmed. New changes pending CI.

## Windows style compatibility and isolated smoke settings

CI #39 and #40 captured actual smoke exit 4 and Qt warnings that native controls reject custom background/contentItem. Select Basic explicitly before QML engine creation for both platforms, preserving custom controls and strict warnings. Smoke uses temporary INI user settings to avoid changing real preferences. New CI pending; no claim of green or physical visual validation.

## Sampling and interface lifecycle (2026-12-18)

Code revision `7ac4dbe2dbf33990b5d5eb0385d532c3d49084df66fb2a6be17c3350d0405f8c` on develop, based on `a9dbf5bc77653242b44bbb7c3756013a094001e65dbfe32a1668124d2c30da26`. Main observed at `54395fcc2a954204d3288f32bd014fdaea0a8af686f74571c4646993996b780b`, unchanged by this work.

Interval changes and reconnect now terminate the collector asynchronously with a 1500 ms kill fallback, coalesce requests and reuse the configured executable. Explicit shutdown cancels queued restarts and still waits for process exit. Unsupported saved intervals fall back to 1000 ms. Restoring defaults also resizes a windowed UI within available desktop bounds, subject to the existing minimum size.

Verified the five frontend files by reading develop back. Node assertions passed on extracted JS helpers with mocked monitor and screen (four supported and six invalid inputs, default reset, 1366×720 work area and non-windowed sizing). This does not exercise Qt bindings or persisted settings. Added Qt process lifecycle tests and smoke coverage with seeded temporary preferences and two real sampling transitions. Qt 6 development tools, CMake and Cargo unavailable locally. GitHub returned no workflow runs or combined statuses for this code revision or the preceding Basic style fix at inspection. Linux/Windows builds, Rust checks and Qt tests remain unverified. Next: verify Actions triggers and both platforms, inspect smoke exits 6–8 for preference or restart failures, then resume gaming validation.

## Gaming activity and validation (2026-12-18)

Code revision `c9ccfb2089903dd0706e18a63cd014fb6d0c9376abd5a9473aaef57408f5bf1e` on develop. All seven changed files read back and matched. Main remains outside this work.

The collector groups 13 known applications from all refreshed processes before the dashboard selection. Schema v1 adds an optional gaming_activity array. Each row gives category, title, process count, summed CPU (one logical core = 100%), summed resident memory and longest process runtime. Shared memory can be counted more than once. Runtime is not play time. Name matching can miss truncated Linux names and wrappers or match unrelated executables. No commands, arguments or launch actions are involved. Gaming filters separate these rows from cached PATH inventory. Missing activity support and offline state are explicit.

Local check passed with the revised Main.qml in the Qt 6.8.2 offscreen runtime using a temporary injected monitor fixture. At 900×640 and 1366×720 verified four rows, duration formatting, all five filter choices, offline clearing and Settings navigation. Also checked missing activity support at 1366×720. This did not build the app or run the real backend. Added Rust classification, grouping, serialization and idle game regression tests, Qt optional-field and replacement coverage, plus bundled smoke exit 9 for missing activity array. Cargo, rustfmt, Clippy, CMake and Qt development headers unavailable here. GitHub returned no workflow runs or statuses for this code at inspection. Next: verify CI execution, then check real process names and resource use on Linux and Windows, including an idle game and launcher alone.

## Collector cadence and measured overhead (2026-12-18)

GitHub Actions listed successful runs #41 and #42 despite the empty workflow lookup by SHA. The jobs API confirmed all four #43 jobs for `c9ccfb2089903dd0706e18a63cd014fb6d0c9376abd5a9473aaef57408f5bf1e` passed. For this repository, get run IDs from the Actions page and check individual jobs when the commit lookup returns no entries.

[Run #44](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50303533231) tested `43380e598c6685c8c8d5145e01f10b487b2c82aa9f9b1d16eaa2179c24df2536`. The watch loop now subtracts collection, serialization and writing time from each sleep. It skips waiting on an overrun without replaying missed ticks. Self metrics reuse the existing sysinfo refresh. The benchmark checks the JSON Lines protocol and publishes aggregated results only. The five Python tests passed locally and in both backend jobs. Rust formatting, tests (22 on Ubuntu and 16 on Windows), Clippy and release builds passed.

[Run #45](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50303759727) tested `1e969579a39cf36527697387022db92894b4ad0e5bcfb734fa1351e56ccb0a9d`. Performance displays the collector's own CPU, RSS and collection time. History labels use actual arrival span and sample count. Both backend jobs passed. Across both runs, 80 measured frames had zero collection overruns. See [PERFORMANCE.md](PERFORMANCE.md) for all measurements and limitations.

Local Qt 6.8.2 offscreen checks used a simulated monitor. Visited all 18 pages at 900×640 and 1366×720 without QML warnings. Checked partial and full history, offline state, missing counters and the collector line at minimum width. In three launches on a simulated 1366×720 screen, persisted a 987×689 window, compact navigation, hidden charts, Blue and 2000 ms, then confirmed reset to 1240×720, default navigation, visible charts, Lavender and 1000 ms. The initial fixture wrote saved dimensions directly and was corrected to resize the actual window because the close handler saves current geometry.

All four jobs passed on both #44 and #45, including the Qt tests, bundle creation and offscreen smoke on Ubuntu and Windows. Next: measure total UI plus collector overhead under a sustained workload, verify game detection on real launchers, and validate distribution on clean systems. No physical hardware acceptance or release is claimed.

## Linux Qt startup compatibility (2026-12-18)

[CI #46](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50306176479) passed all four jobs at `3067ee8caa12ae7cc1aeeb14c0c8b5a23155271c0e872549d5c890896b3bb55b`. The [Linux archive](https://github.com/Donatorxexe/Mizzy-Manager/actions/runs/50306176479/artifacts/17229194803) replaces #45 for testing the CachyOS loader failure.

A local probe referencing QTimer::staticMetaObject produced R_X86_64_COPY with -fPIE and GLOB_DAT with -fPIC. A synthetic shared library exposing protected data with indirect external access reproduced the reported loader error (exit 127) and the PIC probe exited 0. Linux GCC/Clang Qt targets now use -fPIC and link as PIE with text relocations forbidden. CI checked both executable headers and found no COPY relocations. Ubuntu tests and smoke passed. The newly extracted archive passed manifest verification and an unprivileged offscreen smoke test with Arch Linux Qt 6.12.1 and glibc 2.44. The old archive was not inspected directly. Next verify native CachyOS Wayland startup and live metrics with the new archive.
