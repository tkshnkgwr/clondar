# Clondar Pro アーキテクチャ設計書 (Pure Rust / egui + glow 版)

[English Version](../en/ARCHITECTURE.md) | **日本語版**

このドキュメントでは、**Clondar Pro v2.0.0** のシステム構成、単一プロセス設計、UI 描画ループ、状態管理、および共有ライブラリ（`common_lib`）との連携に関する技術的な詳細を記述します。

> [!NOTE]
> 旧 Tauri v2 + WebView2 + React 構成（v1.4.4）は、Git タグ `v1.4.4` および過去コミット履歴に保全されています。v2.0.0 以降は WebView2・Node.js を完全に廃した **Pure Rust ネイティブ GUI 構成** です。

---

## 1. システム概要・目的

**Clondar Pro** は、Windows デスクトップ専用の常駐型「時計・カレンダーウィジェット」アプリケーションです。  
「壁紙一体化」をコンセプトとし、枠なし・影なし・背景透過によるミニマルなデザインと、単一ネイティブバイナリによる低メモリ・ローカル完結動作（通常動作時オフライン・テレメトリゼロ）を両立しています。

### 主な目的と特徴
- **壁紙に溶け込むデザイン**: ウィンドウのタイトルバーや枠線、OS 標準のドロップシャドウを排除し、デスクトップ上に直接時刻とカレンダーを描画します。
- **単一プロセス・軽量常駐**: `egui` (`eframe 0.38.0`) + **`glow` (OpenGL)** バックエンドにより、WebView2 サブプロセス群を持たない単一プロセスで軽量動作します。
- **日本の祝日計算エンジンとカスタマイズ**: 共有クレート `common_lib::calendar::jp_holidays` と外部 JSON 設定（`holidays.json`）により、年跨ぎセルを含む日本の祝日計算とアプリ内での GUI 編集・差分比較・初期化を行えます。
- **システム整合性・自己更新**: 再起動リトライ付き多重起動防止（Named Mutex）、マルチモニター画面外ロスト防止ガード、パニックログ自動保存、システムトレイ常駐、およびタイトルバー自動更新（SHA-256 検証＋脱皮スワップ）を備えています。

---

## 2. 技術スタック

v2.0.0 ではフロントエンド（Node.js / React）とバックエンドの境界をなくし、全レイヤーを Rust で統一しています。

- **Rust (Edition 2021, rust-version 1.96.0)**: アプリケーション全体を構成するシステムプログラミング言語。メモリ安全性とネイティブ実行速度を保証します。
- **eframe / egui (v0.38.0, `glow` + `default_fonts`)**: 即時モード（Immediate Mode）GUI フレームワーク。重いシェーダコンパイラ群を伴う `wgpu` を無効化し、OpenGL 単体の **`glow`** バックエンドを選択することで大幅なメモリ削減を実現しています。
- **chrono (v0.4.38)**: 現在時刻取得・ローカルタイムゾーン・暦日計算ライブラリ。
- **serde / serde_json (v1.0)**: `state.json` および `holidays.json` の高速かつ型安全な読み書き・シリアライズを担当します。
- **tray-icon (v0.26.1)**: Windows システムトレイアイコンおよびコンテキストメニュー制御を担当します。
- **common_lib (共有クレート)**: 日本の祝日計算エンジン（`calendar::jp_holidays`）、タイトルバー自動更新 UI（`auto_update::egui_ui`）、マルチモニター画面外ガード（`desktop::window_state`）、再起動リトライ付き多重起動防止（`desktop::acquire_single_instance_with_retry`）、パニックログ自動保存（`diagnostics::panic_log`）、LCS 差分計算（`compute_diff`）、件数集計（`count_occurrences`）を提供する共通ライブラリです。
- **winres (v0.1, build-dependencies)**: `build.rs` 経由で `icons/icon.ico` と Windows 製品バージョンメタデータを `Clondar.exe` へ埋め込みます。

---

## 3. ディレクトリ構成と設計意図

