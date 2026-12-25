//! Exact 1-to-1 Rust port of `SearchRow.kt`, `SearchFab.kt`, and `SearchSheet.kt`
//! matching `home.png` and `search_sheet.png`.

use crate::anim::{lerp_color, SpringSpec, SpringValue, TweenValue};
use crate::icons::{draw_icon, Icon};
use crate::theme::{Dimens, TypeScale, VisualStyle};
use dawngasm_core::{SearchDraft, SearchSyntax};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, Ui};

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
        painter.rect_stroke(
            rect,
            rounding,
            Stroke::new(1.0_f32, style.search_bar_border),
            egui::StrokeKind::Inside,
        );
    }

    draw_icon(
        painter,
        Icon::Search,
        pos2(
            rect.left() + Dimens::SEARCH_ROW_HORIZONTAL_PADDING + 10.0,
            rect.center().y,
        ),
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
        pos2(
            rect.left() + Dimens::SEARCH_ROW_HORIZONTAL_PADDING + 34.0,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        label,
        TypeScale::body_large(),
        text_color,
    );

    let mut cleared = false;
    if has_query {
        let close_rect =
            Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(36.0, 36.0));
        let c_resp = ui.interact(close_rect, Id::new("search_row_clear"), Sense::click());
        draw_icon(
            painter,
            Icon::Close,
            close_rect.center(),
            18.0,
            style.colors.on_surface_variant,
        );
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
            painter.rect_stroke(
                pill_rect,
                14.0,
                Stroke::new(1.0_f32, style.border_subtle),
                egui::StrokeKind::Inside,
            );
        }
        painter.galley(
            pos2(
                pill_rect.center().x - galley.size().x * 0.5,
                pill_rect.center().y - galley.size().y * 0.5,
            ),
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
        if resp.is_pointer_button_down_on() {
            0.92
        } else {
            1.0
        },
        SpringSpec::FAB_PRESS,
        dt,
    ) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(scale_id, scale));

    let r = (Dimens::FAB_SIZE * 0.5) * scale.value;
    let painter = ui.painter();
    painter.circle_filled(
        center + vec2(0.0, 4.0),
        r,
        Color32::from_rgba_unmultiplied(0, 0, 0, 32),
    );
    painter.circle_filled(center, r, style.colors.primary_container);
    draw_icon(
        painter,
        Icon::Search,
        center,
        Dimens::FAB_ICON_SIZE * scale.value,
        style.colors.on_primary_container,
    );

    resp.clicked()
}

pub enum SearchSheetEvent {
    None,
    Close,
    Apply,
    #[allow(dead_code)]
    ClearAll,
}

