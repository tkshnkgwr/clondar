# Clondar Pro Architecture Design Document (Pure Rust / egui + glow Edition)

**English** | [日本語版](../ja/ARCHITECTURE.md)

This document details the system architecture, single-process design, native GUI rendering loop, state persistence, and shared library integrations (`common_lib`) of **Clondar Pro v2.0.0**.

> [!NOTE]
> The legacy Tauri v2 + WebView2 + React implementation (`v1.4.4`) is preserved at the `v1.4.4` Git tag and commit history. Starting with v2.0.0, Clondar Pro runs as a **100% Pure Rust native GUI application** without WebView2 or Node.js.

---

## 1. System Overview & Objectives

**Clondar Pro** is a resident desktop clock & calendar widget engineered exclusively for Windows.  
Designed around "wallpaper integration," it pairs a borderless, shadowless, transparent minimalist UI with low-footprint single-binary local-first execution (zero telemetry).

### Key Objectives & Value Proposition
- **Wallpaper Integration**: Eliminates OS window borders, chrome, and drop shadows so the clock and calendar sit directly on the desktop wallpaper.
- **Single-Process Native Footprint**: Powered by `egui` (`eframe 0.38.0`) on the **`glow` (OpenGL)** backend, eliminating WebView2 multi-process memory overhead.
- **Japanese Holiday Engine & Customization**: Calculates Japanese public holidays (including cross-year calendar cells) via shared `common_lib::calendar::jp_holidays` with external `holidays.json` customization, visual editing, LCS diff comparison, and reset support.
- **System Robustness & Self-Update**: Enforces single-instance execution with restart retry, multi-monitor off-screen safety guard, panic log rotation, system tray residency, and SHA-256 verified titlebar auto-update.

---

## 2. Technology Stack

Version 2.0.0 removes the frontend/backend IPC boundary entirely by unifying all layers in Rust:

- **Rust (Edition 2021, rust-version 1.96.0)**: Provides compile-time memory safety, native performance, and direct OS integration.
- **eframe / egui (v0.38.0, `glow` + `default_fonts`)**: Immediate-mode Rust GUI framework. Selecting **`glow` (OpenGL only)** instead of the default `wgpu` backend avoids loading heavy D3D12/Vulkan/DXC shader compiler DLLs, slashing RAM usage.
- **chrono (v0.4.38)**: Local date/time retrieval and calendar arithmetic.
- **serde / serde_json (v1.0)**: Fast, strongly typed JSON serialization and validation for `state.json` and `holidays.json`.
- **tray-icon (v0.26.1)**: Windows system tray icon and right-click context menu management.
- **common_lib (Shared Crate)**: Supplies Japanese holiday calculations (`calendar::jp_holidays`), titlebar auto-update UI (`auto_update::egui_ui`), multi-monitor off-screen safety guard (`desktop::window_state`), single-instance lock with restart retry (`desktop::acquire_single_instance_with_retry`), crash log rotation (`diagnostics::panic_log`), LCS diff (`compute_diff`), and keyword counting (`count_occurrences`).
- **winres (v0.1, build-dependencies)**: Embeds `icons/icon.ico` and Windows version/product metadata into `Clondar.exe` via `build.rs`.

---

## 3. Directory Structure & Layout

```text
clondar/ (Project Root)
├── .agents/                    # AI developer rules & verification skills
│   └── AGENTS.md               # Project development guidelines
├── .github/                    # GitHub Actions CI/CD workflows
│   ├── dependabot.yml          # GitHub Actions dependency updates
│   └── workflows/
│       ├── ci.yml              # Pure Rust CI (fmt / clippy / test / doc)
│       └── release.yml         # Windows Release build + NSIS + ZIP / SHA256SUMS packaging
├── .gitattributes              # Line-ending normalization (LF / CRLF for Windows scripts)
├── config/
│   └── holidays.json           # Built-in default holiday rules (embedded via include_str!)
├── docs/                       # Technical documentation & guides
│   ├── assets/                 # Showcase screenshots
│   ├── ja/                     # Japanese documentation
│   └── en/                     # English documentation
├── icons/
│   └── icon.ico                # Application & installer icon
├── installer/
│   └── clondar.nsi             # NSIS installer script (JA/EN, HKCU local install)
├── scripts/
│   └── bump-version.ps1        # Batch version update PowerShell script
├── src/                        # Pure Rust application source code
│   ├── main.rs                 # Entrypoint, borderless window management, main loop
│   ├── clock_pane.rs           # Left pane UI (Digital & Analog clocks, mode toggles)
│   ├── calendar_pane.rs        # Right pane UI (6-week calendar grid & cross-year holidays)
│   ├── updater.rs              # Titlebar auto-update adapter (common_lib::auto_update)
│   ├── holidays_manager.rs     # Holidays Manager modal (Visual / Raw JSON / Diff)
│   ├── yearly_view.rs          # 12-month yearly calendar overlay modal
│   ├── help_modal.rs           # Help & application info modal
│   ├── icons.rs                # Custom vector line icons (zero emoji/tofu glyphs)
│   ├── theme.rs                # Dark / Light / Transparent palettes & modal frame helpers
│   ├── tray.rs                 # System tray icon & context menu dispatcher
│   ├── font.rs                 # Windows system Japanese font loader (Yu Gothic UI, etc.)
│   └── config.rs               # Persistence I/O for state.json & holidays.json
├── build.rs                    # Windows icon & version resource embedder
└── Cargo.toml                  # Crate manifest (`Clondar` v2.0.0)
```

