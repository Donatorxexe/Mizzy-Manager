# Prototype distribution

CI builds a portable Windows ZIP containing the Qt UI, Rust backend and Qt deployment files, and a Linux tar.gz containing both binaries. Extract into a directory before running. The backend must remain beside the UI.

Linux requires compatible system Qt 6 Quick/QuickControls2 libraries and QML modules. This is not an AppImage and is not guaranteed to run on distributions older than the build runner. Windows bundle is unsigned and may require the Microsoft Visual C++ runtime. No installer is provided.

Each bundle includes benchmark.json from a five-snapshot backend smoke benchmark. This measures collection latency, not CPU/RAM usage or GUI responsiveness. CI build and benchmark do not establish physical hardware compatibility. Do not distribute as a stable release until runtime checks pass.

Artifacts are available from the corresponding GitHub Actions run, subject to repository permissions.

Bundles also require an offscreen Qt smoke test: QML must load and the UI must receive a valid backend snapshot within 30 seconds. Each bundle contains manifest.json with SHA-256 hashes. Verify using Python 3.11+ and tools/bundle_manifest.py DIRECTORY --verify. Hashes detect corruption, not authenticity; no signature.

Before physical testing, follow PHYSICAL-VALIDATION.md. Keep prototype separate from legacy Evolution and use a new extraction directory for each revision. No administrative installation is necessary for the portable test.

## Linux startup on Arch and CachyOS

Replace the entire older bundle with a fresh extraction if startup reports a protected Qt symbol or `GNU_PROPERTY_1_NEEDED_INDIRECT_EXTERN_ACCESS`. Reinstalling system libraries is unnecessary for this change. From the newly extracted directory, run `./mizzy-manager-ui` as a regular user. To run the automated page and collector checks first, use `./mizzy-manager-ui --smoke-test`. The test exits automatically and uses temporary settings.

Linux GCC and Clang builds compile Qt executables with `-fPIC` and link as PIE to avoid copying data exported by system Qt. The Ubuntu job checks the UI and test executable with readelf. It also extracts the Linux archive, verifies its manifest, and runs its UI and backend together with the Arch Linux container's Qt libraries as an unprivileged user. Offscreen checks do not cover the host desktop compositor, graphics drivers or device access.
