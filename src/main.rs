#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! # Clondar Pro メイン実行モジュール (main.rs)
//!
//! `egui` + `glow`（OpenGL）による純粋な Rust ネイティブ描画で、
//! 枠なし・影なし・背景透過・最前面固定・システムトレイ常駐を実現するデスクトップウィジェットです。

mod calendar_pane;
mod clock_pane;
mod config;
mod font;
mod help_modal;
mod holidays_manager;
mod icons;
mod theme;
mod tray;
mod updater;
mod yearly_view;

use calendar_pane::{build_calendar_grid, render_calendar_pane, CalendarCell, CalendarPaneAction};
use chrono::{Datelike, Local, Timelike};
use clock_pane::{pill_tab_button, render_analog_clock, render_digital_clock, toggle_chip_button};
use common_lib::calendar::jp_holidays as holidays;
use config::{AppStateConfig, ClockType};
use eframe::egui;
use holidays_manager::HolidaysManagerState;
use std::collections::HashMap;
use std::ffi::OsString;
use std::time::Duration;
use theme::Palette;
use tray::{install_tray_wakeup_hook, TrayCommand, TrayService};
use updater::{AppUpdater, TitlebarUpdateAction};
use yearly_view::YearlyViewState;

const WINDOW_WIDTH: f32 = 1100.0;
const WINDOW_HEIGHT: f32 = 540.0;
const APP_MUTEX_NAME: &str = "com.clondar.pro.mutex";
const RESTARTED_ARG: &str = "--restarted";

/// Clondar Pro アプリケーション本体。
struct ClondarApp {
    state: AppStateConfig,
    holiday_config: holidays::HolidayConfig,
    holidays_cache: HashMap<u32, HashMap<String, String>>,
    display_year: i32,
    display_month: u32,
    cached_grid_ym: (i32, u32),
    cached_grid: Vec<CalendarCell>,
    is_visible: bool,
    is_quitting: bool,
    tray_service: Option<TrayService>,
    single_instance_guard: Option<common_lib::desktop::SingleInstanceGuard>,
    updater: AppUpdater,
    show_help: bool,
    yearly_modal: Option<YearlyViewState>,
    holidays_modal: Option<HolidaysManagerState>,
}

