//! # 自動更新モジュール (`updater.rs`)
//!
//! `common_lib::auto_update::egui_ui::EguiAutoUpdater` へ Clondar Pro 固有の設定と
//! テーマパレットを接続する薄いアダプタモジュールです。

use crate::config;
use crate::theme::Palette;
pub use common_lib::auto_update::egui_ui::TitlebarUpdateAction;
use common_lib::auto_update::egui_ui::{EguiAutoUpdater, UpdateBadgeColors};
use common_lib::auto_update::{default_platform_asset_filter, UpdateConfig};
use eframe::egui;

const REPO_OWNER: &str = "tkshnkgwr";
const REPO_NAME: &str = "clondar";
const TARGET_BIN_NAME: &str = "Clondar.exe";

/// Clondar Pro 用の自動更新コントローラ。
pub struct AppUpdater {
    inner: EguiAutoUpdater,
}

impl AppUpdater {
    /// Clondar Pro 標準設定で自動更新コントローラを初期化します。
    pub fn new() -> Self {
        let app_dir = config::get_app_data_dir();
        let log_path = app_dir.as_ref().map(|d| d.join("update.log"));

        let mut cfg = UpdateConfig::new(
            REPO_OWNER,
            REPO_NAME,
            env!("CARGO_PKG_VERSION"),
            TARGET_BIN_NAME,
        )
        .with_asset_filter(default_platform_asset_filter())
        .with_cache_ttl_secs(3600)
        .with_require_checksum(true);

        if let Some(ref dir) = app_dir {
            cfg = cfg.with_cache_dir(dir.clone());
        }
        if let Some(ref path) = log_path {
            cfg = cfg.with_log_path(path.clone());
        }

        Self {
            inner: EguiAutoUpdater::new(cfg),
        }
    }

    /// 起動時に前回アップデートで残った `.old` バイナリをバックグラウンドで清掃します。
    pub fn cleanup_old_binaries_on_startup(&self) {
        self.inner.cleanup_old_binaries_on_startup();
    }

    /// バックグラウンドスレッドで GitHub Releases の最新バージョンを確認します。
    pub fn check_in_background(&self, ctx: egui::Context, manual: bool) {
        self.inner.check_in_background(ctx, manual);
    }

    /// タイトルバーに更新状態に応じたピル型ボタンを描画します。
    pub fn render_titlebar_badge(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        pal: &Palette,
    ) -> TitlebarUpdateAction {
        let colors = UpdateBadgeColors {
            accent: pal.accent,
            pill_bg: pal.pill_bg,
            border: pal.border,
            text_muted: pal.text_muted,
        };
        self.inner.render_titlebar_badge(ui, ctx, colors)
    }
}