/// Exact 1-to-1 bottom sheet matching `search_sheet.png`:
/// - Full-width pill "Text to Search" input
/// - 2-column grid:
///   - Left: Block tags / Search tags / Author pill inputs + helper captions
///   - Right: Sort / Window / Host floating-label pill dropdowns
/// - Full-width primary pill Search button at bottom
pub fn search_sheet(
    ctx: &egui::Context,
    style: &VisualStyle,
    draft: &mut SearchDraft,
    is_desktop: bool,
    screen_rect: Rect,
    open: bool,
) -> SearchSheetEvent {
    let mut event = SearchSheetEvent::None;
    let dt = ctx.input(|i| i.stable_dt);

    // Smooth Material 3 Expressive enter/exit spring (0 CPU when settled).
    let anim_id = Id::new("search_sheet_anim");
    let target = if open { 1.0 } else { 0.0 };
    let mut anim = ctx
        .data_mut(|d| d.get_temp::<SpringValue>(anim_id))
        .unwrap_or_else(|| SpringValue::new(0.0));
    if anim.value != target || anim.velocity != 0.0 {
        if anim.animate_to(target, SpringSpec::LOW_BOUNCY_MED_LOW, dt) {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(anim_id, anim));
    }
    let t = anim.value.clamp(0.0, 1.05);
    if !open && anim.value <= 0.005 {
        return event;
    }

    let scrim_base = if is_desktop {
        style.desktop_scrim_color
    } else {
        style.scrim_color
    };
    let scrim_color = Color32::from_rgba_unmultiplied(
        scrim_base.r(),
        scrim_base.g(),
        scrim_base.b(),
        (scrim_base.a() as f32 * t.clamp(0.0, 1.0)) as u8,
    );
    egui::Area::new(Id::new("search_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen_rect, Sense::click());
            ui.painter().rect_filled(screen_rect, 0.0, scrim_color);
            if resp.clicked() && open {
                event = SearchSheetEvent::Close;
            }
        });

    let panel_w = if is_desktop {
        Dimens::DESKTOP_SEARCH_PANEL_WIDTH.min(screen_rect.width() - 48.0)
    } else {
        screen_rect.width()
    };
    let sheet_h = 420.0_f32.min(screen_rect.height() - 80.0);
    let bottom_pad = if cfg!(target_os = "android") && !is_desktop {
        22.0
    } else {
        0.0
    };
    let slide_offset = if is_desktop {
        (1.0 - t) * -28.0
    } else {
        (1.0 - t) * (sheet_h + bottom_pad + 32.0)
    };
    let panel_pos = if is_desktop {
        pos2(
            screen_rect.center().x - panel_w * 0.5,
            screen_rect.top() + Dimens::DESKTOP_SEARCH_PANEL_TOP_PADDING + slide_offset,
        )
    } else {
        pos2(
            screen_rect.left(),
            screen_rect.bottom() - sheet_h - bottom_pad + slide_offset,
        )
    };
    let rounding = if is_desktop {
        CornerRadius::same(28)
    } else {
        CornerRadius {
            nw: 28,
            ne: 28,
            sw: 0,
            se: 0,
        }
    };

    let active_dd_id = Id::new("search_active_dropdown");
    let mut active_dd: Option<u8> = ctx.data_mut(|d| d.get_temp(active_dd_id)).flatten();

    egui::Area::new(Id::new("search_panel"))
        .order(egui::Order::Tooltip)
        .fixed_pos(panel_pos)
        .show(ctx, |ui| {
            let pad_x = 20.0_f32;
            let frame = egui::Frame::NONE
                .fill(style.colors.surface)
                .corner_radius(rounding)
                .stroke(if style.is_prototype {
                    Stroke::new(1.0_f32, style.border_input)
                } else {
                    Stroke::NONE
                })
                .inner_margin(egui::Margin {
                    left: pad_x as i8,
                    right: pad_x as i8,
                    top: if is_desktop { 18 } else { 10 },
                    bottom: (20.0 + bottom_pad) as i8,
                });
            frame.show(ui, |ui| {
                let inner_w = (panel_w - pad_x * 2.0).max(240.0);
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.spacing_mut().item_spacing.x = 0.0;

                // Material 3 bottom sheet drag handle on mobile
                if !is_desktop {
                    let (handle_row, _) = ui.allocate_exact_size(vec2(inner_w, 16.0), Sense::hover());
                    let pill = Rect::from_center_size(pos2(handle_row.center().x, handle_row.top() + 5.0), vec2(32.0, 4.0));
                    ui.painter().rect_filled(
                        pill,
                        CornerRadius::same(2),
                        style.colors.on_surface_variant.linear_multiply(0.4),
                    );
                }

                // Top full-width pill search input
                let q_resp = pill_field(
                    ui,
                    style,
                    &mut draft.text,
                    "Text to Search",
                    inner_w,
                    true,
                );
                if q_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    event = SearchSheetEvent::Apply;
                }

                ui.add_space(16.0);
                let gap = 12.0;
                let col_w = ((inner_w - gap) * 0.5).max(110.0);

                // Row 1: Block tags | Sort
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        pill_field(ui, style, &mut draft.exclude_tags, "Block tags", col_w, false);
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new("eg m4f, m4m")
                                    .font(TypeScale::label_medium())
                                    .color(style.colors.on_surface_variant),
                            );
                        });
                    });
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        let cur = SearchSyntax::sort_label(&draft.sort);
                        let dd_rect = pill_dropdown_box(ui, style, "Sort", Icon::Sort, cur, col_w);
                        if dd_rect.clicked() {
                            active_dd = if active_dd == Some(1) { None } else { Some(1) };
                        }
                        if active_dd == Some(1) {
                            let opts: Vec<(&str, &str)> = SearchSyntax::SORTS
                                .iter()
                                .map(|s| (*s, SearchSyntax::sort_label(s)))
                                .collect();
                            if let Some(chosen) = dropdown_popover(ctx, style, Id::new("dd_sort"), dd_rect.rect, &opts, &draft.sort) {
                                draft.sort = chosen;
                                active_dd = None;
                            }
                        }
                    });
                });

                ui.add_space(12.0);

                // Row 2: Search tags | Window
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        pill_field(ui, style, &mut draft.include_tags, "Search tags", col_w, false);
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new("eg f4m, script fill")
                                    .font(TypeScale::label_medium())
                                    .color(style.colors.on_surface_variant),
                            );
                        });
                    });
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        let cur = SearchSyntax::window_label(&draft.window);
                        let dd_rect = pill_dropdown_box(ui, style, "Window", Icon::Schedule, &cur, col_w);
                        if dd_rect.clicked() {
                            active_dd = if active_dd == Some(2) { None } else { Some(2) };
                        }
                        if active_dd == Some(2) {
                            let owned: Vec<(String, String)> = SearchSyntax::WINDOWS
                                .iter()
                                .map(|w| (w.to_string(), SearchSyntax::window_label(w)))
                                .collect();
                            let opts: Vec<(&str, &str)> = owned
                                .iter()
                                .map(|(k, v)| (k.as_str(), v.as_str()))
                                .collect();
                            if let Some(chosen) = dropdown_popover(ctx, style, Id::new("dd_window"), dd_rect.rect, &opts, &draft.window) {
                                draft.window = chosen;
                                active_dd = None;
                            }
                        }
                    });
                });

                ui.add_space(12.0);

                // Row 3: Author | Host
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        pill_field(ui, style, &mut draft.authors, "Author", col_w, false);
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new("eg Ivy_WildeVA")
                                    .font(TypeScale::label_medium())
                                    .color(style.colors.on_surface_variant),
                            );
                        });
                    });
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        ui.set_min_width(col_w);
                        ui.set_max_width(col_w);
                        let cur_host = draft
                            .hosts
                            .first()
                            .map(|h| h.as_str())
                            .unwrap_or("All hosts");
                        let dd_rect = pill_dropdown_box(ui, style, "Host", Icon::Waveform, cur_host, col_w);
                        if dd_rect.clicked() {
                            active_dd = if active_dd == Some(3) { None } else { Some(3) };
                        }
                        if active_dd == Some(3) {
                            let opts = [
                                ("", "All hosts"),
                                ("soundgasm", "soundgasm"),
                                ("whyp", "whyp"),
                                ("audiochan", "audiochan"),
                                ("hotaudio", "hotaudio"),
                            ];
                            let cur_val = draft.hosts.first().map(|s| s.as_str()).unwrap_or("");
                            if let Some(chosen) = dropdown_popover(ctx, style, Id::new("dd_host"), dd_rect.rect, &opts, cur_val) {
                                draft.hosts = if chosen.is_empty() {
                                    Vec::new()
                                } else {
                                    vec![chosen]
                                };
                                active_dd = None;
                            }
                        }
                    });
                });

                ui.add_space(18.0);

                // Action row: Clear pill + primary Search pill button
                let clear_w = 88.0;
                let btn_gap = 10.0;
                let search_w = (inner_w - clear_w - btn_gap).max(120.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (clr_rect, clr_resp) =
                        ui.allocate_exact_size(vec2(clear_w, 50.0), Sense::click());
                    let clr_bg = if clr_resp.hovered() {
                        style.colors.on_surface.linear_multiply(0.06)
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(clr_rect, CornerRadius::same(25), clr_bg);
                    ui.painter().rect_stroke(
                        clr_rect,
                        CornerRadius::same(25),
                        Stroke::new(1.0_f32, style.colors.outline),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        clr_rect.center(),
                        Align2::CENTER_CENTER,
                        "Clear",
                        TypeScale::label_large(),
                        style.colors.on_surface,
                    );
                    if clr_resp.clicked() {
                        event = SearchSheetEvent::ClearAll;
                        active_dd = None;
                    }

                    ui.add_space(btn_gap);

                    let (btn_rect, btn_resp) =
                        ui.allocate_exact_size(vec2(search_w, 50.0), Sense::click());
                    let s_scale = if btn_resp.is_pointer_button_down_on() { 0.975 } else { 1.0 };
                    let draw_btn = Rect::from_center_size(btn_rect.center(), btn_rect.size() * s_scale);
                    ui.painter().rect_filled(
                        draw_btn,
                        CornerRadius::same(25),
                        style.colors.primary,
                    );
                    let galley = ui.painter().layout_no_wrap(
                        "Search".to_string(),
                        TypeScale::label_large(),
                        style.colors.on_primary,
                    );
                    let total_w = 20.0 + 8.0 + galley.size().x;
                    let sx = draw_btn.center().x - total_w * 0.5;
                    draw_icon(
                        ui.painter(),
                        Icon::Search,
                        pos2(sx + 10.0, draw_btn.center().y),
                        19.0,
                        style.colors.on_primary,
                    );
                    ui.painter().galley(
                        pos2(sx + 28.0, draw_btn.center().y - galley.size().y * 0.5),
                        galley,
                        style.colors.on_primary,
                    );
                    if btn_resp.clicked() {
                        event = SearchSheetEvent::Apply;
                        active_dd = None;
                    }
                });
            });
        });

    ctx.data_mut(|d| d.insert_temp(active_dd_id, active_dd));
    event
}

