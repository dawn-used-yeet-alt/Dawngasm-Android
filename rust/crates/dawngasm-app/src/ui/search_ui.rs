//! Exact Rust port of `SearchRow.kt`, `SearchFab.kt`, and `SearchSheet.kt`.

use crate::anim::{lerp_color, SpringSpec, SpringValue, TweenValue};
use crate::icons::{draw_icon, Icon};
use crate::theme::{Dimens, TypeScale, VisualStyle};
use dawngasm_core::{SearchDraft, SearchSyntax};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, CornerRadius, Sense, Stroke, Ui};

pub struct SearchRowAction {
    pub clicked: bool,
    pub cleared: bool,
}

pub fn search_row(
    ui: &mut Ui,
    style: &VisualStyle,
    query: &str,
    shortcut_hint: Option<&str>,
    height: f32,
    is_scrolled: bool,
) -> SearchRowAction {
    let avail_w = ui.available_width().max(180.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(avail_w, height), Sense::click());
    let dt = ui.input(|i| i.stable_dt);

    let scroll_id = Id::new("search_row_scroll");
    let mut scroll_t: TweenValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(scroll_id, TweenValue::new(0.0)));
    if scroll_t.animate_to(if is_scrolled { 1.0 } else { 0.0 }, 0.18, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_t));

    let bg = if style.is_prototype {
        lerp_color(style.search_bar_bg, style.search_bar_scrolled_bg, scroll_t.value)
    } else {
        style.colors.surface_container_high
    };
    let rounding = CornerRadius::same((height * 0.5) as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, rounding, bg);
    if style.is_prototype {
        painter.rect_stroke(rect, rounding, Stroke::new(1.0_f32, style.search_bar_border), egui::StrokeKind::Inside);
    }

    draw_icon(
        painter,
        Icon::Search,
        pos2(rect.left() + Dimens::SEARCH_ROW_HORIZONTAL_PADDING + 10.0, rect.center().y),
        Dimens::SEARCH_ICON_SIZE - 2.0,
        style.colors.on_surface_variant,
    );

    let has_query = !query.trim().is_empty();
    let text_color = if has_query {
        style.colors.on_surface
    } else if style.is_prototype {
        Color32::WHITE
    } else {
        style.colors.on_surface_variant
    };
    let label = if has_query {
        query
    } else {
        "Search titles and tags"
    };
    painter.text(
        pos2(rect.left() + Dimens::SEARCH_ROW_HORIZONTAL_PADDING + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        TypeScale::body_large(),
        text_color,
    );

    let mut cleared = false;
    if has_query {
        let close_rect = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(36.0, 36.0));
        let c_resp = ui.interact(close_rect, Id::new("search_row_clear"), Sense::click());
        draw_icon(painter, Icon::Close, close_rect.center(), 18.0, style.colors.on_surface_variant);
        if c_resp.clicked() {
            cleared = true;
        }
    } else if let Some(hint) = shortcut_hint {
        let galley = painter.layout_no_wrap(
            hint.to_string(),
            TypeScale::label_medium(),
            style.colors.on_surface_variant,
        );
        let pill_w = galley.size().x + 22.0;
        let pill_rect = Rect::from_center_size(
            pos2(rect.right() - 12.0 - pill_w * 0.5, rect.center().y),
            vec2(pill_w, 28.0),
        );
        let pill_bg = if style.is_prototype {
            style.search_shortcut_bg
        } else {
            style.colors.surface_container_highest
        };
        painter.rect_filled(pill_rect, 14.0, pill_bg);
        if style.is_prototype {
            painter.rect_stroke(pill_rect, 14.0, Stroke::new(1.0_f32, style.border_subtle), egui::StrokeKind::Inside);
        }
        painter.galley(
            pos2(pill_rect.center().x - galley.size().x * 0.5, pill_rect.center().y - galley.size().y * 0.5),
            galley,
            style.colors.on_surface_variant,
        );
    }

    SearchRowAction {
        clicked: resp.clicked() && !cleared,
        cleared,
    }
}

