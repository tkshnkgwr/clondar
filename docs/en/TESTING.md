# Testing Guidelines (TESTING.md) - Clondar

**English** | [日本語版](../ja/TESTING.md)

This document describes the testing strategy, quality gate policies, and verification commands for **Clondar Pro v2.0.0** (Pure Rust edition).

---

## 1. Testing Overview

Because v2.0.0 unifies both core logic and native GUI rendering inside a single Rust crate at the repository root, all verification is executed directly via standard `cargo` tooling.

Primary testing targets include:
- **Calendar Grid, Cross-Year Holidays & Year Clamping (`src/calendar_pane.rs`)**:
  - Verifies 6-week (42-cell) grid layout, cross-year holiday resolution (e.g., Jan 1 in December), and year clamping (`1900..=9999`).
- **Input Validation & Off-Screen Window Guard (`src/holidays_manager.rs`, `src/main.rs`)**:
  - Verifies holiday date input bounds (`test_validate_mmdd_input_boundaries`), saved window coordinate off-screen/`NaN` fallback (`test_validate_saved_window_pos_safety_guard`), and shared holiday engine integration (`test_shared_holidays_engine_works`).
- **Shared Crate `common_lib` Full Suite**:
  - Japanese holiday engine (`calendar::jp_holidays`), egui auto-update UI (`auto_update::egui_ui`), panic logs, window safety guard, LCS diff, and retry Mutex are verified in `common_lib` via `cargo test --all-features`.
- **Release Binary & NSIS Packaging Verification**:
  - Ensures `cargo build --release` (with `build.rs` / `winres` resource embedding) and `makensis installer/clondar.nsi` succeed without errors.

---

## 2. Test Execution Procedures

Run the following commands from the project root:

### 2.1 Unit Tests
```bash
cargo test
```

### 2.2 Pre-Commit Quality Pipeline
Run every check below with zero warnings and zero errors after modifying Rust source code:

```bash
# 1. Formatting check
cargo fmt --check

# 2. Static analysis / Clippy (warnings denied)
cargo clippy --all-targets -- -D warnings

# 3. Unit tests
cargo test

# 4. Rustdoc verification
cargo doc --no-deps --document-private-items

# 5. Release build check (recommended before tagging)
cargo build --release
```

### 2.3 NSIS Installer Verification (Windows)
```powershell
makensis installer\clondar.nsi
```

---

## 3. Test Maintenance Guidelines

1. **Updating Holiday Coverage**:
   - Whenever Japanese public holiday legislation changes, update `config/holidays.json` and add matching regression tests in `src/holidays.rs`.
2. **Edge Case Verification**:
   - Cover year boundaries, leap years, and consecutive Golden Week substitute holidays.
3. **Hermetic Test Isolation**:
   - Keep unit tests self-contained so they never mutate user `%LOCALAPPDATA%` directories during automated CI runs.