### Design Rationale
1. **Root-Level Rust Package**: Standard `cargo check`, `cargo test`, `cargo clippy`, `cargo doc`, and `cargo build --release` run directly at the repository root without nested frontend tooling.
2. **Modular Separation (`src/`)**: Keeps every source file compact and focused (under 1,000 lines) by separating clock rendering (`clock_pane.rs`), calendar rendering (`calendar_pane.rs`), auto-update (`updater.rs`), modals, vector icons, and persistence.
3. **Shared Core in `common_lib`**: Reusable subsystems (Japanese holiday engine, egui auto-update controller, panic log rotation, off-screen window guard) live in `common_lib` to avoid cross-project duplication.

---

## 4. Process Model & Execution Lifecycle

Clondar Pro v2.0.0 runs as a **single OS process** with immediate-mode native GPU/OpenGL rendering:

```mermaid
graph TD
    subgraph OS [Windows OS]
        WinWM["Window Manager / OpenGL (glow)"]
        TrayAPI["Windows System Tray API"]
        MutexAPI["Named Mutex: com.clondar.pro.mutex"]
    end

    subgraph ClondarProc [Single Process: Clondar.exe]
        MainRS["main.rs: ClondarApp / eframe loop"]
        FontRS["font.rs: Font Initialization"]
        TrayRS["tray.rs: Tray Menu Control"]
        ThemeRS["theme.rs & icons.rs: Palettes & Vector Icons"]
        ClockRS["clock_pane.rs: Digital & Analog Clock"]
        CalRS["calendar_pane.rs: 6-Week Calendar Grid"]
        UpdaterRS["updater.rs: Titlebar Auto-Update"]
        Modals["yearly_view / holidays_manager / help_modal"]
        ConfigRS["config.rs: State & Holiday Persistence"]
        CommonLib["common_lib: Holidays / AutoUpdate / Mutex / WindowGuard / PanicLog / Diff"]
    end

    MutexAPI -->|"Single-instance Check (with restart retry)"| CommonLib
    MainRS --> FontRS
    MainRS <--> WinWM
    TrayAPI <--> TrayRS
    TrayRS -->|"Show/Hide / Pin / Reset / CheckUpdate / Exit"| MainRS
    MainRS --> ThemeRS
    MainRS --> ClockRS
    MainRS --> CalRS
    MainRS --> UpdaterRS
    MainRS --> Modals
    CalRS -->|"Holiday Calc"| CommonLib
    UpdaterRS -->|"GitHub Releases / Swap"| CommonLib
    Modals -->|"LCS Diff / Counts / Validation"| CommonLib
    MainRS <-->|"state.json / holidays.json"| ConfigRS
```

### 4.1 Single-Instance Lock (Named Mutex) & Self-Update Restart
- Immediately at startup, `main.rs` calls `common_lib::desktop::acquire_single_instance_with_retry("com.clondar.pro.mutex", ...)`.
- Duplicate normal launches exit cleanly. During an in-app update restart (`--restarted`), the exiting instance drops its guard before spawning the new binary, which retries briefly to hand over the lock cleanly.

### 4.2 Tray Residency & Throttled Repainting
- Pressing `Esc` (when no modal is open) or clicking the close icon hides the window to the system tray instead of exiting (falling back to clean exit if tray icon creation failed).
- Choosing "Exit" from the tray menu saves current state/coordinates and shuts down cleanly.
- Repaint cadence is tuned to active modes (e.g., smooth sweep updates in Analog mode or seconds-enabled Digital mode vs. low-frequency idle updates).

---

## 5. Persistence & Local Storage

All persistent files reside under `%LOCALAPPDATA%\com.clondar.pro\` (network requests occur solely against GitHub Releases for update checks/downloads, with zero telemetry):

| File / Directory | Module                     | Persisted Data                                                                                          |
| :--------------- | :------------------------- | :------------------------------------------------------------------------------------------------------ |
| `state.json`     | `config.rs`                | `is_24_hour`, `show_seconds`, `clock_type`, `is_dark_mode`, `is_transparent`, `is_pinned`, `window_pos` |
| `holidays.json`  | `config.rs`                | Fixed holidays, Happy Mondays, Emperor birthdays, keyword rules, and special year overrides             |
| `update.log`     | `updater.rs` / `common_lib`| Auto-update check, download, and swap diagnostic log (256 KiB single-generation rotation)               |
| `logs/`          | `common_lib::diagnostics`  | Crash & fatal startup error reports (auto-pruned to latest 20 files)                                    |

> [!NOTE]
> If `holidays.json` is missing or unreadable, Clondar Pro falls back to `DEFAULT_HOLIDAYS_JSON` (compiled from `config/holidays.json`) and generates a clean local copy.

---

## 6. Shared Crate `common_lib` Resolution

`Cargo.toml` resolves `common_lib` via a sibling directory relative path for both local development and CI builds:

```toml
common_lib = { path = "../common_lib", features = ["windows_desktop", "auto_update", "window_state", "calendar", "egui"] }
```

- **Local Development**: Check out the `common_lib` repository alongside `clondar` (`../common_lib`).
- **GitHub Actions CI/CD**: Both `ci.yml` and `release.yml` check out `clondar` and `common_lib` side-by-side in the workspace so the relative path resolves identically in automated builds.