pub fn search_fab(ui: &mut Ui, style: &VisualStyle, center: egui::Pos2) -> bool {
    let dt = ui.input(|i| i.stable_dt);
    let base_rect = Rect::from_center_size(center, vec2(Dimens::FAB_SIZE, Dimens::FAB_SIZE));
    let resp = ui.interact(base_rect, Id::new("search_fab"), Sense::click());

    let scale_id = Id::new("search_fab_scale");
    let mut scale: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(scale_id, SpringValue::new(1.0)));
    if scale.animate_to(
        if resp.is_pointer_button_down_on() { 0.92 } else { 1.0 },
        SpringSpec::FAB_PRESS,
        dt,
    ) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(scale_id, scale));

    let r = (Dimens::FAB_SIZE * 0.5) * scale.value;
    let painter = ui.painter();
    painter.circle_filled(center + vec2(0.0, 4.0), r, Color32::from_rgba_unmultiplied(0, 0, 0, 70));
    painter.circle_filled(center, r, style.colors.primary_container);
    draw_icon(painter, Icon::Search, center, Dimens::FAB_ICON_SIZE * scale.value, style.colors.on_primary_container);

    resp.clicked()
}

pub enum SearchSheetEvent {
    None,
    Close,
    Apply,
    ClearAll,
}

pub fn search_sheet(
    ctx: &egui::Context,
    style: &VisualStyle,
    draft: &mut SearchDraft,
    is_desktop: bool,
    screen_rect: Rect,
) -> SearchSheetEvent {
    let mut event = SearchSheetEvent::None;

    // Animated scrim backdrop
    let scrim_color = if is_desktop {
        style.desktop_scrim_color
    } else {
        style.scrim_color
    };
    egui::Area::new(Id::new("search_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen_rect, Sense::click());
            ui.painter().rect_filled(screen_rect, 0.0, scrim_color);
            if resp.clicked() {
                event = SearchSheetEvent::Close;
            }
        });

    let panel_w = if is_desktop {
        Dimens::DESKTOP_SEARCH_PANEL_WIDTH.min(screen_rect.width() - 48.0)
    } else {
        (screen_rect.width() - 24.0).max(280.0)
    };
    let panel_pos = if is_desktop {
        pos2(screen_rect.center().x - panel_w * 0.5, screen_rect.top() + Dimens::DESKTOP_SEARCH_PANEL_TOP_PADDING)
    } else {
        pos2(screen_rect.left() + 12.0, screen_rect.top() + 64.0)
    };

    egui::Area::new(Id::new("search_panel"))
        .order(egui::Order::Tooltip)
        .fixed_pos(panel_pos)
        .show(ctx, |ui| {
            let frame = egui::Frame::NONE
                .fill(style.colors.surface_container_high)
                .corner_radius(CornerRadius::same(28))
                .stroke(if style.is_prototype {
                    Stroke::new(1.0_f32, style.border_input)
                } else {
                    Stroke::NONE
                })
                .inner_margin(24.0);
            frame.show(ui, |ui| {
                ui.set_width(panel_w - 48.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Search")
                            .font(TypeScale::title_large())
                            .color(style.colors.on_surface),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            event = SearchSheetEvent::Close;
                        }
                    });
                });
                ui.add_space(14.0);

                ui.label(
                    egui::RichText::new("Query (supports sort:, top:, host:, author:)")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.add_space(4.0);
                let text_resp = ui.add(
                    egui::TextEdit::singleline(&mut draft.text)
                        .hint_text("e.g. rain sort:top top:month")
                        .desired_width(f32::INFINITY),
                );
                if text_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    event = SearchSheetEvent::Apply;
                }

                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Include tags (comma separated)")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut draft.include_tags)
                        .hint_text("f4m, comfort")
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Exclude tags (comma separated)")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut draft.exclude_tags)
                        .hint_text("m4f")
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Authors (comma separated)")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut draft.authors)
                        .hint_text("u/Ivy_WildeVA")
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(14.0);
                ui.label(
                    egui::RichText::new("Sort")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.horizontal_wrapped(|ui| {
                    for s in SearchSyntax::SORTS {
                        let sel = draft.sort == s;
                        if ui
                            .selectable_label(sel, SearchSyntax::sort_label(s))
                            .clicked()
                        {
                            draft.sort = s.to_string();
                        }
                    }
                });

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Time window")
                        .font(TypeScale::label_medium())
                        .color(style.colors.on_surface_variant),
                );
                ui.horizontal_wrapped(|ui| {
                    for w in SearchSyntax::WINDOWS {
                        let sel = draft.window == w;
                        if ui
                            .selectable_label(sel, SearchSyntax::window_label(w))
                            .clicked()
                        {
                            draft.window = w.to_string();
                        }
                    }
                });

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if ui.button("Clear all").clicked() {
                        event = SearchSheetEvent::ClearAll;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new("Apply").color(style.colors.on_primary),
                        )
                        .fill(style.colors.primary)
                        .corner_radius(CornerRadius::same(20));
                        if ui.add_sized(vec2(100.0, 36.0), btn).clicked() {
                            event = SearchSheetEvent::Apply;
                        }
                    });
                });
            });
        });

    event
}
