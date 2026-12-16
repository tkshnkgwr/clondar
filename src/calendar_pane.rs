//! # カレンダーペインモジュール (`calendar_pane.rs`)
//!
//! 常に 6週間 (42日間) を表示する月間カレンダーグリッドの構築と描画、
//! 月ナビゲーション、および年跨ぎセルを含む日本の祝日表示を担当します。

use crate::icons;
use crate::theme::Palette;
use chrono::{Datelike, Local, NaiveDate};
use common_lib::calendar::jp_holidays::{self as holidays, HolidayConfig};
use eframe::egui;
use std::collections::HashMap;

/// カレンダー曜日ヘッダ表記（日曜始まり）。
pub const WEEKDAYS: [&str; 7] = ["日", "月", "火", "水", "木", "金", "土"];

/// カレンダー表示・計算でサポートする最小西暦年。
pub const MIN_SUPPORTED_YEAR: i32 = 1900;

/// カレンダー表示・計算でサポートする最大西暦年。
pub const MAX_SUPPORTED_YEAR: i32 = 9999;

/// 指定年をサポート範囲（[`MIN_SUPPORTED_YEAR`]..=[`MAX_SUPPORTED_YEAR`]）へ丸めます。
#[inline]
pub fn clamp_year(year: i32) -> i32 {
    year.clamp(MIN_SUPPORTED_YEAR, MAX_SUPPORTED_YEAR)
}

/// カレンダー1マス分の事前計算データ。
#[derive(Debug, Clone)]
pub struct CalendarCell {
    /// 西暦年（年跨ぎセルの祝日参照に使用）
    pub year: i32,
    /// `YYYY-MM-DD` 形式の日付文字列
    pub date_str: String,
    /// 日 (1〜31)
    pub day: u32,
    /// 曜日インデックス（0: 日〜6: 土）
    pub weekday_idx: usize,
    /// 表示中の当月に属するセルかどうか
    pub is_current_month: bool,
}

/// カレンダーペイン内のボタン操作からアプリ本体へ返されるアクション。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarPaneAction {
    /// 追加アクションなし
    None,
    /// 年間カレンダーモーダルを開く
    OpenYearlyModal,
    /// 祝日設定マネージャーモーダルを開く
    OpenHolidaysModal,
}

/// 指定年月の 6週間 (42日間) カレンダーグリッド配列を構築します。
pub fn build_calendar_grid(year: i32, month: u32) -> Vec<CalendarCell> {
    let safe_year = clamp_year(year);
    let safe_month = month.clamp(1, 12);
    let first_day = NaiveDate::from_ymd_opt(safe_year, safe_month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN));
    let start_offset = first_day.weekday().num_days_from_sunday() as i64;
    let start_date = first_day - chrono::Duration::days(start_offset);

    let mut cells = Vec::with_capacity(42);
    for i in 0..42 {
        let d = start_date + chrono::Duration::days(i);
        cells.push(CalendarCell {
            year: d.year(),
            date_str: format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()),
            day: d.day(),
            weekday_idx: d.weekday().num_days_from_sunday() as usize,
            is_current_month: d.year() == safe_year && d.month() == safe_month,
        });
    }
    cells
}

/// 指定した年の祝日マップをキャッシュ経由で取得します（1948年未満は空マップ）。
fn ensure_holidays_for_year<'a>(
    year: i32,
    holiday_config: &HolidayConfig,
    holidays_cache: &'a mut HashMap<u32, HashMap<String, String>>,
) -> Option<&'a HashMap<String, String>> {
    if year < 1948 {
        return None;
    }
    let y = year as u32;
    Some(
        holidays_cache
            .entry(y)
            .or_insert_with(|| holidays::calculate_holidays(y, holiday_config)),
    )
}