```text
clondar/ (プロジェクトルート)
├── .agents/                    # AI開発者向けルール・スキル定義
│   └── AGENTS.md               # コーディング・検証ガイドライン
├── .github/                    # CI/CD 自動化設定 (GitHub Actions)
│   ├── dependabot.yml          # GitHub Actions 依存関係自動更新
│   └── workflows/
│       ├── ci.yml              # Pure Rust CI (fmt / clippy / test / doc)
│       └── release.yml         # Windows Release ビルド + NSIS + ZIP / SHA256SUMS 生成
├── .gitattributes              # 改行コード統一設定 (LF / Windows スクリプト CRLF)
├── config/
│   └── holidays.json           # 標準祝日定義 (バイナリに include_str! で内蔵)
├── docs/                       # 設計書・仕様書・運用ガイド類
│   ├── assets/                 # README 用スクリーンショット画像
│   ├── ja/                     # 日本語ドキュメント一式
│   └── en/                     # 英語ドキュメント一式
├── icons/
│   └── icon.ico                # Windows アプリケーション / インストーラーアイコン
├── installer/
│   └── clondar.nsi             # NSIS インストーラースクリプト (日英対応・HKCU 導入)
├── scripts/
│   └── bump-version.ps1        # 一括バージョン更新スクリプト
├── src/                        # Pure Rust アプリケーションソースコード
│   ├── main.rs                 # エントリポイント、ウィンドウ枠制御、メインループ
│   ├── clock_pane.rs           # 左ペイン UI (デジタル / アナログ時計・切替操作)
│   ├── calendar_pane.rs        # 右ペイン UI (6週間固定カレンダー・年跨ぎ祝日描画)
│   ├── updater.rs              # タイトルバー自動更新アダプタ (common_lib::auto_update 連携)
│   ├── holidays_manager.rs     # 祝日設定マネージャーモーダル (編集 / 生データ / Diff)
│   ├── yearly_view.rs          # 年間カレンダーオーバーレイモーダル (12ヶ月表示)
│   ├── help_modal.rs           # ヘルプ＆アプリ情報モーダル
│   ├── icons.rs                # 豆腐文字化けを防ぐカスタムベクター線画アイコン群
│   ├── theme.rs                # ダーク / ライト / 背景透過パレット・モーダル枠描画
│   ├── tray.rs                 # システムトレイアイコン・右クリックメニューイベント処理
│   ├── font.rs                 # Windows 日本語フォント (游ゴシック UI 等) 読み込み
│   └── config.rs               # ユーザー設定・ウィンドウ座標・holidays.json 永続化
├── build.rs                    # Windows アイコン・バージョンリソース埋め込みスクリプト
└── Cargo.toml                  # 依存関係・パッケージ定義 (`Clondar` v2.0.0)
```

### ディレクトリ構成の設計意図
1. **リポジトリ直下への Rust パッケージ統合**: `cargo check` / `cargo test` / `cargo clippy` / `cargo doc` / `cargo build --release` をルート直下で即座に実行でき、ビルド構成がシンプルです。
2. **機能別モジュール分割 (`src/`)**: 1ファイルが肥大化（1000行超）しないよう、時計ペイン（`clock_pane.rs`）、カレンダーペイン（`calendar_pane.rs`）、自動更新（`updater.rs`）、各モーダル、ベクターアイコン、設定永続化を明確に分離しています。
3. **共通基盤 (`common_lib`) へのロジック集約**: 日本の祝日算出エンジン（`calendar::jp_holidays`）・自動更新 UI（`auto_update::egui_ui`）・パニックログ（`diagnostics::panic_log`）・画面外ガード（`desktop::window_state`）を `common_lib` へ切り出し、重複コードを排除しています。

---

## 4. プロセスモデルと実行ライフサイクル

v2.0.0 は WebView2 サブプロセスを一切生成しない **単一プロセス・即時モード描画モデル** です。