impl ClondarApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        single_instance_guard: common_lib::desktop::SingleInstanceGuard,
    ) -> Self {
        font::setup_fonts(&cc.egui_ctx);
        install_tray_wakeup_hook(cc.egui_ctx.clone());

        let state = AppStateConfig::load_or_default();
        let json_text = config::load_holidays_json_text();
        let holiday_config = holidays::validate_and_parse_config(&json_text).unwrap_or_else(|_| {
            holidays::validate_and_parse_config(config::DEFAULT_HOLIDAYS_JSON)
                .expect("内蔵デフォルト祝日JSONのパースに失敗")
        });

        // 初期位置およびピン留め状態を反映（マルチモニター切断時の画面外ロスト防止ガード付き）
        cc.egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::WindowLevel(if state.is_pinned {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
        let mut state = state;
        if let Some(saved_pos) = state.window_pos {
            let screen = common_lib::desktop::window_state::get_current_screen_bounds();
            if let Some([x, y]) = validate_saved_window_pos(saved_pos, screen) {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
            } else {
                // 画面外座標は破棄し、起動時の中央配置（centered: true）へ安全にフォールバック
                state.window_pos = None;
                state.save();
            }
        }

        let now = Local::now();
        let display_year = now.year();
        let display_month = now.month();
        let cached_grid = build_calendar_grid(display_year, display_month);

        let updater = AppUpdater::new();
        updater.cleanup_old_binaries_on_startup();
        updater.check_in_background(cc.egui_ctx.clone(), false);

        let mut app = Self {
            state,
            holiday_config,
            holidays_cache: HashMap::new(),
            display_year,
            display_month,
            cached_grid_ym: (display_year, display_month),
            cached_grid,
            is_visible: true,
            is_quitting: false,
            tray_service: TrayService::new().ok(),
            single_instance_guard: Some(single_instance_guard),
            updater,
            show_help: false,
            yearly_modal: None,
            holidays_modal: None,
        };
        app.ensure_holidays_loaded(display_year as u32);
        app
    }

    /// 置換済みの新バージョンバイナリで即時再起動します。
    fn restart_for_update(&mut self) {
        self.state.save();
        // 二重起動防止ロックとトレイアイコンを先に解放してから新プロセスを起動する
        let _ = self.single_instance_guard.take();
        let _ = self.tray_service.take();
        let args = [OsString::from(RESTARTED_ARG)];
        if common_lib::auto_update::spawn_new_process_with_args(&args).is_ok() {
            std::process::exit(0);
        }
    }

    fn ensure_holidays_loaded(&mut self, year: u32) -> &HashMap<String, String> {
        self.holidays_cache
            .entry(year)
            .or_insert_with(|| holidays::calculate_holidays(year, &self.holiday_config))
    }

    fn update_grid_if_needed(&mut self) {
        if self.cached_grid_ym != (self.display_year, self.display_month) {
            self.cached_grid = build_calendar_grid(self.display_year, self.display_month);
            self.cached_grid_ym = (self.display_year, self.display_month);
        }
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if self.tray_service.is_none() {
            // トレイアイコン初期化失敗時は非表示にすると復帰不能になるため安全に終了する
            self.is_quitting = true;
            self.state.save();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.is_visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn show_from_tray(&mut self, ctx: &egui::Context) {
        self.is_visible = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn apply_pinned(&mut self, ctx: &egui::Context, pinned: bool) {
        self.state.is_pinned = pinned;
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if pinned {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        }));
        self.state.save();
    }

    fn poll_tray(&mut self, ctx: &egui::Context) {
        let mut commands = Vec::new();
        if let Some(tray) = &self.tray_service {
            while let Some(cmd) = tray.poll_command() {
                commands.push(cmd);
            }
        }

        for cmd in commands {
            match cmd {
                TrayCommand::ToggleVisibility => {
                    if self.is_visible {
                        self.hide_to_tray(ctx);
                    } else {
                        self.show_from_tray(ctx);
                    }
                }
                TrayCommand::ToggleAlwaysOnTop => {
                    let next = !self.state.is_pinned;
                    self.apply_pinned(ctx, next);
                }
                TrayCommand::ResetPosition => {
                    if let Some(monitor_size) = ctx.input(|i| i.viewport().monitor_size) {
                        let x = ((monitor_size.x - WINDOW_WIDTH) * 0.5).max(0.0);
                        let y = ((monitor_size.y - WINDOW_HEIGHT) * 0.5).max(0.0);
                        self.state.window_pos = Some([x, y]);
                        self.state.save();
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                            x, y,
                        )));
                    }
                    if !self.is_visible {
                        self.show_from_tray(ctx);
                    }
                }
                TrayCommand::CheckForUpdates => {
                    if !self.is_visible {
                        self.show_from_tray(ctx);
                    }
                    self.updater.check_in_background(ctx.clone(), true);
                }
                TrayCommand::Quit => {
                    self.is_quitting = true;
                    self.state.save();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn sync_window_position(&mut self, ctx: &egui::Context) {
        if let Some(outer_rect) = ctx.input(|i| i.viewport().outer_rect) {
            if !outer_rect.min.x.is_finite() || !outer_rect.min.y.is_finite() {
                return;
            }
            let new_pos = [outer_rect.min.x, outer_rect.min.y];
            let changed = match self.state.window_pos {
                Some([px, py]) => (px - new_pos[0]).abs() > 0.5 || (py - new_pos[1]).abs() > 0.5,
                None => true,
            };
            if changed {
                self.state.window_pos = Some(new_pos);
                self.state.save();
            }
        }
    }

    fn render_header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let header_frame = egui::Frame::new()
            .fill(pal.header_bg)
            .inner_margin(egui::Margin::symmetric(16, 8));

        header_frame.show(ui, |ui| {
            let row_w = ui.available_width();
            ui.allocate_ui_with_layout(
                egui::vec2(row_w, 26.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    // 左側タイトル
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 5.0, pal.accent);

                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("CLONDAR PRO")
                            .size(12.5)
                            .color(pal.text_muted),
                    );
                    ui.label(
                        egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .color(pal.text_muted),
                    );

                    // 右端コントロールボタン（絵文字なし・すべてベクター線画アイコン）
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close_resp = icons::icon_button(
                            ui,
                            egui::vec2(26.0, 24.0),
                            pal.danger_hover,
                            |p, r, hovered| {
                                let color = if hovered {
                                    egui::Color32::WHITE
                                } else {
                                    pal.text_muted
                                };
                                icons::draw_close_icon(p, r, color);
                            },
                        );
                        if close_resp.on_hover_text("トレイへ格納").clicked() {
                            self.hide_to_tray(ctx);
                        }

                        ui.add_space(4.0);
                        // 区切り線
                        let (sep_rect, _) =
                            ui.allocate_exact_size(egui::vec2(1.0, 14.0), egui::Sense::hover());
                        ui.painter().line_segment(
                            [
                                egui::pos2(sep_rect.center().x, sep_rect.min.y),
                                egui::pos2(sep_rect.center().x, sep_rect.max.y),
                            ],
                            egui::Stroke::new(1.0, pal.border),
                        );
                        ui.add_space(4.0);

                        let trans_color = if self.state.is_transparent {
                            pal.accent
                        } else {
                            pal.text_muted
                        };
                        let trans_resp = icons::icon_button(
                            ui,
                            egui::vec2(26.0, 24.0),
                            pal.hover_cell,
                            |p, r, _| icons::draw_sun_icon(p, r, trans_color),
                        );
                        if trans_resp.on_hover_text("背景透過").clicked() {
                            self.state.is_transparent = !self.state.is_transparent;
                            self.state.save();
                        }

                        ui.add_space(4.0);
                        let pin_color = if self.state.is_pinned {
                            pal.accent
                        } else {
                            pal.text_muted
                        };
                        let pinned = self.state.is_pinned;
                        let pin_resp = icons::icon_button(
                            ui,
                            egui::vec2(26.0, 24.0),
                            pal.hover_cell,
                            |p, r, _| icons::draw_pin_icon(p, r, pin_color, pinned),
                        );
                        if pin_resp.on_hover_text("最前面表示").clicked() {
                            self.apply_pinned(ctx, !pinned);
                        }

                        ui.add_space(4.0);
                        let help_resp = icons::icon_button(
                            ui,
                            egui::vec2(26.0, 24.0),
                            pal.hover_cell,
                            |p, r, hovered| {
                                let color = if hovered { pal.accent } else { pal.text_muted };
                                icons::draw_help_icon(p, r, color);
                            },
                        );
                        if help_resp.on_hover_text("ヘルプ・アプリ情報").clicked() {
                            self.show_help = true;
                        }

                        ui.add_space(6.0);
                        if self.updater.render_titlebar_badge(ui, ctx, pal)
                            == TitlebarUpdateAction::RestartRequested
                        {
                            self.restart_for_update();
                        }

                        // 残り余白をヘッダードラッグ領域にする
                        let drag_space = ui.available_size();
                        if drag_space.x > 8.0 {
                            let resp = ui.allocate_response(
                                egui::vec2(drag_space.x, 24.0),
                                egui::Sense::drag(),
                            );
                            if resp.drag_started() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }
                        }
                    });
                },
            );
        });

        // 下端 1px 区切り線
        let sep_rect = ui.available_rect_before_wrap();
        ui.painter().line_segment(
            [
                egui::pos2(sep_rect.min.x, sep_rect.min.y),
                egui::pos2(sep_rect.max.x, sep_rect.min.y),
            ],
            egui::Stroke::new(1.0, pal.border),
        );
    }

    fn render_clock_pane(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);

            // DIGITAL / ANALOG 切替ピル（左右中央配置＆余白なしピッタリ幅）
            let pill_inner_w = 88.0 * 2.0 + 4.0;
            let pill_outer_w = pill_inner_w + 8.0;
            let left_pad = ((ui.available_width() - pill_outer_w) * 0.5).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(left_pad);
                ui.allocate_ui_with_layout(
                    egui::vec2(pill_outer_w, 36.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        egui::Frame::new()
                            .fill(pal.pill_bg)
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::same(4))
                            .show(ui, |ui| {
                                ui.set_min_width(pill_inner_w);
                                ui.set_max_width(pill_inner_w);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    let dig_active = self.state.clock_type == ClockType::Digital;
                                    if pill_tab_button(ui, "DIGITAL", dig_active, pal).clicked() {
                                        self.state.clock_type = ClockType::Digital;
                                        self.state.save();
                                    }
                                    if pill_tab_button(ui, "ANALOG", !dig_active, pal).clicked() {
                                        self.state.clock_type = ClockType::Analog;
                                        self.state.save();
                                    }
                                });
                            });
                    },
                );
            });

            ui.add_space(10.0);

            // メイン時計エリア（Digital / Analog 切替時に下部ボタンが動かないよう最小高さを強制固定）
            const CLOCK_AREA_HEIGHT: f32 = 312.0;
            let now = Local::now();
            ui.allocate_ui_with_layout(
                egui::vec2(450.0, CLOCK_AREA_HEIGHT),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.set_min_size(egui::vec2(450.0, CLOCK_AREA_HEIGHT));
                    ui.set_max_size(egui::vec2(450.0, CLOCK_AREA_HEIGHT));
                    match self.state.clock_type {
                        ClockType::Digital => {
                            ui.add_space(74.0);
                            render_digital_clock(
                                ui,
                                &now,
                                self.state.is_24_hour,
                                self.state.show_seconds,
                                self.state.is_dark_mode,
                                pal,
                            );
                        }
                        ClockType::Analog => {
                            ui.add_space(6.0);
                            render_analog_clock(
                                ui,
                                &now,
                                self.state.show_seconds,
                                self.state.is_dark_mode,
                                pal,
                            );
                        }
                    }
                },
            );

            ui.add_space(14.0);

            // 下部コントロールボタン群（文字サイズ 12.5px、線画テーマアイコン、固定幅で位置ブレ防止）
            ui.horizontal(|ui| {
                let total_w = 210.0;
                let offset = ((ui.available_width() - total_w) * 0.5).max(0.0);
                ui.add_space(offset);

                let is_digital = self.state.clock_type == ClockType::Digital;
                let btn_24h = toggle_chip_button(
                    ui,
                    if self.state.is_24_hour { "24H" } else { "12H" },
                    self.state.is_24_hour && is_digital,
                    is_digital,
                    64.0,
                    pal,
                )
                .on_disabled_hover_text("アナログ表示中は 12H/24H を切り替えられません");
                if btn_24h.clicked() {
                    self.state.is_24_hour = !self.state.is_24_hour;
                    self.state.save();
                }

                ui.add_space(8.0);
                let sec_label = if self.state.show_seconds {
                    "秒表示: ON"
                } else {
                    "秒表示: OFF"
                };
                if toggle_chip_button(ui, sec_label, self.state.show_seconds, true, 96.0, pal)
                    .clicked()
                {
                    self.state.show_seconds = !self.state.show_seconds;
                    self.state.save();
                }

                ui.add_space(8.0);
                // テーマ切替（絵文字廃止・ベクター太陽/月アイコン）
                let (theme_rect, theme_resp) =
                    ui.allocate_exact_size(egui::vec2(34.0, 28.0), egui::Sense::click());
                let bg = if theme_resp.hovered() {
                    pal.hover_cell
                } else {
                    pal.pill_bg
                };
                ui.painter()
                    .rect_filled(theme_rect, egui::CornerRadius::same(8), bg);
                if self.state.is_dark_mode {
                    icons::draw_sun_icon(ui.painter(), theme_rect, pal.text_secondary);
                } else {
                    icons::draw_moon_icon(ui.painter(), theme_rect, pal.text_secondary, bg);
                }
                if theme_resp
                    .on_hover_text(if self.state.is_dark_mode {
                        "ライトモードへ切替"
                    } else {
                        "ダークモードへ切替"
                    })
                    .clicked()
                {
                    self.state.is_dark_mode = !self.state.is_dark_mode;
                    self.state.save();
                }
            });
        });
    }

    fn render_calendar_pane(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        self.update_grid_if_needed();
        match render_calendar_pane(
            ui,
            &mut self.display_year,
            &mut self.display_month,
            &self.cached_grid,
            &self.holiday_config,
            &mut self.holidays_cache,
            pal,
        ) {
            CalendarPaneAction::None => {}
            CalendarPaneAction::OpenYearlyModal => {
                self.yearly_modal = Some(YearlyViewState::new(self.display_year));
            }
            CalendarPaneAction::OpenHolidaysModal => {
                self.holidays_modal = Some(HolidaysManagerState::load());
            }
        }
    }

    fn render_modals(&mut self, ctx: &egui::Context, pal: &Palette) {
        if self.show_help && help_modal::render_help_modal(ctx, pal) {
            self.show_help = false;
        }

        if let Some(mut yearly) = self.yearly_modal.take() {
            let close = yearly_view::render_yearly_view(
                ctx,
                &mut yearly,
                &self.holiday_config,
                &mut self.holidays_cache,
                pal,
            );
            if !close {
                self.yearly_modal = Some(yearly);
            }
        }

        if let Some(mut mgr) = self.holidays_modal.take() {
            let (close, updated_cfg) =
                holidays_manager::render_holidays_manager(ctx, &mut mgr, pal);
            if let Some(cfg) = updated_cfg {
                self.holiday_config = cfg;
                self.holidays_cache.clear();
            }
            if !close {
                self.holidays_modal = Some(mgr);
            }
        }
    }
}

