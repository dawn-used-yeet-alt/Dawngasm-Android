//! Exact Rust port of `TrackCard.kt` with Material 3 Expressive grouped card
//! corners, press-scale spring (`0.985`), heart-bounce spring (`1.12`),
//! expandable titles, Saikou `#FF007F` playing border + colored bracketed tags,
//! and morphing download progress button.

use crate::anim::{SpringSpec, SpringValue};
use crate::icons::{draw_icon, Icon};
use crate::theme::{CardGroupPosition, Dimens, TypeScale, VisualStyle};
use crate::ui::morphing_button::morphing_progress_icon_button;
use dawngasm_core::{compact_score, relative_time, Track};
use egui::{pos2, text::LayoutJob, vec2, Align2, Color32, Id, Rect, Sense, Stroke, TextFormat, Ui};

pub struct TrackCardAction {
    pub clicked: bool,
    pub toggle_save: bool,
    pub toggle_download: bool,
    pub similar: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn track_card(
    ui: &mut Ui,
    style: &VisualStyle,
    track: &Track,
    position: CardGroupPosition,
    is_saved: bool,
    is_downloaded: bool,
    is_downloading: bool,
    download_progress: f32,
    is_playing: bool,
    show_save_action: bool,
    show_similar_action: bool,
    now_seconds: i64,
) -> TrackCardAction {
    let dt = ui.input(|i| i.stable_dt);
    let card_id = Id::new(("track_card", &track.id));
    let scale_id = Id::new(("track_scale", &track.id));
    let heart_id = Id::new(("track_heart", &track.id));
    let expand_id = Id::new(("track_expand", &track.id));

    let is_expanded: bool = ui.ctx().data_mut(|d| *d.get_temp_mut_or(expand_id, false));
    let avail_w = ui.available_width().max(260.0);
    let actions_count = (if show_similar_action { 1 } else { 0 })
        + (if show_save_action { 1 } else { 0 })
        + 1;
    let actions_w = actions_count as f32 * 44.0;
    let text_w = (avail_w - Dimens::CARD_INNER_START_PADDING - Dimens::CARD_INNER_END_PADDING - actions_w - 8.0)
        .max(100.0);

    // Measure title galley with exact Saikou bracketed tag coloring.
    let title_job = build_title_job(track, style, text_w, if is_expanded { 10 } else { 2 });
    let title_galley = ui.painter().layout_job(title_job);
    let meta_h = 18.0;
    let expanded_extra_h = if is_expanded { 38.0 } else { 0.0 };
    let content_h = (title_galley.size().y + 4.0 + meta_h + expanded_extra_h).max(46.0);
    let card_h = content_h + Dimens::CARD_INNER_VERTICAL_PADDING * 2.0;

    let (rect, card_resp) = ui.allocate_exact_size(vec2(avail_w, card_h), Sense::click());

    // Long-press (touch/mouse hold ≥ 420ms without scrolling) or right-click expands card.
    let lp_time_id = Id::new(("track_lp_t", &track.id));
    let lp_fired_id = Id::new(("track_lp_done", &track.id));
    let now_time = ui.input(|i| i.time);
    let mut long_press_consumed = false;
    if card_resp.is_pointer_button_down_on() {
        let start_t = ui
            .ctx()
            .data_mut(|d| *d.get_temp_mut_or(lp_time_id, now_time));
        let fired = ui
            .ctx()
            .data_mut(|d| *d.get_temp_mut_or(lp_fired_id, false));
        let dragged = ui.input(|i| i.pointer.delta().length_sq() > 25.0);
        if dragged {
            ui.ctx().data_mut(|d| d.insert_temp(lp_time_id, now_time));
        } else if !fired && now_time - start_t >= 0.42 {
            ui.ctx().data_mut(|d| {
                d.insert_temp(expand_id, !is_expanded);
                d.insert_temp(lp_fired_id, true);
            });
            long_press_consumed = true;
        } else if !fired {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
    } else {
        ui.ctx().data_mut(|d| {
            d.remove::<f64>(lp_time_id);
            let fired = d.get_temp::<bool>(lp_fired_id).unwrap_or(false);
            if fired {
                long_press_consumed = true;
                d.remove::<bool>(lp_fired_id);
            }
        });
    }
    if card_resp.secondary_clicked() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(expand_id, !is_expanded));
        long_press_consumed = true;
    }