/// カレンダーペイン全体（月ナビ・曜日ヘッダ・42セルグリッド）を描画します。
pub fn render_calendar_pane(
    ui: &mut egui::Ui,
    display_year: &mut i32,
    display_month: &mut u32,
    cached_grid: &[CalendarCell],
    holiday_config: &HolidayConfig,
    holidays_cache: &mut HashMap<u32, HashMap<String, String>>,
    pal: &Palette,
) -> CalendarPaneAction {
    // グリッドに含まれるすべての年（年跨ぎの12月/1月を含む）の祝日キャッシュを事前充填
    let mut visible_years: Vec<i32> = cached_grid.iter().map(|c| c.year).collect();
    visible_years.sort_unstable();
    visible_years.dedup();
    for y in visible_years {
        let _ = ensure_holidays_for_year(y, holiday_config, holidays_cache);
    }

    let today = Local::now();
    let today_str = format!(
        "{:04}-{:02}-{:02}",
        today.year(),
        today.month(),
        today.day()
    );

    let mut action = CalendarPaneAction::None;

    ui.label(
        egui::RichText::new("CALENDAR")
            .size(12.0)
            .color(pal.text_muted),
    );
    ui.add_space(6.0);

    egui::Frame::new()
        .fill(pal.card_bg)
        .stroke(egui::Stroke::new(1.0, pal.border))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            action = render_month_header(ui, display_year, display_month, pal);

            ui.add_space(12.0);

            let avail_w = ui.available_width();
            let col_w = (avail_w - 6.0 * 4.0) / 7.0;

            render_weekday_header(ui, col_w, pal);
            ui.add_space(4.0);
            render_calendar_grid(ui, col_w, cached_grid, &today_str, holidays_cache, pal);
        });

    action
}

fn render_month_header(
    ui: &mut egui::Ui,
    display_year: &mut i32,
    display_month: &mut u32,
    pal: &Palette,
) -> CalendarPaneAction {
    let mut action = CalendarPaneAction::None;

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{}年 {}月", *display_year, *display_month))
                .size(22.0)
                .color(pal.text_primary),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let next_resp =
                icons::icon_button(ui, egui::vec2(28.0, 26.0), pal.pill_bg, |p, r, _| {
                    icons::draw_chevron_icon(p, r, pal.text_secondary, true)
                });
            if next_resp.clicked() {
                if *display_month == 12 {
                    if *display_year < MAX_SUPPORTED_YEAR {
                        *display_year += 1;
                        *display_month = 1;
                    }
                } else {
                    *display_month += 1;
                }
            }

            let prev_resp =
                icons::icon_button(ui, egui::vec2(28.0, 26.0), pal.pill_bg, |p, r, _| {
                    icons::draw_chevron_icon(p, r, pal.text_secondary, false)
                });
            if prev_resp.clicked() {
                if *display_month == 1 {
                    if *display_year > MIN_SUPPORTED_YEAR {
                        *display_year -= 1;
                        *display_month = 12;
                    }
                } else {
                    *display_month -= 1;
                }
            }

            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("祝日設定")
                            .size(12.5)
                            .color(pal.text_secondary),
                    )
                    .fill(pal.pill_bg)
                    .corner_radius(egui::CornerRadius::same(8))
                    .min_size(egui::vec2(68.0, 26.0)),
                )
                .clicked()
            {
                action = CalendarPaneAction::OpenHolidaysModal;
            }

            ui.add_space(2.0);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("今月")
                            .size(12.5)
                            .color(pal.text_secondary),
                    )
                    .fill(pal.pill_bg)
                    .corner_radius(egui::CornerRadius::same(8))
                    .min_size(egui::vec2(48.0, 26.0)),
                )
                .clicked()
            {
                let now = Local::now();
                *display_year = clamp_year(now.year());
                *display_month = now.month();
            }

            ui.add_space(2.0);
            if ui
                .add(
                    egui::Button::new(egui::RichText::new("今年").size(12.5).color(pal.accent))
                        .fill(egui::Color32::from_rgba_unmultiplied(59, 130, 246, 26))
                        .corner_radius(egui::CornerRadius::same(8))
                        .min_size(egui::vec2(48.0, 26.0)),
                )
                .clicked()
            {
                action = CalendarPaneAction::OpenYearlyModal;
            }
        });
    });

    action
}