impl eframe::App for ClondarApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.state.save();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.is_quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }

        self.poll_tray(ctx);

        if self.is_visible && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_help {
                self.show_help = false;
            } else if self.yearly_modal.is_some() {
                self.yearly_modal = None;
            } else if self.holidays_modal.is_some() {
                self.holidays_modal = None;
            } else {
                self.hide_to_tray(ctx);
            }
        }

        if self.is_visible {
            self.sync_window_position(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.is_visible {
            return;
        }

        let ctx = ui.ctx().clone();

        // 表示モードに応じた省電力リペイント予約（秒・分境界に合わせて不要な再描画を排除）
        let now_for_repaint = Local::now();
        let ms_in_sec = u64::from(now_for_repaint.nanosecond() / 1_000_000);
        let repaint_interval = match (self.state.clock_type, self.state.show_seconds) {
            (ClockType::Analog, true) => Duration::from_millis(100),
            (ClockType::Analog, false) => {
                let sec_mod = u64::from(now_for_repaint.second() % 10);
                let remaining = ((10 - sec_mod) * 1000).saturating_sub(ms_in_sec) + 20;
                Duration::from_millis(remaining)
            }
            (ClockType::Digital, true) => {
                Duration::from_millis(1000u64.saturating_sub(ms_in_sec) + 15)
            }
            (ClockType::Digital, false) => {
                let sec = u64::from(now_for_repaint.second());
                let remaining = ((60 - sec) * 1000).saturating_sub(ms_in_sec) + 20;
                Duration::from_millis(remaining)
            }
        };
        ctx.request_repaint_after(repaint_interval);

        let pal = Palette::resolve(self.state.is_dark_mode, self.state.is_transparent);
        let root_frame = egui::Frame::new()
            .fill(pal.window_bg)
            .stroke(egui::Stroke::new(1.0, pal.border))
            .corner_radius(egui::CornerRadius::same(16));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                root_frame.show(ui, |ui| {
                    ui.style_mut().interaction.selectable_labels = false;
                    ui.set_min_size(egui::vec2(WINDOW_WIDTH - 2.0, WINDOW_HEIGHT - 2.0));

                    self.render_header(ui, &ctx, &pal);

                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            // 余白クリックでもウィンドウをドラッグ移動できるよう背景センサーを配置
                            let full_rect = ui.available_rect_before_wrap();
                            let bg_resp = ui.interact(
                                full_rect,
                                ui.scope_id().with("bg_drag_sensor"),
                                egui::Sense::drag(),
                            );
                            if bg_resp.drag_started() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }

                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(450.0, ui.available_height()),
                                    egui::Layout::top_down(egui::Align::Center),
                                    |ui| {
                                        self.render_clock_pane(ui, &pal);
                                    },
                                );

                                // 縦区切り線
                                let (div_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(20.0, ui.available_height()),
                                    egui::Sense::hover(),
                                );
                                ui.painter().line_segment(
                                    [
                                        egui::pos2(div_rect.center().x, div_rect.min.y),
                                        egui::pos2(div_rect.center().x, div_rect.max.y),
                                    ],
                                    egui::Stroke::new(1.0, pal.border),
                                );

                                ui.allocate_ui_with_layout(
                                    egui::vec2(ui.available_width(), ui.available_height()),
                                    egui::Layout::top_down(egui::Align::LEFT),
                                    |ui| {
                                        self.render_calendar_pane(ui, &pal);
                                    },
                                );
                            });
                        });
                });
            });

        self.render_modals(&ctx, &pal);
    }
}