fn pill_field(
    ui: &mut Ui,
    style: &VisualStyle,
    text: &mut String,
    hint: &str,
    width: f32,
    leading_search: bool,
) -> egui::Response {
    egui::Frame::NONE
        .fill(Color32::TRANSPARENT)
        .corner_radius(CornerRadius::same(26))
        .stroke(Stroke::new(1.0_f32, style.colors.outline))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_min_width((width - 28.0).max(60.0));
            ui.set_max_width((width - 28.0).max(60.0));
            ui.horizontal(|ui| {
                if leading_search {
                    let (ir, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    draw_icon(
                        ui.painter(),
                        Icon::Search,
                        ir.center(),
                        18.0,
                        style.colors.on_surface_variant,
                    );
                    ui.add_space(6.0);
                }
                ui.add(
                    egui::TextEdit::singleline(text)
                        .frame(false)
                        .font(TypeScale::body_large())
                        .text_color(style.colors.on_surface)
                        .hint_text(
                            egui::RichText::new(hint)
                                .font(TypeScale::body_large())
                                .color(style.colors.on_surface_variant),
                        )
                        .desired_width(f32::INFINITY),
                )
            })
            .inner
        })
        .inner
}

fn pill_dropdown_box(
    ui: &mut Ui,
    style: &VisualStyle,
    label: &str,
    icon: Icon,
    value: &str,
    width: f32,
) -> egui::Response {
    let h = 48.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        CornerRadius::same(24),
        Stroke::new(1.0_f32, style.colors.outline),
        egui::StrokeKind::Inside,
    );

    // Floating label over top-left border (exact Material OutlinedTextField look!)
    let lbl_galley = painter.layout_no_wrap(
        label.to_string(),
        TypeScale::label_medium(),
        style.colors.on_surface_variant,
    );
    let lbl_rect = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.top() - lbl_galley.size().y * 0.5),
        lbl_galley.size() + vec2(8.0, 0.0),
    );
    painter.rect_filled(lbl_rect, 2.0, style.colors.surface);
    painter.galley(
        pos2(lbl_rect.left() + 4.0, lbl_rect.top()),
        lbl_galley,
        style.colors.on_surface_variant,
    );

    draw_icon(
        painter,
        icon,
        pos2(rect.left() + 24.0, rect.center().y),
        18.0,
        style.colors.on_surface_variant,
    );

    painter.text(
        pos2(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        value,
        TypeScale::body_large(),
        style.colors.on_surface,
    );

    // Small downward triangle chevron
    let cx = rect.right() - 20.0;
    let cy = rect.center().y;
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(cx - 4.5, cy - 2.0),
            pos2(cx + 4.5, cy - 2.0),
            pos2(cx, cy + 3.0),
        ],
        style.colors.on_surface_variant,
        Stroke::NONE,
    ));

    resp
}