fn render_weekday_header(ui: &mut egui::Ui, col_w: f32, pal: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (idx, wday) in WEEKDAYS.iter().enumerate() {
            let color = if idx == 0 {
                pal.sunday_holiday
            } else if idx == 6 {
                pal.saturday
            } else {
                pal.text_muted
            };
            let (rect, _) = ui.allocate_exact_size(egui::vec2(col_w, 22.0), egui::Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *wday,
                egui::FontId::proportional(12.0),
                color,
            );
        }
    });
}

fn render_calendar_grid(
    ui: &mut egui::Ui,
    col_w: f32,
    cached_grid: &[CalendarCell],
    today_str: &str,
    holidays_cache: &HashMap<u32, HashMap<String, String>>,
    pal: &Palette,
) {
    for row in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for col in 0..7 {
                let cell = &cached_grid[row * 7 + col];
                let holiday_name = if cell.year >= 1948 {
                    holidays_cache
                        .get(&(cell.year as u32))
                        .and_then(|map| map.get(&cell.date_str))
                } else {
                    None
                };
                let is_today = cell.date_str == today_str;

                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(col_w, 42.0), egui::Sense::hover());

                if is_today {
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(8), pal.accent);
                } else if response.hovered() {
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(8), pal.hover_cell);
                }

                let mut text_color = if is_today {
                    egui::Color32::WHITE
                } else if holiday_name.is_some() || cell.weekday_idx == 0 {
                    pal.sunday_holiday
                } else if cell.weekday_idx == 6 {
                    pal.saturday
                } else {
                    pal.text_secondary
                };

                if !cell.is_current_month {
                    text_color = egui::Color32::from_rgba_unmultiplied(
                        text_color.r(),
                        text_color.g(),
                        text_color.b(),
                        60,
                    );
                }

                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    cell.day.to_string(),
                    egui::FontId::proportional(15.5),
                    text_color,
                );

                if holiday_name.is_some() {
                    let dot_alpha = if cell.is_current_month { 255 } else { 80 };
                    let dot_color = if is_today {
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, dot_alpha)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(248, 113, 113, dot_alpha)
                    };
                    ui.painter().circle_filled(
                        egui::pos2(rect.center().x, rect.max.y - 6.0),
                        2.2,
                        dot_color,
                    );
                }

                if let Some(name) = holiday_name {
                    response.on_hover_text(name.as_str());
                }
            }
        });
        ui.add_space(4.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_calendar_grid_has_42_cells() {
        let grid = build_calendar_grid(2026, 11);
        assert_eq!(grid.len(), 42);
        assert_eq!(grid[0].date_str, "2026-11-01");
        assert_eq!(grid[0].year, 2026);
        assert!(grid[0].is_current_month);
    }

    #[test]
    fn test_cross_year_grid_contains_next_year_new_years_day() {
        // 2026年12月の42日グリッドには 2027-01-01（元日）が含まれる
        let grid = build_calendar_grid(2026, 12);
        let new_year_cell = grid
            .iter()
            .find(|c| c.date_str == "2027-01-01")
            .expect("2026年12月グリッドに 2027-01-01 が含まれるはず");
        assert_eq!(new_year_cell.year, 2027);
        assert!(!new_year_cell.is_current_month);

        let cfg = holidays::validate_and_parse_config(crate::config::DEFAULT_HOLIDAYS_JSON)
            .expect("デフォルト祝日JSONは有効");
        let mut cache = HashMap::new();
        let h2027 = ensure_holidays_for_year(new_year_cell.year, &cfg, &mut cache)
            .expect("2027年祝日マップが取得できるはず");
        assert_eq!(
            h2027.get(&new_year_cell.date_str).map(String::as_str),
            Some("元日")
        );
    }

    #[test]
    fn test_clamp_year_boundaries() {
        assert_eq!(clamp_year(1800), MIN_SUPPORTED_YEAR);
        assert_eq!(clamp_year(12000), MAX_SUPPORTED_YEAR);
        assert_eq!(clamp_year(2026), 2026);
    }
}
