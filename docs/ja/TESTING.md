# テストガイドライン (TESTING.md) - Clondar

[English Version](../en/TESTING.md) | **日本語版**

本ドキュメントでは、`Clondar Pro` (v2.0.0 Pure Rust 版) のテスト戦略、品質チェック方針、およびローカル実行手順について解説します。

---

## 1. テスト方針概要

v2.0.0 ではロジック・GUI ともに Rust 単一プロジェクトへ統合されたため、すべてのテストおよび静的解析をルート直下の `cargo` コマンドで一貫して検証します。

主なテスト検証対象は以下の通りです：
- **カレンダーグリッド・年跨ぎ祝日・境界値 (`src/calendar_pane.rs`)**:
  - 6週間 (42日間) グリッド生成、12月表示時の翌年元日（年跨ぎセル）の祝日取得、および年クランプ (`1900..=9999`) を検証します。
- **祝日入力検証・ウィンドウ安全ガード (`src/holidays_manager.rs`, `src/main.rs`)**:
  - 祝日登録フォームの月日境界検証（`test_validate_mmdd_input_boundaries`）、保存済み座標の画面外フォールバック・`NaN` 防御（`test_validate_saved_window_pos_safety_guard`）、および共有祝日エンジン疎通（`test_shared_holidays_engine_works`）を検証します。
- **共有クレート `common_lib` 連携テスト**:
  - 日本の祝日計算エンジン（`calendar::jp_holidays`）・自動更新 UI（`auto_update::egui_ui`）・パニックログ・画面外ガード・LCS Diff・再起動リトライ Mutex は `common_lib` 側の全フィーチャテスト（`cargo test --all-features`）で網羅検証します。
- **ビルド・インストーラーパッケージ検証**:
  - `winres` (`build.rs`) を含むリリースビルド `cargo build --release` と、NSIS スクリプト `installer/clondar.nsi` のコンパイル成功を確認します。

---

## 2. テストおよび検証実行手順

ローカル開発環境（プロジェクトルート）で以下のコマンドを実行し、コードの安全性を確認します：

### 2.1 単体テスト実行 (Rust)
```bash
cargo test
```

### 2.2 品質・事前検証コマンド群（コミット前チェックリスト）
コード変更時は以下のステップをすべてエラー・警告ゼロで通過することを確認します：

```bash
# 1. フォーマット検査
cargo fmt --check

# 2. 静的解析・Lint（警告をエラーとして扱う）
cargo clippy --all-targets -- -D warnings

# 3. 単体テスト実行
cargo test

# 4. RustDoc 生成確認
cargo doc --no-deps --document-private-items

# 5. 本番リリースビルド（任意・リリース前推奨）
cargo build --release
```

### 2.3 NSIS インストーラー検証（Windows 環境）
```powershell
makensis installer\clondar.nsi
```

---

## 3. テスト追加・保守のルール

1. **法改正に伴う祝日テストの追加**:
   - 日本の祝日法が改正された場合は、`config/holidays.json` の更新に合わせて `src/holidays.rs` 内のユニットテストにも検証ケースを追加してください。
2. **境界値テストの意識**:
   - 年末年始、閏年、振替休日が連続するゴールデンウィーク等の境界ケースを重点的にカバーします。
3. **OS 非依存 / Windows 依存の切り分け**:
   - GitHub Actions 等の CI 環境との互換性や非破壊性を保つため、実環境の状態を汚さない独立したユニットテストとして記述します。