fn acquire_instance_guard() -> Option<common_lib::desktop::SingleInstanceGuard> {
    let is_restarted = std::env::args().any(|a| a == RESTARTED_ARG);
    let max_attempts = if is_restarted { 30 } else { 1 };
    common_lib::desktop::acquire_single_instance_with_retry(
        APP_MUTEX_NAME,
        max_attempts,
        Duration::from_millis(100),
    )
}

/// 保存済みウィンドウ座標が現在の仮想画面領域内に十分収まっているか検証します。
///
/// マルチモニター切断等で画面外に出てしまった場合は `None` を返し、
/// 中央配置フォールバックを促します。
fn validate_saved_window_pos(
    pos: [f32; 2],
    screen: common_lib::desktop::window_state::RectBounds,
) -> Option<[f32; 2]> {
    if !pos[0].is_finite() || !pos[1].is_finite() {
        return None;
    }
    let constraints = common_lib::desktop::window_state::WindowConstraints {
        min_width: WINDOW_WIDTH,
        min_height: WINDOW_HEIGHT,
        default_width: WINDOW_WIDTH,
        default_height: WINDOW_HEIGHT,
        min_visible_ratio: common_lib::desktop::window_state::DEFAULT_MIN_VISIBLE_RATIO,
    };
    let mut win_state = common_lib::desktop::window_state::WindowState::with_pos_constrained(
        pos[0],
        pos[1],
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        false,
        &constraints,
    );
    win_state.apply_safety_guard(screen, &constraints);
    if win_state.custom_position {
        Some([win_state.x, win_state.y])
    } else {
        None
    }
}