fn dropdown_popover(
    ctx: &egui::Context,
    style: &VisualStyle,
    id: Id,
    anchor: Rect,
    options: &[(&str, &str)],
    selected: &str,
) -> Option<String> {
    let mut picked = None;
    let row_h = 38.0;
    let menu_h = options.len() as f32 * row_h + 12.0;
    let screen = ctx.screen_rect();
    let y = if anchor.bottom() + 4.0 + menu_h > screen.bottom() - 8.0 {
        (anchor.top() - menu_h - 4.0).max(screen.top() + 8.0)
    } else {
        anchor.bottom() + 4.0
    };
    egui::Area::new(id)
        .order(egui::Order::Tooltip)
        .fixed_pos(pos2(anchor.left(), y))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(style.colors.surface_container_high)
                .corner_radius(CornerRadius::same(16))
                .stroke(Stroke::new(
                    1.0_f32,
                    if style.is_prototype {
                        style.border_input
                    } else {
                        style.colors.outline_variant
                    },
                ))
                .inner_margin(egui::Margin::symmetric(6, 6))
                .show(ui, |ui| {
                    let w = (anchor.width() - 12.0).max(110.0);
                    ui.set_min_width(w);
                    ui.set_max_width(w);
                    for &(val, label) in options {
                        let is_sel = val == selected;
                        let (r, resp) = ui.allocate_exact_size(vec2(w, row_h), Sense::click());
                        let bg = if is_sel {
                            style.colors.secondary_container
                        } else if resp.hovered() {
                            style.colors.on_surface.linear_multiply(0.06)
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(r, CornerRadius::same(12), bg);
                        ui.painter().text(
                            pos2(r.left() + 12.0, r.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            TypeScale::body_medium(),
                            if is_sel {
                                style.colors.on_secondary_container
                            } else {
                                style.colors.on_surface
                            },
                        );
                        if resp.clicked() {
                            picked = Some(val.to_string());
                        }
                    }
                });
        });
    picked
}
