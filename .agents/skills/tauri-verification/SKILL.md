---
name: tauri-verification
description: >-
  Use this skill when verifying changes to source code in the clondar project (Pure Rust / eframe),
  running cargo check/clippy/test/doc/fmt, or determining whether verification can be skipped for
  markdown/documentation-only edits.
---

# Rust Verification & Quality Check Workflow (`clondar`)

本スキルは、`clondar`（Pure Rust + `eframe` / `egui` 構成）におけるコード変更時の品質検証およびドキュメント変更時の事前検証省略基準を定めた手順書です。

## 1. 検証省略の判断基準（迅速対応）

- **対象が Markdown のみ (`*.md` のみ)**:
  - Rust の事前検証（`cargo` コマンド）は **すべて省略** し、迅速に応答・反映します。
- **対象にプログラムコード (`*.rs`, `Cargo.toml`, `*.json` 等) が含まれる場合**:
  - 以下の検証手順を必ず実行します。

## 2. コード検証手順

コード変更後、以下の検証を順次実行してエラーや警告がないことを確認します。

```powershell
# 1. Rust 高速構文・型チェック
cargo check --all-targets

# 2. Rust 単体テスト実行
cargo test

# 3. Rust Clippy 静的リント解析（警告ゼロを担保）
cargo clippy --all-targets -- -D warnings

# 4. Rust コードフォーマット検証
cargo fmt --check

# 5. RustDoc ビルド検証（ドキュメント警告ゼロを担保）
cargo doc --no-deps --document-private-items
```

## 3. トラブルシューティング & 修正手順

- **Rust フォーマット違反 (`cargo fmt --check` 失敗時)**:
  - `cargo fmt` を実行して自動整形を適用します。
- **リント・テストエラー時**:
  - エラー出力を確認し、該当コードを修正して再検証します。
