# Self-Test Report & System Architecture Diagram

**English** | [日本語版](../ja/TEST_REPORT.md)

## 1. Self-Test Report

### Testing Environment
- **OS**: Windows 11 (64-bit)
- **Toolchain**: Pure Rust (`rust-version = "1.96.0"`), `eframe 0.38.0` (`egui` + `glow`), `common_lib v0.5.1+`, NSIS (`makensis`)
- **Configuration**: Single-process native GUI, borderless, shadowless, transparent background, system tray residency, Named Mutex lock

### Verification Matrix & Results (v2.0.0)

| Test ID | Verification Target             | Expected Behavior                                                                            | Verification Result                                                                                                                 | Status   |
| :------ | :------------------------------ | :------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------- | :------- |
| TS-001  | Shared Holiday Engine & Grid    | Accurately computes Japanese holidays including cross-year calendar cells                    | `common_lib::calendar::jp_holidays` (9 tests) and `clondar` (`calendar_pane::tests`, etc.) pass cleanly                             | **PASS** |
| TS-002  | Input Bounds & Window Guard     | Rejects out-of-range dates and safely falls back off-screen / `NaN` window coordinates       | `test_validate_mmdd_input_boundaries` and `test_validate_saved_window_pos_safety_guard` pass                                        | **PASS** |
| TS-003  | Auto-Update & `common_lib`      | Titlebar auto-update UI, LCS diff, retry Mutex, and panic logs work accurately               | `common_lib --all-features` (80 unit + 27 doc tests) and all `clondar` unit tests pass 100%                                         | **PASS** |
| TS-004  | Formatting & Clippy Static Lint | Strict Rustfmt compliance and zero Clippy warnings                                           | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` exit with code 0                                                | **PASS** |
| TS-005  | Rustdoc Build Verification      | Full documentation compiles cleanly including private items                                  | `cargo doc --no-deps --document-private-items` succeeds with exit code 0                                                            | **PASS** |
| TS-006  | Release Executable Build        | Compiles `Clondar.exe` with embedded Windows icon & metadata via `winres`                    | `cargo build --release` completes cleanly, producing `target/release/Clondar.exe` (**4.89 MB**)                                     | **PASS** |
| TS-007  | NSIS Bilingual Installer Build  | Compiles JA/EN NSIS installer script with zero errors and zero warnings                      | `makensis installer\clondar.nsi` (UTF-8 BOM) succeeds with 0 warnings: `Clondar_Pro_2.0.0_x64-setup.exe` (**2.59 MB**)              | **PASS** |
| TS-008  | `glow` Memory Reduction Check   | Switching from `wgpu` to `glow` achieves low single-process private memory                   | Simultaneous Windows measurement on 2026-11-16 recorded 1 process / **68.45 MB** Private (vs. 190.74 MB Phase B / 293.06 MB `wgpu`) | **PASS** |

> *(Historical Tauri v2 / WebView2 test records TS-001..TS-034 are preserved at the `v1.4.4` Git tag and commit history.)*

---

## 2. System Architecture Diagram

```mermaid
graph TD
    classDef ui fill:#e0f2fe,stroke:#0284c7,stroke-width:2px,color:#0f172a;
    classDef core fill:#fef3c7,stroke:#d97706,stroke-width:2px,color:#0f172a;
    classDef storage fill:#bbf7d0,stroke:#16a34a,stroke-width:2px,color:#0f172a;
    classDef platform fill:#f1f5f9,stroke:#475569,stroke-width:2px,color:#334155;
    classDef config fill:#edd1ff,stroke:#a855f7,stroke-width:2px,color:#0f172a;

    subgraph OS_Platform [Windows OS]
        OpenGL["OpenGL (glow) / DWM Borderless Transparent"]:::platform
        TrayAPI["Windows System Tray API"]:::platform
        MutexAPI["Named Mutex: com.clondar.pro.mutex"]:::platform
    end

    subgraph ClondarApp [Pure Rust Single Binary: Clondar.exe]
        MainRS["main.rs: ClondarApp & Monthly Calendar"]:::core
        ClockRS["clock_pane.rs: Digital & Analog Clock"]:::ui
        ModalsRS["yearly_view / holidays_manager / help_modal"]:::ui
        VisualRS["icons.rs / theme.rs / font.rs"]:::ui
        TrayRS["tray.rs: System Tray Controller"]:::core
        HolidaysRS["holidays.rs: Holiday Engine & Validator"]:::core
        ConfigRS["config.rs: Local Persistence I/O"]:::core
        CommonLib["common_lib: Mutex / Diff / Counts"]:::core
    end

    subgraph LocalStorage [Local Configuration]
        BuiltinJSON["config/holidays.json (Embedded)"]:::config
        StateJSON["%LOCALAPPDATA%/com.clondar.pro/state.json"]:::storage
        HolidaysJSON["%LOCALAPPDATA%/com.clondar.pro/holidays.json"]:::storage
    end

    MutexAPI --> CommonLib
    MainRS <--> OpenGL
    TrayAPI <--> TrayRS
    TrayRS --> MainRS
    MainRS --> ClockRS
    MainRS --> ModalsRS
    MainRS --> VisualRS
    MainRS --> HolidaysRS
    HolidaysRS --> CommonLib
    BuiltinJSON -.-> ConfigRS
    ConfigRS <--> StateJSON
    ConfigRS <--> HolidaysJSON
```

---
**Created**: July 10, 2026  
**Last Updated**: November 16, 2026  
**Target Version**: Widget v2.1.0 (Pure Rust Native GUI with egui + glow)
