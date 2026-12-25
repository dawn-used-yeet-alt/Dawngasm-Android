//! Exact Rust port of `MiniPlayer.kt` with spring slide-in/out visibility,
//! corner radius morph (`36dp <-> 28dp`), expandable height (`72dp <-> 148dp`),
//! drag-down collapse/dismiss with spring-back, and interactive seek bar.

use crate::anim::{SpringSpec, SpringValue};
use crate::icons::{draw_icon, Icon};
use crate::theme::{Dimens, TypeScale, VisualStyle};
use crate::ui::morphing_button::morphing_progress_icon_button;
use dawngasm_core::{format_duration, PlaybackProgress, PlayerUiState};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, CornerRadius, Sense, Stroke, Ui};

pub struct MiniPlayerAction {
    pub toggle_play_pause: bool,
    pub toggle_save: bool,
    pub next_track: bool,
    pub dismiss: bool,
    pub seek_ms: Option<i64>,
}

pub fn mini_player(
    ui: &mut Ui,
    style: &VisualStyle,
    player: &PlayerUiState,
    progress: &PlaybackProgress,
    is_saved: bool,
    expanded: &mut bool,
    container_rect: Rect,
) -> MiniPlayerAction {
    let mut action = MiniPlayerAction {
        toggle_play_pause: false,
        toggle_save: false,
        next_track: false,
        dismiss: false,
        seek_ms: None,
    };

    let dt = ui.input(|i| i.stable_dt);
    let visible_id = Id::new("mini_player_visibility");
    let expand_id = Id::new("mini_player_expand");
    let drag_id = Id::new("mini_player_drag_y");

    let target_vis = if player.current_track.is_some() { 1.0 } else { 0.0 };
    let mut vis: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(visible_id, SpringValue::new(target_vis)));
    let vis_spec = if target_vis > 0.5 {
        SpringSpec::LOW_BOUNCY_MED_LOW
    } else {
        SpringSpec::EXIT_SLIDE
    };
    if vis.animate_to(target_vis, vis_spec, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(visible_id, vis));

    if vis.value < 0.02 && player.current_track.is_none() {
        return action;
    }
    let Some(ref track) = player.current_track else {
        return action;
    };

    let mut exp: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(expand_id, SpringValue::new(if *expanded { 1.0 } else { 0.0 })));
    if exp.animate_to(if *expanded { 1.0 } else { 0.0 }, SpringSpec::SNAPPY_BOUNCY, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(expand_id, exp));

    let mut drag_y: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(drag_id, SpringValue::new(0.0)));

    let t_exp = exp.value.clamp(0.0, 1.0);
    let height = Dimens::MINI_PLAYER_HEIGHT + (Dimens::MINI_PLAYER_EXPANDED_HEIGHT - Dimens::MINI_PLAYER_HEIGHT) * t_exp;
    let corner_r = (Dimens::MINI_PLAYER_HEIGHT * 0.5)
        + (Dimens::CARD_CORNER_RADIUS_LARGE - Dimens::MINI_PLAYER_HEIGHT * 0.5) * t_exp;

    let screen = ui.ctx().screen_rect();
    let slide_offset = (1.0 - vis.value.clamp(0.0, 1.0)) * (height + 24.0) + drag_y.value.max(0.0);
    let left_x = screen.left().max(container_rect.left()) + Dimens::MINI_PLAYER_HORIZONTAL_MARGIN;
    let right_x = screen.right().min(container_rect.right()) - Dimens::MINI_PLAYER_HORIZONTAL_MARGIN;
    let card_rect = Rect::from_min_max(
        pos2(
            left_x,
            container_rect.bottom() - Dimens::MINI_PLAYER_BOTTOM_MARGIN - height + slide_offset,
        ),
        pos2(
            right_x.max(left_x + 220.0),
            container_rect.bottom() - Dimens::MINI_PLAYER_BOTTOM_MARGIN + slide_offset,
        ),
    );

    let bg_resp = ui.interact(card_rect, Id::new("mini_player_body"), Sense::click_and_drag());
    if bg_resp.dragged() {
        let dy = bg_resp.drag_delta().y;
        drag_y.value = (drag_y.value + dy).max(0.0);
        drag_y.velocity = 0.0;
        ui.ctx().request_repaint();
    } else if bg_resp.drag_stopped() {
        if drag_y.value > 40.0 {
            if *expanded {
                *expanded = false;
            } else {
                action.dismiss = true;
            }
            drag_y.value = 0.0;
            drag_y.velocity = 0.0;
        }
    } else if drag_y.animate_to(0.0, SpringSpec::LOW_BOUNCY_MED_LOW, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(drag_id, drag_y));

    if bg_resp.clicked() {
        *expanded = !*expanded;
    }

    let bg = if style.is_prototype {
        style.mini_player_bg
    } else {
        style.colors.surface_container_high
    };
    let rounding = CornerRadius::same(corner_r.max(0.0) as u8);
    let painter = ui.painter().clone();

    // Soft drop shadow
    let shadow_rect = card_rect.translate(vec2(0.0, 4.0));
    painter.rect_filled(
        shadow_rect,
        rounding,
        Color32::from_rgba_unmultiplied(0, 0, 0, if style.is_prototype { 110 } else { 55 }),
    );
    painter.rect_filled(card_rect, rounding, bg);
    if style.is_prototype {
        painter.rect_stroke(card_rect, rounding, Stroke::new(1.0_f32, style.mini_player_border), egui::StrokeKind::Inside);
    }

    // Collapsed / header row
    let row_rect = Rect::from_min_max(
        card_rect.min,
        pos2(card_rect.right(), card_rect.top() + Dimens::MINI_PLAYER_HEIGHT),
    );
    let text_right = row_rect.right() - Dimens::MINI_PLAYER_END_PADDING - 166.0;
    let text_left = row_rect.left() + Dimens::MINI_PLAYER_START_PADDING;
    let text_max_w = (text_right - text_left).max(60.0);

    let title_galley = painter.layout(
        track.title.clone(),
        TypeScale::title_small(),
        style.colors.on_surface,
        text_max_w,
    );
    let author_galley = painter.layout_no_wrap(
        track.display_author().to_string(),
        TypeScale::body_small(),
        style.colors.on_surface_variant,
    );
    let block_h = title_galley.size().y.min(20.0) + 2.0 + author_galley.size().y;
    let start_y = row_rect.center().y - block_h * 0.5;
    let title_clip = Rect::from_min_max(pos2(text_left, start_y), pos2(text_right, start_y + 20.0));
    painter
        .with_clip_rect(title_clip)
        .galley(pos2(text_left, start_y), title_galley, style.colors.on_surface);
    painter.galley(
        pos2(text_left, start_y + 21.0),
        author_galley,
        style.colors.on_surface_variant,
    );

    // Action buttons on trailing edge: Heart | Play/Pause (MorphingProgress) | Next
    let cy = row_rect.center().y;
    let next_center = pos2(row_rect.right() - Dimens::MINI_PLAYER_END_PADDING - 26.0, cy);
    let play_center = pos2(next_center.x - 26.0 - Dimens::MINI_PLAYER_ACTIONS_GAP - 23.0, cy);
    let heart_center = pos2(play_center.x - 23.0 - Dimens::MINI_PLAYER_ACTIONS_GAP - 23.0, cy);

    // Heart
    let h_rect = Rect::from_center_size(heart_center, vec2(Dimens::MINI_PLAYER_HEART_SIZE, Dimens::MINI_PLAYER_HEART_SIZE));
    let h_resp = ui.interact(h_rect, Id::new("mp_heart"), Sense::click());
    painter.circle_filled(
        heart_center,
        22.0,
        if is_saved {
            style.colors.primary_container
        } else {
            style.colors.surface_container_highest
        },
    );
    draw_icon(
        &painter,
        if is_saved { Icon::HeartFilled } else { Icon::Heart },
        heart_center,
        21.0,
        if is_saved {
            style.colors.primary
        } else {
            style.colors.on_surface_variant
        },
    );
    if h_resp.clicked() {
        action.toggle_save = true;
    }

    // Play / Pause with MorphingProgressIconButton ring!
    let p_rect = Rect::from_center_size(play_center, vec2(46.0, 46.0));
    let mut p_child = ui.new_child(egui::UiBuilder::new().max_rect(p_rect));
    let p_resp = morphing_progress_icon_button(
        &mut p_child,
        "mp_play_pause",
        if player.is_playing {
            Icon::Pause
        } else {
            Icon::Play
        },
        style.colors.on_primary,
        style.colors.surface_container_highest,
        style.colors.primary,
        style.colors.primary,
        progress.fraction(),
        player.is_loading,
        true,
    );
    if p_resp.clicked() {
        action.toggle_play_pause = true;
    }

    // Next
    let n_rect = Rect::from_center_size(next_center, vec2(Dimens::MINI_PLAYER_NEXT_SIZE, Dimens::MINI_PLAYER_NEXT_SIZE));
    let n_resp = ui.interact(n_rect, Id::new("mp_next"), Sense::click());
    painter.circle_filled(next_center, 25.0, style.colors.surface_container_highest);
    if style.is_prototype {
        painter.circle_stroke(next_center, 25.0, Stroke::new(1.0_f32, style.next_button_border));
    }
    draw_icon(&painter, Icon::SkipNext, next_center, 25.0, style.colors.on_surface);
    if n_resp.clicked() {
        action.next_track = true;
    }

    // Expanded controls: progress slider + timestamps + close button
    if t_exp > 0.25 {
        let alpha = ((t_exp - 0.25) / 0.75).clamp(0.0, 1.0);
        let pad_x = 20.0;
        let slider_y = card_rect.top() + Dimens::MINI_PLAYER_HEIGHT + 22.0;
        let slider_left = card_rect.left() + pad_x;
        let slider_right = card_rect.right() - pad_x;
        let slider_w = (slider_right - slider_left).max(40.0);
        let slider_rect = Rect::from_min_max(pos2(slider_left, slider_y - 12.0), pos2(slider_right, slider_y + 12.0));

        let s_resp = ui.interact(slider_rect, Id::new("mp_seek"), Sense::click_and_drag());
        let frac = progress.fraction();
        let track_h = 4.0;
        let track_rect = Rect::from_min_max(pos2(slider_left, slider_y - track_h * 0.5), pos2(slider_right, slider_y + track_h * 0.5));
        painter.rect_filled(track_rect, 2.0, style.colors.surface_container_highest.linear_multiply(alpha));

        let active_right = slider_left + slider_w * frac;
        let active_rect = Rect::from_min_max(pos2(slider_left, slider_y - track_h * 0.5), pos2(active_right, slider_y + track_h * 0.5));
        painter.rect_filled(active_rect, 2.0, style.colors.primary.linear_multiply(alpha));
        painter.circle_filled(pos2(active_right, slider_y), 7.0, style.colors.primary.linear_multiply(alpha));

        if (s_resp.clicked() || s_resp.dragged()) && progress.duration_ms > 0 {
            if let Some(pointer) = s_resp.interact_pointer_pos() {
                let new_frac = ((pointer.x - slider_left) / slider_w).clamp(0.0, 1.0);
                action.seek_ms = Some((new_frac * progress.duration_ms as f32) as i64);
            }
        }

        let time_y = slider_y + 20.0;
        let pos_str = format_duration(progress.position_ms);
        let dur_str = format_duration(progress.duration_ms);
        painter.text(
            pos2(slider_left, time_y),
            Align2::LEFT_CENTER,
            pos_str,
            TypeScale::label_medium(),
            style.colors.on_surface_variant.linear_multiply(alpha),
        );
        painter.text(
            pos2(slider_right - 40.0, time_y),
            Align2::RIGHT_CENTER,
            dur_str,
            TypeScale::label_medium(),
            style.colors.on_surface_variant.linear_multiply(alpha),
        );

        // Close/dismiss button
        let close_center = pos2(slider_right - 14.0, time_y);
        let c_rect = Rect::from_center_size(close_center, vec2(28.0, 28.0));
        let c_resp = ui.interact(c_rect, Id::new("mp_close"), Sense::click());
        draw_icon(
            &painter,
            Icon::Close,
            close_center,
            18.0,
            style.colors.on_surface_variant.linear_multiply(alpha),
        );
        if c_resp.clicked() {
            action.dismiss = true;
        }
    }

    action
}