fn main() -> eframe::Result<()> {
    let crash_log_dir = config::get_app_data_dir()
        .map(|d| d.join("logs"))
        .unwrap_or_else(|| std::env::temp_dir().join("clondar_logs"));
    let panic_cfg = common_lib::diagnostics::PanicLogConfig::new(
        "Clondar Pro",
        env!("CARGO_PKG_VERSION"),
        crash_log_dir,
    )
    .with_frontend("GUI");
    common_lib::diagnostics::install_panic_hook(panic_cfg.clone());

    let single_instance_guard = match acquire_instance_guard() {
        Some(guard) => guard,
        None => return Ok(()),
    };

    let viewport = egui::ViewportBuilder::default()
        .with_title("Clondar Pro")
        .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_has_shadow(false)
        .with_taskbar(false)
        .with_always_on_top();

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    let mut guard_slot = Some(single_instance_guard);
    let result = eframe::run_native(
        "Clondar Pro",
        options,
        Box::new(move |cc| {
            let guard = guard_slot
                .take()
                .expect("SingleInstanceGuard は初回起動時に1度だけ渡されます");
            Ok(Box::new(ClondarApp::new(cc, guard)))
        }),
    );
    if let Err(ref err) = result {
        let _ = common_lib::diagnostics::record_fatal_error(
            &panic_cfg,
            &format!("eframe::run_native failed: {err}"),
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_saved_window_pos_safety_guard() {
        let screen = common_lib::desktop::window_state::RectBounds::new(0.0, 0.0, 1920.0, 1080.0);
        // 画面内座標はそのまま許可される
        assert_eq!(
            validate_saved_window_pos([120.0, 80.0], screen),
            Some([120.0, 80.0])
        );
        // 外部モニター切断後の完全な画面外座標は None（中央フォールバック）になる
        assert_eq!(validate_saved_window_pos([2500.0, 100.0], screen), None);
        // 非有限値（NaN）は安全に弾かれる
        assert_eq!(validate_saved_window_pos([f32::NAN, 100.0], screen), None);
    }

    #[test]
    fn test_shared_holidays_engine_works() {
        let cfg = holidays::validate_and_parse_config(config::DEFAULT_HOLIDAYS_JSON).unwrap();
        let h2026 = holidays::calculate_holidays(2026, &cfg);
        assert_eq!(h2026.get("2026-01-01").map(String::as_str), Some("元日"));
        assert_eq!(
            h2026.get("2026-05-06").map(String::as_str),
            Some("振替休日")
        );
    }
}
