# Development roadmap

1. Backend — sensors, hardware, processes, Linux/Windows compatibility.
2. Interface — redesign, charts, navigation, animations.
3. Gaming — monitoring, game detection, launcher integration.
4. Performance — CPU, RAM, caching, collection overhead.
5. Settings — preferences, themes, profiles, persistence.
6. Distribution — AppImage, Windows installer, releases.
7. Quality — tests, security, stability, audit.

Complete coherent blocks where feasible. Acceptance requires relevant tests, documented limitations and verified CI; physical hardware validation is separate. Current block: 1, partial.

## Functional backend baseline and next phase

CI #20 Rust Linux/Windows and Qt Linux passed; Qt Windows pending at observation. Linux storage now uses diskseq when available to reset rates and refresh inventory on device replacement; transport is inferred only from USB/NVMe/ATA sysfs path components. Windows transport remains unknown. New CI pending. Prioritize a usable dashboard and gaming workflow over exhaustive sensor coverage; advanced GPU and Windows hardware identity remain explicit follow-up work. Do not mark the baseline validated until CI completes.

## Current integration status (2026-12-18)

Backend, interface, gaming, settings and performance foundations are implemented in part; distribution remains archive-based, quality gate is being strengthened. CI #34 is last fully green observed; #35–37 Windows smoke failed, #38–39 pending. Priority: diagnose Windows smoke, validate settings and sampling, then complete gaming and distribution acceptance. No megablock is declared complete.

## Windows style compatibility and isolated smoke settings

CI #39 and #40 captured actual smoke exit 4 and Qt warnings that native controls reject custom background/contentItem. Select Basic explicitly before QML engine creation for both platforms, preserving custom controls and strict warnings. Smoke uses temporary INI user settings to avoid changing real preferences. New CI pending; no claim of green or physical visual validation.

## Current acceptance review (2026-12-18)

All seven blocks remain open. This review supersedes earlier priority notes.

| Block | Implemented | Remaining evidence or work |
| --- | --- | --- |
| Backend | Typed snapshots, process selection, disk rates and inventory | Physical disk replacement, GPU and Windows hardware coverage |
| Interface | Navigation, charts, responsive sidebar and settings | Visual checks at small sizes, keyboard and accessibility review |
| Gaming | Live grouped activity, filtering, GPU summary and PATH inventory | Real launcher and game checks, truncated names, launcher integration |
| Performance | Cached inventory, measured history span, [four-interval CI baseline](PERFORMANCE.md) | Sustained CPU and memory measurements including UI during gameplay |
| Settings | Local preferences, reset and asynchronous interval changes | Native desktop persistence checks beyond offscreen tests |
| Distribution | Archive bundles | AppImage, Windows installer and clean-machine tests |
| Quality | Rust and Qt tests, cross-platform workflow and smoke diagnostics | Long-running stability and release audit |

Verified all four jobs on CI #43–45. Next priorities are sustained performance, real game detection and distribution checks. No release or merge to main is implied.
