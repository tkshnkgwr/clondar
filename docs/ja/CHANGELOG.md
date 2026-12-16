# Changelog

[English Version](../en/CHANGELOG.md) | **日本語版**

## [2.1.0] - 2026-12-16
### Added
- **タイトルバー自動更新機能（`updater.rs` + `common_lib::auto_update::egui_ui`）**:
  - GitHub Releases の最新バージョンをバックグラウンド照会し、新版検知時にタイトルバーへ「最新バージョンがあります」ボタンを表示。クリックで SHA-256 検証付きダウンロード＆実行中バイナリの安全置換（`.old` 脱皮スワップ）を実施し、「再起動」ボタンから即時最新版へ切り替え可能。
  - トレイ右クリックメニューに「更新を確認」を追加し、`.github/workflows/release.yml` にてポータブル ZIP（`Clondar-<tag>-windows-x86_64.zip`）および `SHA256SUMS.txt` を自動生成・添付するよう拡張。
- **パニックログ自動保存 ＆ マルチモニター画面外ロスト防止ガード**:
  - `common_lib::diagnostics::panic_log` によりクラッシュ・起動失敗ログを `%LOCALAPPDATA%\com.clondar.pro\logs\` へ自動保存・ローテーション。
  - `common_lib::desktop::window_state` により外部モニター切断等で画面外になった保存座標を自動検出し、中央配置へ安全にフォールバック。
- **品質・運用基盤強化**:
  - `.gitattributes` を新設して改行コードを LF 統一、`.github/workflows/ci.yml` へ `cargo doc --no-deps --document-private-items` 検証を追加、`installer/clondar.nsi` のアンインストール処理へ `Clondar.exe.old` 削除を追加。

### Changed
- **`eframe` / `egui` を `0.37.0` から `0.38.0` へアップデート**（`glow` + `default_fonts` 構成、および取り下げ済み依存パッケージの最新パッチ化）。
- **共有クレート `common_lib v0.5.1+` への共通機能切り出し ＆ モジュール整理**:
  - 日本の祝日算出エンジン（旧 `src/holidays.rs`）を `common_lib::calendar::jp_holidays` へ移管し重複コードを削除。
  - 再起動リトライ付き二重起動防止ロック（`common_lib::desktop::acquire_single_instance_with_retry`）および `egui` 自動更新 UI（`common_lib::auto_update::egui_ui`）へ統合。
  - `src/main.rs` からカレンダーペイン描画およびグリッド構築を `src/calendar_pane.rs` へ分離（1,000 行未満へスリム化）。

### Fixed
- 12月表示時の翌年1月1日（元日）など、年跨ぎセルの祝日が描画されない不具合を修正。
- トレイアイコン初期化失敗時にウィンドウを閉じると復帰不能になる問題を修正（安全終了へフォールバック）。
- カレンダー年移動の上下限ガード（`1900..=9999`）および `font.rs` の `impact` フォントファミリ欠落防止フォールバックを追加。

## [2.0.0] - 2026-11-16
### Changed (Breaking / Architecture Overhaul)
- **Pure Rust ネイティブ GUI 化（脱 WebView2 / 脱 React・Node.js）**:
  - Phase C として検討・検証していた **egui (`eframe 0.37.0`) + `glow` (OpenGL)** による純粋な Rust 単一プロセス構成へ移行し、`src-tauri`・WebView2・React・Vite・Node.js 一式を撤去（旧 Tauri v2 / v1.4.4 系の履歴は Git タグ `v1.4.4` および過去コミット履歴に保全）。
  - `eframe` のデフォルトバックエンド（`wgpu`：固有メモリ `293.06 MB`）から軽量な **`glow`（OpenGL 単体）** へ切り替えたことで、プロセス数 **1**、固有メモリ **`68.45 MB`** を達成（Phase B WebView2 版 `190.74 MB` / 7プロセス比 **`-122.29 MB`・-64.1%**、v1.4.1 比 **`-139.06 MB`・-67.0%**）。
- **プロジェクト構成のルート昇格とモジュール分割**:
  - ソースコードをリポジトリ直下の `src/` へ統合し、`main.rs`・`clock_pane.rs`・`holidays.rs`・`holidays_manager.rs`・`yearly_view.rs`・`help_modal.rs`・`icons.rs`・`theme.rs`・`tray.rs`・`font.rs`・`config.rs` の単一責務モジュール群へ分割整理。
  - UI 設定・物理ウィンドウ座標を `%LOCALAPPDATA%\com.clondar.pro\state.json` へ直接保存する純 Rust 永続化層（`config.rs`）を実装。
- **ビルド・CI/CD・インストーラーの Pure Rust + NSIS 化**:
  - `build.rs`（`winres`）による `icons/icon.ico` と Windows バージョン情報の直接埋め込みに対応し、出力バイナリ名を `Clondar.exe` へ統一。
  - `installer/clondar.nsi` を新設し、日本語/英語対応の NSIS インストーラー（`$LOCALAPPDATA\Clondar Pro\Clondar.exe` 配置・スタートメニュー登録・アンインストーラー登録）を整備。
  - `scripts/bump-version.ps1`、`.github/workflows/ci.yml`、`.github/workflows/release.yml`、`.github/dependabot.yml` を Pure Rust + NSIS 構成へ全面刷新。

### Added & Improved
- **ベクター線画アイコンと日本語フォント最適化**:
  - 絵文字（豆腐文字化けリスク）を廃止し、`icons.rs` によるカスタムベクター線画アイコンを実装。
  - `font.rs` にて Windows 標準フォント（游ゴシック UI 等）を読み込み、デジタル時計には重厚なボールド数字表示を適用。
- **UI レイアウトのブラッシュアップ**:
  - `DIGITAL / ANALOG` 切替タブの中央配置、下部コントロールボタン群（`24H`・`秒表示`・テーマ切替）の座標固定化、Analog 表示時の `24H` ボタン無効化、アナログ時計の視認性向上（1.2倍拡大）を実施。
  - 年間カレンダー（`yearly_view.rs`）・祝日設定マネージャー（`holidays_manager.rs`）・ヘルプモーダル（`help_modal.rs`、カード高さ統一）を全画面ネイティブ UI として実装。

## [1.4.4] - 2026-11-09
### Fixed
- **祝日計算エンジンの最適化とRust IPC連携**:
  - `holidays.js` において年ごとの祝日キャッシュ構造（`holidaysCache`）を導入し、Tauri実行環境下では Rust バックエンドの型安全な `get_holidays` IPCコマンドを自動プリフェッチ・活用するよう最適化。
  - 非Tauri環境（Webブラウザやテスト）では従来の JavaScript 祝日計算アルゴリズムへ安全にフォールバック。
- **祝日設定マネージャーの入力値バリデーション強化**:
  - `HolidaysManager.jsx` の祝日追加フォームにおいて、月（01〜12）、日（01〜31）、および各月の日数上限を事前にチェックするバリデーションを追加し、無効な日付の登録をフォーム段階で即座に遮断・通知。
- **ヘルプモーダルのバージョンフォールバック統一**:
  - `HelpModal.jsx` のバージョンバッジにおいて、動的取得失敗時のフォールバック表記を `tauri.js` の規定値（`0.0.0-dev`）と完全同期（`v0.0.0-dev`）。
- **イベントリスナー購読解除の安全ガード**:
  - `App.jsx` のアンマウント時クリーンアップにおいて、トレイイベントリスナーの購読解除（Unlisten）に対する null/undefined 安全チェックを強化。

### Documentation
- **ドキュメント全体の包括的見直しと記載漏れの解消**:
  - `README.md` および `README_JA.md` を全面的に見直し、主要機能、動作要件、操作方法（ショートカット・トレイ）、ビルド手順、ドキュメント目次を大幅拡充。
  - `TODO.md`（日・英）の Done リストに v1.4.2 および v1.4.3 の完了項目を追記し、Backlog にウィジェット倍率調整・ポモドーロタイマー・更新チェッカー等の実用的提案を追加。
  - `docs/en/INSTRUCTIONS.md` を新設し、日・英の AI 開発指示書の完全同期と相互リンクを確立。
  - `SPECIFICATION.md`、`TESTING.md`、`RELEASE.md` のバージョン表記およびテスト観点（Rust バックエンド単体テスト）の記載漏れを更新。

## [1.4.3] - 2026-10-27
### Changed
- **オープンソースライセンスの変更**:
  - プロジェクトのライセンスを MIT License から **GNU General Public License v3.0 or later (GPL-3.0-or-later)** へ移行。
  - `LICENSE`、`package.json`、`Cargo.toml`、`README.md`、`README_JA.md`、および関連ドキュメントのライセンス表記を GPL-3.0-or-later に更新。

## [1.4.2] - 2026-10-27
### Fixed
- **オフライン完結性の強化と静的設定ファイルの整合性修正**:
  - `index.html` に残存していた外部 Google Fonts CDN リンクを除去し、完全オフライン稼働設計を徹底。
  - `public/config/holidays.json` の `fixed` セクションに残っていた `"02-23": "天皇誕生日"`（`emperor_birthdays` で動的算出されるため重複し、1999年以前のテストや設定差分に影響していた項目）を削除し、Rust・JS の内蔵デフォルト定義と完全に一致するよう修正。
  - Node.js / Vitest テスト環境での `initHolidays()` 実行時に相対パス `/config/holidays.json` への `fetch` が `Invalid URL` エラーを出力していた問題を、`window.location.origin` の存在チェックを追加することでクリーンに解消。

### Changed
- **CI ワークフローおよびビルドスクリプトの改善**:
  - `package.json` に `"lint": "vite build"` スクリプトを追加し、標準の事前検証手順と完全整合。
  - `.github/workflows/ci.yml` にフロントエンド単体テスト（`npm test`）ステップを追加。
  - `scripts/bump-version.ps1` が `docs/en/TEST_REPORT.md` の `**Target Version**` フィールドも確実に一括更新できるよう改善。

### Documentation
- **全ドキュメントの最新化と整合性確認**:
  - `docs/ja/` および `docs/en/` 配下の全設計書・ガイド・仕様書・テスト報告書・Todo リストにおける旧 `ui/` パス、古いコマンド記述、UI説明のズレをすべて最新構成に同期し、Markdown テーブルの垂直整列を完了。

## [1.4.1] - 2026-09-08
### Added
- **ヘルプ＆アプリ情報モーダルの新設 (`HelpModal.jsx`)**:
  - ウィンドウタイトルバーにヘルプボタン（❓アイコン）を追加。
  - アプリの概要、動的バージョンバッジ（`v1.4.1`）、および6つの主要操作ガイド（基本操作、時計表示切替、カレンダー操作、祝日マネージャー、トレイ連携、キーボード操作）を一覧できるグラスモーフィズムデザインのモーダルを実装。
  - 閉じるボタン、背景オーバーレイクリック、および Esc キー押下（アプリ本体を終了させずにモーダルのみ閉じる安全設計）に対応。
- **祝日算出エンジンおよび設定バリデーションの Rust 化 (`holidays.rs`)**:
  - `src-tauri/src/holidays.rs` モジュールを新設し、固定祝日、新旧ハッピーマンデー、歴代天皇誕生日、天文計算（春分・秋分）、振替休日（連休繰り下げ対応）、国民の休日、および特定年の特例オーバーライドの算出処理を Rust バックエンドへ移行。
  - 新規 IPC コマンド `get_holidays(year)` を実装し、指定西暦年の祝日マップ（`HashMap<String, String>`）を高速・型安全に一括計算。
  - 新規 IPC コマンド `reset_holidays_json` を実装し、内蔵デフォルト設定への安全な強制復元（リセット）機能を提供。
  - 祝日マネージャー (`HolidaysManager.jsx`) に「初期化」ボタンを追加。
- **ユニットテストスイートの最新化・大幅拡充**:
  - **Rust バックエンド (`cargo test`)**: 祝日計算の全10テストに加え、`common_lib` を利用した差分計算ロジック（`test_holidays_diff_logic`）および単語頻度集計ロジック（`test_word_count_logic`）の単体テストを新設。全12件すべてパス。
  - **フロントエンド (`Vitest`)**: `holidays.test.js`（10テスト）に加え、`tauri.test.js`（6テスト: 環境判定、ウィンドウ取得、バージョンフォールバック、安全終了、ウィンドウ位置復元、位置移動リスナー登録）を拡充し、合計16テストを全件パス。

### Changed
- **Tauri 公式標準フォルダ構成への統一と不要ファイルの整理**:
  - `ui/` サブディレクトリを廃止し、ルート直下の `src/`（フロントエンド）と `src-tauri/`（バックエンド）による公式標準構成へ移行。
  - ルート直下で `npm test`、`npm run build`、`cargo check`、`cargo tauri dev` などのコマンドが直接実行可能に。
  - 不要となった空フォルダ `ui/config` を削除。
  - `src-tauri/tauri.conf.json`、`scripts/bump-version.ps1`、GitHub Actions ワークフロー（`ci.yml`, `release.yml`）のパス参照を新構成に合わせて更新。

### Security & Reliability
- **Serde による祝日設定 JSON の強型付け・範囲バリデーション**:
  - `save_holidays_json` 実行時、Serde 構造体 `HolidayConfig` による月（1〜12）、日（1〜31）、週番号（1〜5）、MM-DD 形式の事前スキーマ・範囲妥当性チェックを Rust 側で強制。破損データや不正な値の混入を未然に防止。

### Documentation & Code Quality
- **RustDoc および TypeDoc/JSDoc ドキュメントコメントの再進化**:
  - **RustDoc**: `src-tauri` 側の全モジュール（`main.rs`, `lib.rs`, `build.rs`, `holidays.rs`）、IPC コマンド、構造体、定数に対し、実行ライフサイクル、引数、戻り値、エラー条件、パニック条件を網羅した詳細な日本語 RustDoc を整備。
  - **TypeDoc / JSDoc**: フロントエンド（`holidays.js`, `tauri.js`, `Clock.jsx`, `Calendar.jsx`, `HelpModal.jsx`, `HolidaysManager.jsx`, `App.jsx`, `holidays.test.js`, `tauri.test.js`）において、`@typedef` によるデータ構造・Props・座標オブジェクトの型宣言を定義し、全関数の `@async`, `@param`, `@returns`, `@example` ドキュメントを包括的に拡充。
- **全ドキュメントの最新化と整合性確認**:
  - `docs/` 配下の全設計書・ガイド・テスト報告書における旧 `ui/` パスを新構成に更新し、Markdown テーブルの垂直整列を完了。

## [1.3.8] - 2026-08-17
### Performance & Optimization
- **時計定期更新タイマーのインターバル最適化**: `App.jsx` において、毎秒10回の一律更新から、表示モードに応じた動的間隔（秒非表示時は1000ms、デジタル秒表示時は250ms、アナログ秒表示時は100ms）へ調整し、アイドル時の不要な再レンダリングとCPU負荷・消費電力を削減。
- **カレンダー日付配列生成のメモ化**: `Calendar.jsx` において、42日分の日付配列生成（`calendarDays`）を `useMemo` でキャッシュ化し、親コンポーネント再評価時の不要なオブジェクト再生成を排除。

### Documentation
- **Markdown（CommonMark / GFM 仕様）およびテーブル垂直整列への全体改訂**: 全ドキュメント（日本語・英語・ルート直下）について、CommonMark/GFM 構文規則への完全準拠と、`RULES.md` に従った gVim 視認性向上のためのテーブル垂直整列を実施。

### Added
- **フロントエンドにおける祝日計算ロジックのユニットテスト（Vitest）**: `ui/src/utils/holidays.test.js` にて、固定祝日、新旧ハッピーマンデー、天文計算（春分・秋分）、振替休日、国民の休日、および特定年のカスタムオーバーライド（オリンピック特例等）の算出処理を検証するテストを整備。
- **バックエンドにおけるデフォルトJSONのバリデーションテスト**: `src-tauri/src/main.rs` にて、内蔵のデフォルトの祝日JSON (`DEFAULT_HOLIDAYS_JSON`) が正しい形式でパースでき、必要なフィールドをすべて有しているか検証するユニットテストを実装。
- **コード全体へのドキュメントコメント（RustDoc/JSDoc）追加**:
  - Rust 側 (`lib.rs` / `main.rs`) に RustDoc コメントを追加。
  - フロントエンド React 側 (`main.jsx` / `App.jsx` / 各コンポーネント / ユーティリティ) に JSDoc コメントを追加し、引数 (`@param`) や戻り値 (`@returns`) のドキュメンテーションを整備。
- **ガイドラインへのドキュメンテーション同期ルールの追加**:
  - `.agents/AGENTS.md` に「9. ドキュメントコメント（RustDoc/JSDoc）の作成と同期」のセクションを追加。今後の仕様変更時にドキュメントコメントを同期して更新すること、またコメントの日本語表記を原則とすることをルール化。

### Changed
- **「設定生データ（Raw）」の編集機能およびフロントエンドJSONバリデーションの実装**: `HolidaysManager.jsx` の「設定生データ」タブを表示専用 (`pre`) から編集可能なテキストエリア (`textarea`) に変更。保存時およびタブ切り替え時に、入力された JSON の構文エラーや必須フィールドのデータ型チェック（オブジェクトや配列の簡易スキーマ検証）をフロントエンド側で実行し、エラーがあればアラートを表示して保存を中断する仕組みを導入。
- **エラーメッセージおよびログ出力等の日本語化**:
  - `lib.rs` や `main.rs` 内の `expect` エラーメッセージ、`tauri.js` 内のデバッグログメッセージなどを日本語に翻訳・統一。

### Fixed
- **Viteビルド時の動的インポート警告の解消**:
  - `HolidaysManager.jsx` と `holidays.js` において、`@tauri-apps/api/core` や `reloadHolidays` が一部の関数内で動的インポート (`await import(...)`) されていたため、Viteビルド時にチャンク分割できないという警告が発生していた問題を、ファイル上部での静的インポート (`import`) に統一することで解消。

### Changed
- **バージョン管理の一元化とバンプスクリプトの修正**:
  - `src-tauri/tauri.conf.json` をアプリバージョンの「唯一の正のソース (SSOT)」とし、フロントエンド（`App.jsx`）でのバージョン表記は起動時に Tauri API を通じて動的に取得するように変更。
  - これに伴い、バージョンアップ時に書き換えるファイルを `tauri.conf.json` と `Cargo.toml` の2ファイルに限定。
  - 自動バージョンアップスクリプト (`scripts/bump-version.ps1`) を、上記2ファイルのみを確実に更新するシンプルな処理にリファクタリングし、置換エラーなどのバグを防止。
- **README ドキュメントのプレースホルダー画像をローカルスクリーンショットに置き換え**: ダミー画像のプレースホルダーを、ブラウザ上で実際に動作させたアプリ UI のキャプチャ画像 (`docs/assets/screenshot.png`) に置き換え、ドキュメントのビジュアルを最適化。
- **ソースコード内コメントの日本語化**:
  - `src-tauri/src/main.rs`、`ui/src/utils/holidays.js`、`ui/src/utils/tauri.js` に存在していた一部の英語コメントを、分かりやすい日本語コメントに翻訳・修正。
- **手動リリース運用への移行と自動バンプの廃止**:
  - `main` ブランチへのプッシュ時に自動でバージョンを上げてコミット・タグプッシュを行っていた `bump-version.yml` ワークフローを削除。
  - 今後はローカルで `scripts/bump-version.ps1` を実行してバージョンを更新し、Git タグ（`v*`）を作成・プッシュした時のみ自動リリースビルド（`release.yml`）が走るよう運用を変更（SnippetFlowと同様の方式）。

## [1.3.1] - 2026-07-06
### Added
- **自動リリース・バージョンバンプワークフローの追加**: `main` ブランチへのプッシュ時に自動的にパッチバージョンを上げてタグ付け・プッシュを行う `bump-version.yml` ワークフローを導入。
- **リリースビルド最適化設定の追加**: `src-tauri/Cargo.toml` に `[profile.release]` の最適化設定（LTO、シンボルストリップ等）を追加し、ビルドバイナリの軽量化を実現。

### Changed
- **共有ライブラリ `common_lib` 参照設定 of 変更**: `src-tauri/Cargo.toml` 内の `common_lib` の参照を Git 依存からローカルパス依存に戻し、CI/CD (`ci.yml`, `release.yml`) 側で `common_lib` を並行してチェックアウトしてビルドする方式へ移行。これに伴い、ローカルオーバーライド用の一時ファイル `src-tauri/.cargo/config.toml` を削除。

### Fixed
- **ダークモード時の祝日設定画面の配色修正**:
  - 定義数カード（「の日」等の統計ボックス）および祝日一覧のタイトルヘッダーで、Tailwindの無効なカラークラス `slate-850` が指定されていた箇所を `slate-800` に修正。これにより、ダークモード適用時にこれらの要素が白色（または明るい色）のままになる問題を解消。
  - 祝日リストアイテムのホバー背景クラスを `dark:hover:bg-slate-850/50` から `dark:hover:bg-slate-800/50` へ修正。
- **CI ワークフローのコンパイルエラーの修正**:
  - `ci.yml` において、Tauri のコンパイル時マクロ（`tauri::generate_context!`）が `frontendDist` (`ui/dist`) の存在を必要とするため、`cargo clippy` の実行前にフロントエンドのビルド（`npm run build`）を行うステップを追加。これにより、CI 上で発生していた `proc macro panicked` エラーを解消。

## [1.3.0] - 2026-07-03
### Added
- **祝日設定マネージャーへのビジュアル編集・保存機能の追加**: アプリ上の「祝日設定」画面で、直接固定祝日の「追加」や「削除」を行える編集フォームを追加。編集内容は Tauri コマンド経由で OS のユーザーローカルデータ領域（LocalAppData）へ安全に永続化保存され、カレンダー表示へ即時反映されるようにアップデート。
- **共有クレート `common_lib` の統合と「祝日設定マネージャー」機能の追加**: プロジェクト間共有クレートの `compute_diff` (LCS差分アルゴリズム) および `count_occurrences` を利用し、カレンダーアプリ内に外部祝日設定ファイルの整合性やカスタマイズ差分、統計情報を視覚的に確認・検証できる「祝日設定マネージャー」画面を追加。Tauri コマンド連携およびシリアライズ対応を含む。
- **GitHub Actions ビルドワークフローの更新**: 共有クレート `common_lib` の GitHub リポジトリ登録に伴い、ワークフロー内で自動チェックアウト・配置を行うステップを追加し、クラウド上でもコンパイルおよびリリースビルドが正常に通るように修正。
- **開発ガイドラインの更新**: プロジェクトルール定義ファイルである `.agents/AGENTS.md` に、`docs/DEVELOPMENT.md`（開発用ドキュメント）を自動更新の義務付け対象として明記。
- **システムトレイ（タスクトレイ）常駐機能の追加**: 表示/非表示、最前面切替、位置リセット、終了を右クリックから操作可能なシステムトレイメニューを Rust バックエンド側で実装。

### Fixed
- **画面全体のレイアウトとモーダルUIの最適化**:
  - ウィンドウ幅を `1100px` から `1180px`（WindowFrameは `1140px`）に拡張し、カレンダーヘッダーの折り返し不具合（年月の改行、ボタン名の2行化）を解消。ヘッダー要素に `whitespace-nowrap` および `flex-shrink-0` を追加。
  - 祝日設定マネージャー画面のサイズを高さ `460px`・幅最大 `5xl` に最適化し、外枠をはみ出して見切れる問題を解消。さらに左側サイドバーに `overflow-y-auto` スクロールを適用し、すべての統計データに正常にアクセス可能に修正。
- **ウィンドウクローズ時のパニック不具合の修正**: フロントエンドの `❌` ボタンや Esc キーでウィンドウを閉じた（破棄した）後にシステムトレイから再操作した際、Webview 喪失によって発生する `unwrap` パニック（`FailedToReceiveMessage`）を解消するため、ウィンドウクローズ要求を非表示（Hide）へフック・すり替える常駐化処理を導入。トレイイベント内の `unwrap` も安全なエラーハンドリングへ全面改修。
- **WebView2 終了時の警告エラーの解消**: システムトレイから終了する際、`app.exit(0)` による強制終了から、正規のウィンドウ破棄を伴うクローズフローへ移行しました。これに伴い通常のクローズ操作と明示的なアプリ終了を区別するための `QuittingState` 状態管理を導入し、WebView2 解除時の Win32 エラー警告（Error 1412）を完全に解消。
- **完全オフライン動作可能なローカルビルド環境の導入 (Vite + React)**: すべてのフロントエンド依存関係を Vite でローカルパッケージ化。CDN への接続を完全に排除し、PC が完全オフラインの状態でもウィジェットが正常動作する仕組みを構築。
- **外部祝日設定ファイル (`holidays.json`) の導入**: 日本の祝日定義を `ui/public/config/holidays.json` に外部化し、法改正時もコードを変更せずに JSON 設定 of 変更のみで対応できる仕組みを構築。
- **開発者向けドキュメント (`docs/DEVELOPMENT.md`) の新設**: Vite+React アーキテクチャ、モジュール分割、ビルド・起動手順、トレイ機能、外部祝日定義ルールを解説する技術ドキュメントを作成。
- **`README.md` / `README.ja.md` へのステータスバッジの追加**: ビルド状況、リリースバージョン、動作環境 (Rust 1.96.0, Node.js >=26.4.0, Tauri v2) を示すシールドバッジを上部に追加し、技術スタック表示の不整合を修正。
- **`.agents/AGENTS.md` 開発ガイドラインの更新**: ドキュメント自動更新ルールの中に、README 編集時にステータスバッジの保守管理を行う要件を明記。
- **インストーラーの日本語化対応 (Windows)**: NSIS インストーラーでの日本語・英語多言語対応（インストール時の言語選択画面表示機能付き）、および WiX (MSI) での日本語専用（ja-JP）と英語専用（en-US）パッケージ of 並行ビルド設定を導入。

### Changed
- **共有ライブラリの二重起動防止機能（Named Mutex）の組み込み (2026-07-10)**:
  - `common_lib::check_single_instance` の API 設計変更（Result を返す仕様）に合わせて、`clondar` 起動時に Named Mutex を用いた二重起動チェックを実装。
  - 既に別インスタンスが起動している場合は、エラーを出力して安全にプロセスを終了（`std::process::exit(0)`）する処理をメインプロセスの初期化フェーズへ統合。
- **GitHub Actions および Dependabot 連携の修正とCIの新規導入 (2026-07-06)**:
  - Dependabot で発生していた `common_lib` パス依存関係のエラー（`path_dependencies_not_reachable`）を解消するため、`Cargo.toml` の `common_lib` を Git 依存関係に変更。
  - ローカル開発での利便性を損なわないよう、`.cargo/config.toml` によるローカルパス（`../../common_lib`）へのオーバーライドを導入し、`.gitignore` に除外設定を追加。
  - リリースワークフロー（`release.yml`）内のアクションの非推奨バージョンを安定版（`checkout@v4`, `action-gh-release@v2`）に修正し、ジョブレベルの作業ディレクトリ指定（`clondar`）およびリリースアセットの出力先パス指定を正確に設定。
  - プッシュ・プルリクエスト時にコード品質を自動検証（`cargo fmt`, `cargo clippy`, `cargo test`）する CI ワークフロー（`ci.yml`）を新規導入。
- **フロントエンドのモジュール分割と JSX 移行**: UI コンポーネントを `Clock.jsx`, `Calendar.jsx`, `App.jsx`, `main.jsx` に機能別にクリーンに分割し、標準的な React/JSX 記法で記述。
- **ビルドコマンドの自動化**: `tauri.conf.json` での `beforeDevCommand`, `beforeBuildCommand` の設定を Vite 用に再適用し、Tauri 起動時に自動でコンパイルされるよう修正（Tauri CLI が `frontendDist` に基づき自動的に `ui/` ディレクトリを作業ディレクトリとして扱うため、標準的な `npm run dev` / `npm run build` のまま動作します）。
- **環境バージョンの最新整合**: Rust バージョン要件を `1.96.0` に、Tauri 依存関係の表記を実際のビルドバージョン（tauri `2.11.3`, tauri-build `2.6.3`）と整合。
- **カレンダー「今月」ボタンのアイコン化**: カレンダー表示の「今月」ボタンをテキストから「家（ホーム）」のアイコンボタンに変更し、UIデザインの統一性を向上。

### Fixed
- **`.gitignore` における `node_modules` 除外の修正**: 先頭スラッシュ（`/node_modules/`）が指定されていたためルート直下しか除外されず、`ui/node_modules/` が Git の追跡対象に入ってしまっていたバグを、スラッシュを削除して再帰的に除外されるよう修正。
- **VS Code 設定スキーマの警告修正およびバージョンバンプ漏れの解消**: `.vscode/settings.json` における Rust フォーマッタの警告（未ロード時に発生する `editor.defaultFormatter` の警告）を項目削除によって修正し、最新バージョン `1.3.0` へのバンプ漏れを解消。
- **CDN版 framer-motion (UMD) 読み込み時のエラー修正**: CDNから読み込まれる `framer-motion` (現 `Motion`) のグローバルオブジェクトの構造に対して、`motion.div` や `motion.AnimatePresence` を正しくバインドできずに画面全体やカレンダーがクラッシュ・非表示になっていたバグを修正。Proxy による動的フォールバックを構築。
- **htm テンプレート内の JSX スタイルコメントの削除**: htm テンプレートリテラル内に JSX 形式のコメント `{/* ... */}` が残っていたため、パースエラーが発生してカレンダーや設定コントローラーなどの後半要素がレンダリングされていなかったバグを修正。

## [1.2.3] - 2026-06-26
### Added
- **Dependabot 設定の追加**: `.github/dependabot.yml` を追加し、Cargo (Rust) および GitHub Actions の依存関係を自動追跡。
- **自動リリースワークフローの追加**: `.github/workflows/release.yml` を追加し、`v*` タグプッシュ時に Windows 向け Tauri アプリをビルドして GitHub Releases へ自動デプロイする仕組みを導入。
- **エディタ設定の統一**: `.editorconfig` および `.vscode/settings.json` を追加し、文字コード（BOMなし/あり UTF-8）、改行コード（LF/CRLF）、インデント（スペース2/4）などの設定を統一。

### Changed
- **プロジェクトテンプレートガイドの更新**: `docs/PROJECT_TEMPLATE_GUIDE.md` に新設したエディタ設定や GitHub Actions、Dependabot のテンプレートと解説を追記。
- **開発ガイドラインの更新**: `.agents/AGENTS.md` にエディタ設定の遵守や自動リリース・自動アップデートに関するルールを追記。

## [1.2.2] - 2026-06-24
### Added
- **バージョン一括更新スクリプトの追加**: `scripts/bump-version.ps1` を導入し、リリース時のバージョン更新作業を自動化。

### Changed
- **プロジェクト内バージョンの統一**: 混在していた `Cargo.toml` (`0.1.0`)、`tauri.conf.json` (`1.0.0`)、各種ドキュメントのバージョンを `1.2.2` (内部バージョン `1.2.2.0`) に統一。
- **プロジェクトフォルダ構成の整理**: `SPECIFICATION.md` と `TEST_REPORT.md` を新設した `docs/` フォルダへ移動し、ルートを整理。
- **ルールファイルの移動**: `AGENTS.md` をプロジェクトカスタムルールの正しい配置場所である `.agents/AGENTS.md` に移動し、ドキュメント移動に伴うパスの参照を更新。
- **`.gitignore` の整理と `Cargo.lock` の管理**: アプリケーションビルドの再現性向上のため `Cargo.lock` を Git 管理対象とし、`src-tauri/.gitignore` をルートの `.gitignore` にマージ・一本化。
- **バージョン表示の動的化**: フロントエンド内のバージョンハードコードを排除し、Tauri API から動的取得するように修正。これに伴いバージョン更新スクリマイズ。

### Fixed
- **Tauri v2 API 互換性の修正 (位置保存・復元)**:
  - `getTauriWindow` が Tauri v2 のグローバル API 構造（`window.__TAURI__.webviewWindow.getCurrentWebviewWindow`）に適合していなかったため、正しくウィンドウオブジェクトを取得できていなかった問題を修正。
  - ウィンドウ位置の設定 API を、Tauri v2 で廃止された `setOuterPosition` から `setPosition` に変更。
  - 終了時（❌ボタン、Escキー）に確実にウィンドウ位置が保存されるよう、終了処理実行の直前に明示的に `outerPosition` を取得して `localStorage` に書き込む処理を追加。

## [1.2.1] - 2026-06-21
### Added
- **マルチ言語README対応**: メインの `README.md` をグローバル利用を想定した英語（English）表記へ変更し、上部に日本語版へのダイレクトリンクを構成。日本語版は新設した `README.ja.md` へ完全分離・移行。
- **アプリケーションアイコン指定方法の明記**: ユーザーが独自のアイコンを指定する際の手順（npx tauri iconコマンドや手動配置の手順）をREADMEにドキュメント化。
- **セルフテストレポート & 構成図ドキュメントの新設**: 開発時のセルフテスト結果と、Obsidianで即座に表示可能なMermaid形式のシステム構成図を含む `TEST_REPORT.md` を書き下ろし。

## [1.2.0] - 2026-06-15
### Fixed
- **位置記憶バグの完全修正**: 起動時の自動中央配置 (`center: true`) と JS による位置復旧ステップのタイムラグ中、一時的な極小座標や初期中央座標を誤取得して `localStorage` を誤上書き破壊してしまうクリティカルな競合バグを完全に修正。
- **位置復帰ガードの実装**: 設定のロードと位置復旧プロセス中（起動から1秒間）、手動移動監視のリスナーと 5 秒ポーリングの `localStorage` 保存処理を一時遮断（`isRestoringRef` によるガード）する安全な状態制御を開発。
- **DPIズレの終息**: スケール倍率（125%や150%）に依存する論理座標（Logical）ではなく、Tauri が出力する物理絶対座標（`Physical`）を用いて位置 get/set を一貫させることで、DPI環境での起動時ズレを恒久対策。
- **セキュリティ特権の設定**: 座標情報の取得とプログラムからのウィンドウ座標再配置を実現するため、`capabilities/default.json` へ `allow-outer-position` / `allow-set-outer-position` / `allow-set-position` の権限を拡張追加。

## [1.1.0] - 2026-04-16
### Added
- **Tauri v2 移行**: アプリケーションを Tauri v2 ベースのデスクトップウィジェットへ刷新。
- **透過ウィンドウ**: 背景透過、枠なし（Borderless）、影なし（Shadowless）を実装。
- **権限管理**: `capabilities/default.json` を導入し、ドラッグや終了のセキュリティ権限を適切に設定。
- **デバッグ機能**: 開発時のファイル同期確認用マーカー（後に削除済み）。

### Fixed
- **影の完全除去**: Windows OS 標準の影が透過背景に残る問題を Rust 側の `set_shadow(false)` で解決。
- **ドラッグ操作の安定化**: 透明部分でマウスイベントが透過する問題を `pointer-events: auto` で解決。
- **終了ロジック**: `Esc` キーおよび `❌` ボタンによる終了が Tauri v2 API で確実に動作するよう修正。
- **レスポンシブの固定**: デスクトップウィジェットとしての安定性を優先し、モバイル向けレスポンシブクラスを整理。

### Changed
- **デザイン刷新**: `WindowFrame` から物理的な枠線と影を削除し、よりミニマルな外観へ。
- **フォント変更**: デジタル時計のフォントをより力強い `Impact` 系へ変更。

## [1.0.0] - 2026-04-11
### Added
- 初回リリース（Web/Standalone HTML版）。
- デジタル/アナログ時計、日本祝日対応カレンダー、年間表示機能を搭載。
- ダークモード、グラスモーフィズム対応。
