# Project rules

Clean reconstruction, not original Evolution source. Keep Rust backend and Qt UI separate, typed versioned IPC, least privilege, no arbitrary shell from UI. Validate inputs. Run Rust formatting/tests/Clippy and Qt build/tests on Linux and Windows. Record exact revisions and verified results. Preserve original repository and legacy artifacts.

## Agent handoff and development workflow

At the beginning of every new session read AGENTS.md, STATUS.md, ROADMAP.md, MIGRATION.md, VALIDATION.md and the latest checkpoint in checkpoints/. Verify the actual develop and main heads and CI jobs before changing code. Do not rely on conversation memory alone.

Work in the seven coherent megablocks in ROADMAP.md. Group related changes, tests and documentation; avoid requiring the user to request continuation after every small edit. Respect tool limits and do not claim background work or completed tests. Work on develop or a dedicated feature branch; do not merge to main without explicit authorization. Before ending a work round update STATUS.md and VALIDATION.md and add a checkpoint for significant changes, including exact tested revision, results, blockers and next action. Distinguish implemented, tested, planned and unknown. Never store credentials or personal memory in this repo.

User preference: use GPT-6.2 Instant when selected; do not deliberately switch reasoning mode. Model selection is controlled by the product/user, not repository files.

Current active development branch: develop. The Sol comparison experiment is concluded; preserve experiment/sol-backend as a historical checkpoint. Do not merge to main without explicit authorization.

Prefer coherent multi-module changes over waiting for every pending CI; stop and diagnose confirmed failures.

## Work-round granularity

User explicitly requests larger, context-aware work rounds. Read relevant implementation and tests before editing, group a coherent set of related fixes and tests in one round, and record a consolidated handoff. Do not treat each small UI change as a separate user-visible milestone. Confirmed CI failures remain priority; independent correctness fixes and diagnostic improvements may be grouped without weakening tests.