    let mut scale_anim: SpringValue = ui
        .ctx()
        .data_mut(|d| d.get_temp(scale_id))
        .unwrap_or_else(|| SpringValue::new(1.0));
    let is_dragging = ui.input(|i| i.pointer.delta().length_sq() > 9.0);
    let target_scale = if card_resp.is_pointer_button_down_on() && !is_dragging {
        0.985
    } else {
        1.0
    };
    if scale_anim.value != target_scale || scale_anim.velocity != 0.0 {
        if scale_anim.animate_to(target_scale, SpringSpec::CARD_PRESS, dt) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(scale_id, scale_anim));
    }

    let heart_target = if is_saved { 1.12 } else { 1.0 };
    let mut heart_anim: SpringValue = ui
        .ctx()
        .data_mut(|d| d.get_temp(heart_id))
        .unwrap_or_else(|| SpringValue::new(heart_target));
    if heart_anim.value != heart_target || heart_anim.velocity != 0.0 {
        if heart_anim.animate_to(heart_target, SpringSpec::HEART_BOUNCE, dt) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(heart_id, heart_anim));
    }

    // Apply spring scale around card center.
    let draw_rect = Rect::from_center_size(rect.center(), rect.size() * scale_anim.value);
    let rounding = position.rounding();
    let bg = if style.is_prototype && is_playing {
        style.playing_card_bg
    } else if card_resp.hovered() && style.is_prototype {
        crate::anim::lerp_color(style.colors.surface_container_low, style.hover_tint, 1.0)
    } else {
        style.colors.surface_container_low
    };

    let painter = ui.painter();
    painter.rect_filled(draw_rect, rounding, bg);
    if style.is_prototype {
        let border_col = if is_playing {
            style.playing_card_border
        } else if card_resp.hovered() {
            style.border_hover
        } else {
            style.border_subtle
        };
        painter.rect_stroke(draw_rect, rounding, Stroke::new(2.0_f32, border_col), egui::StrokeKind::Inside);
    }

    // Draw title + metadata.
    let text_x = draw_rect.left() + Dimens::CARD_INNER_START_PADDING;
    let text_y = draw_rect.top() + Dimens::CARD_INNER_VERTICAL_PADDING;
    painter.galley(pos2(text_x, text_y), title_galley.clone(), style.colors.on_surface);

    let age = relative_time(track.created_utc, now_seconds);
    let meta_y = text_y + title_galley.size().y + 4.0 + meta_h * 0.5;
    let mut meta_job = LayoutJob::default();
    let author_color = if style.is_prototype {
        style.author_color
    } else {
        style.colors.on_surface_variant
    };
    meta_job.append(
        track.display_author(),
        0.0,
        TextFormat::simple(TypeScale::body_small(), author_color),
    );
    if !age.is_empty() {
        meta_job.append(
            &format!(" · {age}"),
            0.0,
            TextFormat::simple(TypeScale::body_small(), style.colors.on_surface_variant),
        );
    }
    if track.score > 0 {
        meta_job.append(
            &format!(" · {}", compact_score(track.score)),
            0.0,
            TextFormat::simple(TypeScale::body_small(), style.colors.on_surface_variant),
        );
    }
    let meta_galley = painter.layout_job(meta_job);
    painter.galley(
        pos2(text_x, meta_y - meta_galley.size().y * 0.5),
        meta_galley,
        style.colors.on_surface_variant,
    );

    // Trailing actions aligned vertically centered.
    let mut out = TrackCardAction {
        clicked: false,
        toggle_save: false,
        toggle_download: false,
        similar: false,
    };

    // Expanded action strip: Similar pill + Collapse hint (for mobile long-press discovery).
    let mut expanded_btn_clicked = false;
    if is_expanded {
        let strip_y = meta_y + meta_h * 0.5 + 8.0;
        let sim_pill = Rect::from_min_size(pos2(text_x, strip_y), vec2(102.0, 28.0));
        let sim_pill_resp = ui.interact(sim_pill, Id::new((card_id, "exp_sim")), Sense::click());
        ui.painter().rect_filled(
            sim_pill,
            egui::CornerRadius::same(14),
            if sim_pill_resp.hovered() {
                style.colors.primary_container
            } else {
                style.colors.secondary_container
            },
        );
        draw_icon(
            ui.painter(),
            Icon::Hub,
            pos2(sim_pill.left() + 18.0, sim_pill.center().y),
            15.0,
            style.colors.on_secondary_container,
        );
        ui.painter().text(
            pos2(sim_pill.left() + 33.0, sim_pill.center().y),
            Align2::LEFT_CENTER,
            "Similar",
            TypeScale::label_medium(),
            style.colors.on_secondary_container,
        );
        if sim_pill_resp.clicked() {
            out.similar = true;
            expanded_btn_clicked = true;
        }
        let col_pill = Rect::from_min_size(pos2(sim_pill.right() + 8.0, strip_y), vec2(78.0, 28.0));
        let col_resp = ui.interact(col_pill, Id::new((card_id, "exp_col")), Sense::click());
        ui.painter().rect_stroke(
            col_pill,
            egui::CornerRadius::same(14),
            Stroke::new(1.0_f32, style.colors.outline_variant),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            col_pill.center(),
            Align2::CENTER_CENTER,
            "Collapse",
            TypeScale::label_medium(),
            style.colors.on_surface_variant,
        );
        if col_resp.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(expand_id, false));
            expanded_btn_clicked = true;
        }
    }

    let mut cur_right = draw_rect.right() - Dimens::CARD_INNER_END_PADDING;
    let btn_y = draw_rect.center().y;

    // 1. Download button (MorphingProgressIconButton when active or downloaded).
    cur_right -= 46.0;
    let dl_rect = Rect::from_center_size(pos2(cur_right + 23.0, btn_y), vec2(46.0, 46.0));
    let mut dl_child = ui.new_child(egui::UiBuilder::new().max_rect(dl_rect));
    let dl_resp = if is_downloading {
        morphing_progress_icon_button(
            &mut dl_child,
            ("dl", &track.id),
            Icon::Download,
            style.colors.primary,
            style.colors.primary_container,
            style.colors.primary,
            style.colors.surface_container_high,
            download_progress,
            download_progress <= 0.0,
            true,
        )
    } else {
        let r = dl_child.allocate_exact_size(vec2(46.0, 46.0), Sense::click()).1;
        let col = if is_downloaded {
            style.colors.primary
        } else {
            style.colors.on_surface_variant
        };
        if r.hovered() {
            ui.painter().circle_filled(
                r.rect.center(),
                19.0,
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 24),
            );
        }
        draw_icon(
            ui.painter(),
            if is_downloaded {
                Icon::DownloadDone
            } else {
                Icon::Download
            },
            r.rect.center(),
            21.0,
            col,
        );
        r
    };
    if dl_resp.clicked() {
        out.toggle_download = true;
    }

    // 2. Save / Heart button with bounce spring.
    if show_save_action {
        cur_right -= 42.0;
        let heart_rect = Rect::from_center_size(pos2(cur_right + 21.0, btn_y), vec2(40.0, 40.0));
        let h_resp = ui.interact(heart_rect, Id::new((card_id, "heart")), Sense::click());
        let h_col = if is_saved {
            style.colors.primary
        } else {
            style.colors.on_surface_variant
        };
        if h_resp.hovered() {
            ui.painter().circle_filled(
                heart_rect.center(),
                18.0,
                Color32::from_rgba_unmultiplied(h_col.r(), h_col.g(), h_col.b(), 24),
            );
        }
        draw_icon(
            ui.painter(),
            if is_saved {
                Icon::HeartFilled
            } else {
                Icon::Heart
            },
            heart_rect.center(),
            21.0 * heart_anim.value,
            h_col,
        );
        if h_resp.clicked() {
            out.toggle_save = true;
        }
    }

    // 3. Similar button.
    if show_similar_action {
        cur_right -= 42.0;
        let sim_rect = Rect::from_center_size(pos2(cur_right + 21.0, btn_y), vec2(40.0, 40.0));
        let s_resp = ui.interact(sim_rect, Id::new((card_id, "sim")), Sense::click());
        let s_col = style.colors.on_surface_variant;
        if s_resp.hovered() {
            ui.painter().circle_filled(
                sim_rect.center(),
                18.0,
                Color32::from_rgba_unmultiplied(s_col.r(), s_col.g(), s_col.b(), 24),
            );
        }
        draw_icon(ui.painter(), Icon::Hub, sim_rect.center(), 20.0, s_col);
        if s_resp.clicked() {
            out.similar = true;
        }
    }

    if card_resp.clicked()
        && !out.toggle_download
        && !out.toggle_save
        && !out.similar
        && !expanded_btn_clicked
        && !long_press_consumed
    {
        out.clicked = true;
    }

    // Suppress unused warning for Align2 import if needed
    let _ = Align2::LEFT_CENTER;
    out
}