```mermaid
graph TD
    subgraph OS [Windows OS]
        WinWM["Window Manager / OpenGL (glow)"]
        TrayAPI["Windows System Tray API"]
        MutexAPI["Named Mutex: com.clondar.pro.mutex"]
    end

    subgraph ClondarProc [単一プロセス: Clondar.exe]
        MainRS["main.rs: ClondarApp / eframe ループ"]
        FontRS["font.rs: フォント初期化"]
        TrayRS["tray.rs: トレイメニュー制御"]
        ThemeRS["theme.rs & icons.rs: 配色・線画描画"]
        ClockRS["clock_pane.rs: デジタル / アナログ時計"]
        CalRS["calendar_pane.rs: 6週間カレンダー描画"]
        UpdaterRS["updater.rs: タイトルバー自動更新"]
        Modals["yearly_view / holidays_manager / help_modal"]
        ConfigRS["config.rs: 永続化 I/O"]
        CommonLib["common_lib: 祝日 / 自動更新 / Mutex / 画面外ガード / パニックログ / Diff"]
    end

    MutexAPI -->|"二重起動チェック (再起動リトライ付き)"| CommonLib
    MainRS --> FontRS
    MainRS <--> WinWM
    TrayAPI <--> TrayRS
    TrayRS -->|"表示切替・Pin・座標リセット・更新確認・終了"| MainRS
    MainRS --> ThemeRS
    MainRS --> ClockRS
    MainRS --> CalRS
    MainRS --> UpdaterRS
    MainRS --> Modals
    CalRS -->|"祝日計算"| CommonLib
    UpdaterRS -->|"GitHub Releases 照会・スワップ"| CommonLib
    Modals -->|"LCS Diff / 集計 / 祝日検証"| CommonLib
    MainRS <-->|"state.json / holidays.json"| ConfigRS
```

### 4.1 二重起動の防止 (Named Mutex) ＆ 自己更新再起動
- 起動直後に `common_lib::desktop::acquire_single_instance_with_retry("com.clondar.pro.mutex", ...)` を呼び出し、OS レベルの名前付きミューテックスを取得します。
- 通常起動時に別プロセスがロックを保持している場合は二重起動を行わず即座に安全終了します。自己更新による再起動時（`--restarted` 引数付き）は旧プロセス側でロックを先に解放し、新プロセス側で短いリトライを行うことで確実に引き継ぎます。

### 4.2 トレイ常駐と省電力再描画ループ
- `Esc` キーまたはタイトルバーの閉じるボタン押下時はプロセスを終了せず、ウィンドウを非表示にしてシステムトレイへ格納します（トレイ初期化に失敗していた場合は復帰不能を防ぐため安全に終了します）。
- 完全終了はトレイメニューの「終了」から実行し、終了時に現在の表示設定およびウィンドウ座標を保存します。
- 再描画間隔は、アナログ時計表示時や秒表示 ON 時などの表示要件に応じて最適化し、待機時 CPU 負荷を抑えています。

---

## 5. 永続化ストレージ仕様

すべての設定・ログデータは `%LOCALAPPDATA%\com.clondar.pro\` 配下にローカル保存されます（外部通信は自動更新確認時の GitHub Releases への HTTPS 通信のみで、テレメトリ送信は一切行いません）。

| ファイル / フォルダ | 担当モジュール             | 主な保存データ                                                                                          |
| :------------------ | :------------------------- | :------------------------------------------------------------------------------------------------------ |
| `state.json`        | `config.rs`                | `is_24_hour`, `show_seconds`, `clock_type`, `is_dark_mode`, `is_transparent`, `is_pinned`, `window_pos` |
| `holidays.json`     | `config.rs`                | 固定祝日・ハッピーマンデー・天皇誕生日・振替/国民の休日キーワード・年別特例定義                         |
| `update.log`        | `updater.rs` / `common_lib`| 自動更新チェック・ダウンロード・スワップの診断ログ（256 KiB・1世代ローテーション）                      |
| `logs/`             | `common_lib::diagnostics`  | パニック・致命的起動エラー時のクラッシュレポート（最新 20 件を自動保持）                                |

> [!NOTE]
> `holidays.json` が存在しない、または構文破損している場合は、バイナリ内蔵の `DEFAULT_HOLIDAYS_JSON`（`config/holidays.json`）から自動生成・フォールバックします。

---

## 6. 共有クレート `common_lib` の解決

`Cargo.toml` では開発時の即応性と CI 再現性を両立するため、兄弟ディレクトリへの相対パスで `common_lib` を参照しています。

```toml
common_lib = { path = "../common_lib", features = ["windows_desktop", "auto_update", "window_state", "calendar", "egui"] }
```

- **ローカル開発時**: `clondar/` と同階層（`../common_lib`）に `common_lib` リポジトリを配置します。
- **GitHub Actions CI/CD**: `ci.yml` および `release.yml` が `clondar/` と並列に `common_lib/` を自動チェックアウトするため、同一の相対パス解決がそのまま動作します。
