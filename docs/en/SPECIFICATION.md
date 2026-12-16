# Clondar Pro Product Specification (Pure Rust / egui + glow Edition)

**English** | [日本語版](../ja/SPECIFICATION.md)

## 1. Product Overview
**Clondar Pro** is a Pure Rust (`eframe 0.38.0` / `egui` + `glow`) desktop clock & calendar widget designed exclusively for Windows.  
Embodying "wallpaper integration," it eliminates standard window borders and drop shadows over transparent backgrounds while delivering single-process, WebView2-free lightweight execution.

---

## 2. System Architecture Diagram (Mermaid)

```mermaid
graph TD
    subgraph OS_Layer [Windows OS]
        OpenGL["OpenGL (glow) / DWM Borderless Transparent"]
        TrayAPI["Windows Tray API"]
        Mutex["Named Mutex: com.clondar.pro.mutex"]
    end

    subgraph App_Layer [Pure Rust Application: src/]
        MainRS["main.rs: ClondarApp / Frame & Event Loop"]
        ClockRS["clock_pane.rs: Digital & Analog Clock Pane"]
        CalRS["calendar_pane.rs: 6-Week Grid & Cross-Year Holidays"]
        UpdaterRS["updater.rs: Titlebar Auto-Update Adapter"]
        ModalsRS["yearly_view.rs / holidays_manager.rs / help_modal.rs"]
        VisualRS["icons.rs / theme.rs / font.rs: Vector Icons & Fonts"]
        TrayRS["tray.rs: System Tray Menu"]
        ConfigRS["config.rs: State & Holiday Persistence I/O"]
    end

    subgraph Shared_Crate [Shared Crate]
        CommonLib["common_lib: Holidays / AutoUpdate / Mutex / WindowGuard / PanicLog / Diff"]
    end

    subgraph Data_Layer [Local Data]
        BuiltinJSON["config/holidays.json (Compiled-in Default)"]
        StateJSON["%LOCALAPPDATA%\\com.clondar.pro\\state.json"]
        HolidaysJSON["%LOCALAPPDATA%\\com.clondar.pro\\holidays.json"]
        LogsDir["%LOCALAPPDATA%\\com.clondar.pro\\logs\\ & update.log"]
    end

    Mutex --> CommonLib
    MainRS --> OpenGL
    TrayAPI <--> TrayRS
    TrayRS --> MainRS
    MainRS --> ClockRS
    MainRS --> CalRS
    MainRS --> UpdaterRS
    MainRS --> ModalsRS
    MainRS --> VisualRS
    CalRS --> CommonLib
    UpdaterRS --> CommonLib
    ModalsRS --> CommonLib
    BuiltinJSON -.->|"include_str!"| ConfigRS
    ConfigRS <--> StateJSON
    ConfigRS <--> HolidaysJSON
    CommonLib --> LogsDir
```

---

## 3. Core Features Detail

### 3.1 Desktop Widget Behavior
* **Window Transparency**: Renders typography and calendar cells transparently directly onto the wallpaper when transparency mode is enabled.
* **Borderless & Shadowless**: Removes OS window chrome, title bars, and drop shadows.
* **Always on Top (Pin)**: Keeps the widget pinned above other open application windows.
* **Drag-to-Move**: Drag anywhere on the title bar or background area to reposition freely.
* **Hide to Tray**: Pressing `Esc` (dismissing any open modal first) or clicking close minimizes/hides the widget into the system tray.
* **System Tray Context Menu**: Supports Show/Hide, Toggle Always on Top, Reset Position, Check for Updates, and clean Exit.
* **Titlebar Auto-Update (`updater.rs` + `common_lib::auto_update`)**: Checks GitHub Releases in the background (or manually via tray menu), displays a titlebar badge when a newer version is available, performs SHA-256 verified download and in-place binary swap on click, and presents a one-click Restart button.

### 3.2 Clock Pane (`clock_pane.rs`)
* **Mode Switcher**: Centered `DIGITAL` / `ANALOG` pill tabs.
* **Digital Clock**: High-contrast bold tabular digits without layout shift during updates, plus 12H/24H (AM/PM) and seconds visibility toggles.
* **Analog Clock**: Enlarged circular dial with smooth sweep second-hand rotation (automatically disables the `24H` control button while Analog mode is active).
* **Locked Bottom Control Row**: Bottom control chips (`24H`, seconds toggle, theme toggle) stay vertically aligned across mode and 12H/24H transitions.

### 3.3 Calendar & Holiday Features (`calendar_pane.rs`, `yearly_view.rs`, `holidays_manager.rs`, `common_lib::calendar`)
* **Fixed 6-Week Grid**: Always renders 42 day cells (including cross-year holiday highlights) so widget height never jumps between months.
* **Japanese Holiday Engine (`common_lib::calendar::jp_holidays`)**: Evaluates fixed dates, Happy Mondays, Vernal/Autumnal Equinoxes, Emperors' Birthdays, substitute holidays, bridge national holidays, and year overrides natively in Rust.
* **Yearly Overlay (`yearly_view.rs`)**: Full-canvas 12-month view with previous/next year controls.
* **Holidays Manager (`holidays_manager.rs`)**: Integrates with `common_lib` to provide visual fixed-holiday editing, Raw JSON editing, LCS diff visualization, keyword occurrence metrics, Reset to built-in defaults, and Save/Apply to `%LOCALAPPDATA%\com.clondar.pro\holidays.json` with strict Serde date/week bounds validation.

### 3.4 State Persistence & Resilience (`config.rs` / `common_lib`)
* Persists preferences and `window_pos` locally inside `%LOCALAPPDATA%\com.clondar.pro\state.json`, validated at startup with `common_lib::desktop::window_state` so disconnected monitors trigger an automatic fallback to centered placement.
* Records panic and fatal startup error logs automatically under `%LOCALAPPDATA%\com.clondar.pro\logs\` (retaining the latest 20 logs) via `common_lib::diagnostics::panic_log`.

### 3.5 Help & App Info (`help_modal.rs`)
* Opened via the title bar `?` icon, presenting dynamic versioning (`CARGO_PKG_VERSION`), architecture overview, and six uniform-height feature cards.

---

## 4. Visual & Build Specifications

* **Custom Vector Line Icons (`icons.rs`)**: Prevents OS emoji font fallbacks and tofu glyphs.
* **System Japanese Typography (`font.rs`)**: Loads Windows Yu Gothic UI fonts with tuned alignment.
* **Release Profile (`Cargo.toml`)**: Applies `opt-level = 'z'`, `lto = true`, `codegen-units = 1`, `panic = 'abort'`, and `strip = true`.
* **Packaging (`build.rs` & `installer/clondar.nsi`)**: Embeds `icons/icon.ico` and version metadata via `winres` into `Clondar.exe` and compiles a bilingual Japanese/English NSIS installer targeting `%LOCALAPPDATA%\Clondar Pro\`.

---

**Last Updated**: November 16, 2026  
**Version**: 2.1.0
**Internal Version**: 2.1.0.0