fn build_title_job(track: &Track, style: &VisualStyle, wrap_width: f32, max_rows: usize) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.wrap.max_rows = max_rows;
    job.wrap.break_anywhere = false;

    if !style.is_prototype {
        job.append(
            &track.title,
            0.0,
            TextFormat::simple(TypeScale::title_medium(), style.colors.on_surface),
        );
        return job;
    }

    // Highlight bracketed tags in Saikou mode (first tag = lead_tag_color, rest = tag_color).
    let mut rest = track.title.as_str();
    let mut tag_index = 0usize;
    while let Some(open) = rest.find('[') {
        if open > 0 {
            job.append(
                &rest[..open],
                0.0,
                TextFormat::simple(TypeScale::title_medium(), style.colors.on_surface),
            );
        }
        if let Some(close) = rest[open..].find(']') {
            let end = open + close + 1;
            let tag_col = if tag_index == 0 {
                style.lead_tag_color
            } else {
                style.tag_color
            };
            job.append(
                &rest[open..end],
                0.0,
                TextFormat::simple(TypeScale::title_medium(), tag_col),
            );
            tag_index += 1;
            rest = &rest[end..];
        } else {
            job.append(
                &rest[open..],
                0.0,
                TextFormat::simple(TypeScale::title_medium(), style.colors.on_surface),
            );
            rest = "";
            break;
        }
    }
    if !rest.is_empty() {
        job.append(
            rest,
            0.0,
            TextFormat::simple(TypeScale::title_medium(), style.colors.on_surface),
        );
    }
    job
}
