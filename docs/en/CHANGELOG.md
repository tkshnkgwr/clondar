# Changelog

**English** | [日本語版](../ja/CHANGELOG.md)

## [2.1.0] - 2026-12-16
### Added
- **Titlebar Auto-Update Engine (`updater.rs` + `common_lib::auto_update::egui_ui`)**:
  - Checks GitHub Releases in the background and surfaces an interactive titlebar badge (`最新バージョンがあります`) when a newer version is available; one click performs SHA-256 verified download and safe in-place binary swap (`.old` moult pattern), switching to a `再起動` (Restart) button.
  - Added "Check for Updates" (`更新を確認`) to the tray context menu and extended `.github/workflows/release.yml` to package and attach `Clondar-<tag>-windows-x86_64.zip` alongside `SHA256SUMS.txt`.
- **Crash/Panic Log Rotation & Multi-Monitor Off-Screen Safety Guard**:
  - Integrated `common_lib::diagnostics::panic_log` to persist panic and fatal startup logs under `%LOCALAPPDATA%\com.clondar.pro\logs\` with automatic retention pruning.
  - Integrated `common_lib::desktop::window_state` to validate saved window coordinates against current virtual screen bounds and fall back to centered placement when monitors are disconnected.
- **Repository & CI/CD Hardening**:
  - Added `.gitattributes` to enforce LF line endings, added `cargo doc --no-deps --document-private-items` with `-D warnings` to `.github/workflows/ci.yml`, and updated `installer/clondar.nsi` uninstaller to clean up `Clondar.exe.old`.

### Changed
- **Upgraded `eframe` / `egui` from `0.37.0` to `0.38.0`** (`glow` + `default_fonts`) and updated yanked transitive crates in `Cargo.lock`.
- **Extracted Shared Logic into `common_lib v0.5.1+` & Modularized `src/main.rs`**:
  - Migrated the Japanese holiday engine (formerly `src/holidays.rs`) into `common_lib::calendar::jp_holidays`.
  - Adopted `common_lib::desktop::acquire_single_instance_with_retry` and `common_lib::auto_update::egui_ui`.
  - Extracted calendar grid generation and rendering from `src/main.rs` into `src/calendar_pane.rs` (keeping `src/main.rs` well under 1,000 lines).

### Fixed
- Fixed missing holiday highlights/tooltips on cross-year calendar cells (such as Jan 1 shown in December).
- Prevented unrecoverable hidden window state when tray icon initialization fails by falling back to clean application exit.
- Added year clamping (`1900..=9999`) for calendar navigation and safe fallback registration for the `impact` font family in `font.rs`.

## [2.0.0] - 2026-11-16
### Changed (Breaking / Architecture Overhaul)
- **Pure Rust Native GUI Migration (WebView2, React & Node.js Removed)**:
  - Migrated to a single-process Pure Rust native GUI built on **egui (`eframe 0.37.0`) + `glow` (OpenGL)** (Phase C), removing `src-tauri`, WebView2, React, Vite, and Node.js assets (legacy Tauri v2 / `v1.4.4` history preserved at Git tag `v1.4.4` and commit history).
  - Switched from `eframe`'s default `wgpu` backend (`293.06 MB` private memory) to lightweight **`glow` (OpenGL only)**, achieving **1 process** and **`68.45 MB` private memory** (**`-122.29 MB` / -64.1%** vs. Phase B WebView2 `190.74 MB` across 7 processes, **`-139.06 MB` / -67.0%** vs. v1.4.1).
- **Root Promotion & Modular Architecture**:
  - Promoted native Rust sources to repository root `src/`, organized into focused single-responsibility modules: `main.rs`, `clock_pane.rs`, `holidays.rs`, `holidays_manager.rs`, `yearly_view.rs`, `help_modal.rs`, `icons.rs`, `theme.rs`, `tray.rs`, `font.rs`, and `config.rs`.
  - Implemented pure Rust state & physical coordinate persistence in `%LOCALAPPDATA%\com.clondar.pro\state.json` (`config.rs`).
- **Pure Rust + NSIS Build, Packaging & CI/CD**:
  - Added `build.rs` (`winres`) to embed `icons/icon.ico` and Windows version metadata directly into `Clondar.exe`.
  - Created `installer/clondar.nsi` for bilingual (Japanese / English) NSIS installer generation (`$LOCALAPPDATA\Clondar Pro\Clondar.exe`, Start Menu shortcuts, HKCU uninstaller registration).
  - Updated `scripts/bump-version.ps1`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, and `.github/dependabot.yml` for Pure Rust + NSIS workflows.

### Added & Improved
- **Custom Vector Line Icons & System Font Loading**:
  - Replaced emoji glyphs (which risked tofu rendering) with crisp custom vector line icons in `icons.rs`.
  - Configured Windows system Japanese font loading (Yu Gothic UI) in `font.rs` with bold clock typography.
- **Native UI Polish**:
  - Centered `DIGITAL / ANALOG` pill tabs, locked bottom control row coordinates across mode switches, disabled the `24H` button in Analog mode, enlarged the analog clock face (1.2x), and unified Help modal card heights.
  - Delivered full native implementations for Yearly View (`yearly_view.rs`), Holidays Manager (`holidays_manager.rs`), and Help Modal (`help_modal.rs`).

## [1.4.4] - 2026-11-09
### Fixed
- **Holiday Calculation Engine Optimization & Rust IPC Bridge**:
  - Introduced annual holiday memory cache (`holidaysCache`) in `holidays.js` and automated prefetching via Rust backend's type-safe `get_holidays` IPC command in Tauri environments.
  - Retained deterministic JavaScript calculation fallback for headless browser and test runner environments.
- **Form Input Validation in Holidays Manager**:
  - Implemented client-side boundary checking in `HolidaysManager.jsx` for month (01–12), day (01–31), and month-specific day limits, preventing invalid date strings from corrupting memory state.
- **Help Modal Version Fallback Standardization**:
  - Aligned fallback version badge in `HelpModal.jsx` with `tauri.js` conventions (`v0.0.0-dev`).
- **Safe Unlisten Cleanup in Event Listeners**:
  - Added null guards (`unlisten && unlisten()`) to tray event listener teardowns in `App.jsx`.

### Documentation
- **Comprehensive Documentation Audit & Gap Closure**:
  - Substantially expanded `README.md` and `README_JA.md` with complete feature outlines, system requirements, quick start shortcuts, build commands, and an exhaustive technical documentation index.
  - Updated `TODO.md` (JA & EN) Done lists with v1.4.2 and v1.4.3 deliverables, adding actionable feature proposals (UI scaling slider, Pomodoro timer, update checker) to Backlog.
  - Created `docs/en/INSTRUCTIONS.md` and linked it bidirectionally with `docs/ja/INSTRUCTIONS.md`.
  - Aligned dynamic version badge references (`v1.4.4`) in `SPECIFICATION.md` and expanded Rust backend testing targets in `TESTING.md`.

## [1.4.3] - 2026-10-27
### Changed
- **Open Source License Migration**:
  - Migrated project license from the MIT License to **GNU General Public License v3.0 or later (GPL-3.0-or-later)**.
  - Updated `LICENSE`, `package.json`, `Cargo.toml`, `README.md`, `README_JA.md`, and related documentation references to GPL-3.0-or-later.

## [1.4.2] - 2026-10-27
### Fixed
- **Enhanced Offline Completeness & Static Config Consistency**:
  - Removed external Google Fonts CDN links from `index.html` to guarantee 100% offline-complete execution.
  - Removed redundant `"02-23": "天皇誕生日"` from `fixed` in `public/config/holidays.json` (since Emperor's Birthday is dynamically computed via `emperor_birthdays`), aligning static config 100% with Rust/JS built-in defaults.
  - Resolved `Invalid URL` fetch errors during Node.js / Vitest execution of `initHolidays()` by checking for `window.location.origin` before attempting relative URL fetches.

### Changed
- **CI Workflow & Build Script Improvements**:
  - Added `"lint": "vite build"` script to `package.json` for standard pre-verification compliance.
  - Added frontend unit test execution (`npm test`) step to `.github/workflows/ci.yml`.
  - Improved `scripts/bump-version.ps1` to also update the `**Target Version**` field in `docs/en/TEST_REPORT.md`.

### Documentation
- **Documentation Overhaul & Path Synchronization**:
  - Refreshed all specifications, architecture documents, developer/user guides, security policies, todo lists, and test reports under `docs/ja/` and `docs/en/` to eliminate legacy `ui/` references and ensure strict Markdown table vertical alignment.

## [1.4.1] - 2026-09-08
### Added
- **New Help & App Information Modal (`HelpModal.jsx`)**:
  - Added a Help button (❓ icon) in the window title bar next to the pin toggle and close buttons.
  - Implemented a glassmorphism modal presenting application overview, dynamic version badge (`v1.4.1`), and 6 operational guide cards (Basic Controls, Clock Display, Calendar Navigation, Holidays Manager, System Tray, Keyboard Shortcuts).
  - Supported closing via close button, backdrop click, and Esc key (graceful design closing only the modal without quitting the widget).
- **Rust-based Holiday Engine and Schema Validation (`holidays.rs`)**:
  - Created `src-tauri/src/holidays.rs` module to migrate Japanese holiday calculations (fixed holidays, new/old Happy Mondays, Emperor birthdays, Vernal/Autumnal equinoxes, substitute holidays, national bridge holidays, and custom overrides) to the Rust backend.
  - Implemented new IPC command `get_holidays(year)` to calculate the holiday map (`HashMap<String, String>`) for a given year in a fast, type-safe manner.
  - Implemented new IPC command `reset_holidays_json` to restore built-in default settings safely.
  - Added a "Reset" button to the Holidays Manager (`HolidaysManager.jsx`).
- **Comprehensive Unit Test Suite Modernization**:
  - **Rust Backend (`cargo test`)**: Expanded with diff calculation logic (`test_holidays_diff_logic`) and word count aggregation logic (`test_word_count_logic`) leveraging `common_lib`, completing all 12 tests with 100% pass rate.
  - **Frontend (`Vitest`)**: Augmented `tauri.test.js` with tests for window restoration and move listeners (total 6 tests) in addition to `holidays.test.js` (10 tests), achieving 100% pass rate across 16 test cases.

### Changed
- **Unified Tauri Official Standard Directory Structure & File Cleanup**:
  - Deprecated the `ui/` subfolder and migrated all frontend code to the root `src/` directory, establishing the official Tauri standard layout alongside `src-tauri/`.
  - Enabled direct execution of commands (`npm test`, `npm run build`, `cargo check`, `cargo tauri dev`) at repository root.
  - Removed obsolete empty directory `ui/config`.
  - Updated configuration paths in `src-tauri/tauri.conf.json`, `scripts/bump-version.ps1`, and GitHub Actions workflows (`ci.yml`, `release.yml`).

### Security & Reliability
- **Strict Serde Schema & Range Validation for Holiday JSON**:
  - Enforced strong typing via `HolidayConfig` on `save_holidays_json`, verifying month (1-12), day (1-31), week (1-5), and MM-DD format before disk writes to prevent config corruption.

### Documentation & Code Quality
- **Advanced Evolution of RustDoc and TypeDoc/JSDoc Comments**:
  - **RustDoc**: Fully documented all backend modules (`main.rs`, `lib.rs`, `build.rs`, `holidays.rs`), IPC commands, structs, constants, lifecycle steps, arguments, return values, error cases, and panic conditions in Japanese RustDoc.
  - **TypeDoc / JSDoc**: Fully augmented frontend documentation across `holidays.js`, `tauri.js`, `Clock.jsx`, `Calendar.jsx`, `HelpModal.jsx`, `HolidaysManager.jsx`, `App.jsx`, `holidays.test.js`, and `tauri.test.js`, introducing `@typedef` schemas for configurations, props, and coordinate objects alongside `@async`, `@param`, `@returns`, and `@example` tags.
- **Documentation Overhaul & Path Synchronization**:
  - Refreshed all specifications, guides, and test reports under `docs/` to eliminate legacy `ui/` references and ensured strict Markdown table vertical alignment.

## [1.3.8] - 2026-08-17
### Performance & Optimization
- **Optimized clock update interval**: Tuned `App.jsx` from a static 100ms interval to dynamic intervals based on active display modes (1000ms when seconds are hidden, 250ms for digital clock seconds, 100ms for analog clock sweep seconds), cutting idle CPU load and power consumption.
- **Memoized calendar date array generation**: Applied `useMemo` to the 42-day array allocation (`calendarDays`) inside `Calendar.jsx`, eliminating redundant object allocations across renders.

### Documentation
- **Standardized CommonMark / GFM markdown syntax & vertically aligned tables**: Updated all documents (English, Japanese, and root level) for full compliance with CommonMark/GFM formatting and vertically aligned tables according to `RULES.md`.

### Added
- **Unit tests for holiday calculation logic in the frontend (Vitest)**: Created unit tests in `ui/src/utils/holidays.test.js` to verify calculations for fixed holidays, old/new Happy Mondays, astronomical calculations (Vernal/Autumnal Equinox), substitute holidays, national press holidays, and custom overrides for specific years (e.g., Olympic specials).
- **Validation test for default JSON in the backend**: Implemented a unit test in `src-tauri/src/main.rs` to ensure the built-in default holidays JSON (`DEFAULT_HOLIDAYS_JSON`) parses correctly and contains all mandatory fields.
- **Added document comments (RustDoc/JSDoc) across the codebase**:
  - Added RustDoc comments to the Rust backend (`lib.rs` / `main.rs`).
  - Added JSDoc comments to the React frontend (`main.jsx` / `App.jsx`, components, and utilities) to document arguments (`@param`) and return values (`@returns`).
- **Added documentation synchronization rules to developer guidelines**:
  - Added "9. Creation and Synchronization of Document Comments (RustDoc/JSDoc)" to `.agents/AGENTS.md`. This mandates updating document comments in sync with future specification changes, setting Japanese as the default language for comments.

### Changed
- **Implemented visual editing for "Raw Config Data" and frontend JSON validation**: Changed the "Raw Config Data" tab in `HolidaysManager.jsx` from a read-only (`pre`) block to an editable textarea. Configured validation checks (JSON syntax and basic schema checks for objects and arrays) on save and tab switches to prevent corruption.
- **Localized error messages and log outputs to Japanese**:
  - Translated `expect` error messages in `lib.rs` / `main.rs` and debug logs in `tauri.js` to Japanese.

### Fixed
- **Resolved dynamic import warnings during Vite builds**:
  - Replaced dynamic imports (`await import(...)`) for `@tauri-apps/api/core` and `reloadHolidays` in `HolidaysManager.jsx` and `holidays.js` with static imports (`import`) at the top of the file to fix chunk division warnings.

### Changed
- **Unified version management and fixed the bump script**:
  - Set `src-tauri/tauri.conf.json` as the Single Source of Truth (SSOT) for the application version. The frontend (`App.jsx`) now fetches this dynamically at startup using Tauri APIs.
  - Reduced the files modified during version updates to only `tauri.conf.json` and `Cargo.toml`.
  - Refactored `scripts/bump-version.ps1` to cleanly modify only these two files, avoiding replacement errors.
- **Replaced README placeholder images with local screenshots**: Substituted the dummy placeholder image in the README with an actual UI capture of the running app (`docs/assets/screenshot.png`).
- **Localized inline source code comments to Japanese**:
  - Translated comments in `src-tauri/src/main.rs`, `ui/src/utils/holidays.js`, and `ui/src/utils/tauri.js` from English to Japanese.
- **Migrated to manual release workflow and deprecated auto-bump**:
  - Deleted the `bump-version.yml` workflow which automatically bumped version numbers on push.
  - Standardized on running `scripts/bump-version.ps1` locally, committing/tagging (`v*`), and pushing to trigger the automated release build (`release.yml`).

## [1.3.1] - 2026-07-06
### Added
- **Automated release & version bump workflow**: Introduced the `bump-version.yml` workflow to automatically increment patch versions and push tags upon merging into the `main` branch.
- **Release build optimizations**: Added profile settings (LTO, stripping symbols) in `src-tauri/Cargo.toml` to reduce output binary sizes.

### Changed
- **Shared library `common_lib` reference configuration**: Swapped `common_lib` inside `src-tauri/Cargo.toml` from a Git dependency back to a local relative path. Modified CI/CD (`ci.yml`, `release.yml`) to checkout `common_lib` alongside the app. Removed the temporary override configuration file `src-tauri/.cargo/config.toml`.

### Fixed
- **Fixed colors on the holidays manager screen in dark mode**:
  - Corrected an invalid Tailwind class `slate-850` to `slate-800` in the stat count cards and lists, fixing an issue where they stayed white/light grey in dark mode.
  - Corrected hover backgrounds in the list from `dark:hover:bg-slate-850/50` to `dark:hover:bg-slate-800/50`.
- **Fixed compilation errors in CI workflows**:
  - Added a frontend build step (`npm run build`) before running `cargo clippy` in `ci.yml`. This fixes a `proc macro panicked` error caused by Tauri's `tauri::generate_context!` macro requiring `frontendDist` (`ui/dist`) to exist.

## [1.3.0] - 2026-07-03
### Added
- **Visual holiday editing and persistence**: Added forms to add or delete fixed holidays on the "Holidays Config" screen. Changes are saved to OS-specific user folders via Tauri commands and applied instantly.
- **Integrated `common_lib` shared crate and added Holidays Manager**: Leveraged `compute_diff` (LCS diff algorithm) and `count_occurrences` from `common_lib` to display deviations from the default holiday set in a new "Holidays Manager" screen.
- **Updated GitHub Actions build workflow**: Configured checking out and referencing the shared crate `common_lib` in GitHub workflows to ensure CI builds succeed.
- **Updated development guidelines**: Standardized updating `docs/DEVELOPMENT.md` whenever core architecture changes occur, documenting this rule in `.agents/AGENTS.md`.
- **System tray resident menu**: Implemented system tray menu on the Rust backend allowing show/hide, Always on Top toggle, position reset, and quitting the app via right-click.

### Fixed
- **Layout and Modal UI optimizations**:
  - Expanded window width from `1100px` to `1180px` (WindowFrame to `1140px`) to prevent calendar header elements (year/month and buttons) from breaking into two lines. Added `whitespace-nowrap` and `flex-shrink-0`.
  - Optimized the Holidays Manager modal size to `460px` height and `5xl` max width. Added `overflow-y-auto` to the sidebar to make all statistics scrollable and readable.
- **Fixed window close panic**: Fixed a `FailedToReceiveMessage` panic when opening the app from the system tray after closing the window. Hooked the window close event to hide the window instead of destroying it.
- **Resolved WebView2 exit warning**: Introduced a `QuittingState` to distinguish between window closing and application termination, resolving a Win32 exit warning (Error 1412) in WebView2.
- **Offline operation support (Vite + React)**: Bundled all frontend assets locally with Vite, cutting off all external CDN dependencies and allowing the app to run completely offline.
- **External holidays configuration (`holidays.json`)**: Moved holiday data to `ui/public/config/holidays.json` to allow updating definitions without recompiling source code.
- **Created developer guide (`docs/DEVELOPMENT.md`)**: Wrote guide detailing Vite+React setup, component structure, building, tray implementation, and holiday rules.
- **Status badges in README**: Added status badges indicating build success, release versions, and platform versions.
- **Updated guidelines**: Added requirements for maintaining README badges to `.agents/AGENTS.md`.
- **Japanese installer localization**: Enabled multi-language NSIS installers (with language prompts) and parallel WiX (MSI) builds for Japanese (`ja-JP`) and English (`en-US`).

### Changed
- **Integrated single instance lock (Named Mutex)**:
  - Integrated `common_lib::check_single_instance` at startup. If another instance is running, exit immediately (`std::process::exit(0)`).
- **CI and Dependabot configuration fixes**:
  - Changed `common_lib` reference to a Git dependency in `Cargo.toml` to fix Dependabot check failures.
  - Added `.cargo/config.toml` (git-ignored) locally to override Git path with a relative directory for local development.
  - Refactored release workflow paths and updated deprecated Actions.
  - Introduced code verification workflow (`ci.yml`) triggering on pushes/PRs.
- **React Component refactoring**: Refactored the frontend UI into `Clock.jsx`, `Calendar.jsx`, `App.jsx`, and `main.jsx`.
- **Automatic frontend build compilation**: Re-wired Vite build triggers to Tauri `beforeDevCommand` and `beforeBuildCommand`.
- **Updated requirements**: Synchronized Rust version requirement to `1.96.0` and Tauri versions to `2.11.3`.
- **Calendar UI tweak**: Changed the "Current Month" button text to a home icon.

### Fixed
- **Fixed `node_modules` rule in `.gitignore`**: Removed leading slash from `/node_modules/` to ensure subfolder node_modules are ignored.
- **Fixed VS Code schema warnings**: Fixed Rust formatter schema warnings in `.vscode/settings.json`.
- **Fixed CDN framer-motion (UMD) crashes**: Fixed global namespace binding errors when loading framer-motion (Motion) from CDNs.
- **Cleaned JSX comments in htm templates**: Removed leftover `{/* ... */}` comments inside htm tags which caused parser errors.

## [1.2.3] - 2026-06-26
### Added
- **Dependabot configuration**: Added `.github/dependabot.yml` to automatically track Cargo and Actions dependency updates.
- **Automated release workflow**: Configured `.github/workflows/release.yml` to compile and draft GitHub Releases on tag push.
- **Editor Standards**: Standardized spacing, indentation, line endings, and file encodings using `.editorconfig` and `.vscode/settings.json`.

### Changed
- **Updated project templates guide**: Added documentation on new EditorConfig rules and workflows to `docs/PROJECT_TEMPLATE_GUIDE.md`.
- **Updated guidelines**: Added rules for maintaining editor and release pipelines to `.agents/AGENTS.md`.

## [1.2.2] - 2026-06-24
### Added
- **Version bump script**: Introduced `scripts/bump-version.ps1` to automate version increment operations.

### Changed
- **Unified versioning**: Standardized version references to `1.2.2` across all project files.
- **Organized file structure**: Moved `SPECIFICATION.md` and `TEST_REPORT.md` to `docs/` folder.
- **Moved configuration files**: Moved `AGENTS.md` to `.agents/AGENTS.md`.
- **Consolidated `.gitignore`**: Tracked `Cargo.lock` in git and consolidated backend/frontend gitignore rules.
- **Dynamic version string**: Fetched application version from Tauri APIs rather than hardcoding it.

### Fixed
- **Fixed Tauri v2 position APIs**:
  - Updated window object retrieval to match Tauri v2's global structure (`window.__TAURI__.webviewWindow.getCurrentWebviewWindow`).
  - Swapped obsolete `setOuterPosition` call with `setPosition`.
  - Added on-close coordinate capturing to ensure positions save right before exit.

## [1.2.1] - 2026-06-21
### Added
- **Multi-language README**: Separated the main README to English (`README.md`) and Japanese (`README.ja.md`).
- **Icon customization instructions**: Documented how to set custom application icons in the README.
- **Self-test report and diagrams**: Created `TEST_REPORT.md` including self-test results and Mermaid architecture diagrams.

## [1.2.0] - 2026-06-15
### Fixed
- **Fixed coordinate persistence races**: Resolved a bug where the window's center animation race-overwrote correct coordinates in LocalStorage on startup.
- **Implemented coordinate save locking**: Introduced `isRestoringRef` to prevent coordinate saves within 1 second after startup.
- **DPI-aware positioning**: Enforced using Tauri's physical coordinates instead of logical scaling positions to eliminate DPI coordinate drift.
- **Permissions settings**: Configured window dragging and position permission keys in `capabilities/default.json`.

## [1.1.0] - 2026-04-16
### Added
- **Tauri v2 Migration**: Migrated the application core to Tauri v2.
- **Window transparency**: Implemented borderless, transparent, and shadowless views.
- **Permissions config**: Set up `capabilities/default.json` for dragging and closing.
- **Developer marker logs**: Log markers added for file sync checks (removed later).

### Fixed
- **Eliminated drop shadows**: Resolved Windows default drop shadow remaining on transparent canvasses using Rust `set_shadow(false)`.
- **Stabilized transparent dragging**: Enforced `pointer-events: auto` to allow clicking and dragging transparent regions.
- **Esc / Close key hooks**: Ensured window exit shortcuts function correctly via Tauri v2.
- **Disabled mobile scaling styles**: Removed responsive classes to prioritize widget stability.

### Changed
- **Refreshed visual style**: Removed borders and shadow elements for a modern flat widget experience.
- **Changed clock font**: Changed the digital clock font to Impact.

## [1.0.0] - 2026-04-11
### Added
- Initial Release (Web/Standalone HTML version).
- Integrated digital/analog clock, Japanese holidays calendar, and yearly viewer modal.
- Configured Dark Mode and Glassmorphism styling.
