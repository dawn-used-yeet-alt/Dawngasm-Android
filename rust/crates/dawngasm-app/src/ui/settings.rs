//! Exact Rust port of `composeApp/.../SettingsScreen.kt` for BOTH mobile
//! (single-column stacked cards) and desktop (`wide_layout = true`, 2-column
//! card grid), matching the exact section order, theme swatch cards, toggle
//! switches, and controls of the latest Kotlin Multiplatform app.

use crate::icons::{draw_icon, Icon};
use crate::theme::{hex, TypeScale, VisualStyle};
use dawngasm_core::{AppTheme, AppUiState};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Sense, Stroke, Ui};

pub struct SettingsAction {
    pub set_theme: Option<AppTheme>,
    pub toggle_media_session: bool,
    pub toggle_inverse_scroll: bool,
    pub add_blocked_tag: Option<String>,
    pub remove_blocked_tag: Option<String>,
    pub clear_downloads: bool,
    pub clear_hotaudio: bool,
    pub clear_audiochan: bool,
    pub refresh_feed: bool,
    pub open_backup: bool,
    pub open_sync: bool,
    pub check_updates: bool,
}

impl Default for SettingsAction {
    fn default() -> Self {
        Self {
            set_theme: None,
            toggle_media_session: false,
            toggle_inverse_scroll: false,
            add_blocked_tag: None,
            remove_blocked_tag: None,
            clear_downloads: false,
            clear_hotaudio: false,
            clear_audiochan: false,
            refresh_feed: false,
            open_backup: false,
            open_sync: false,
            check_updates: false,
        }
    }
}

pub fn settings_screen(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    blocked_tag_input: &mut String,
    tag_suggestions: &[dawngasm_core::TagSuggestion],
    is_desktop: bool,
    wide_layout: bool,
) -> SettingsAction {
    let mut action = SettingsAction::default();
    let gap = if wide_layout { 16.0 } else { 12.0 };

    if wide_layout {
        let total_w = ui.available_width().max(480.0);
        let col_w = ((total_w - gap) * 0.5).max(220.0);

        // Row 0: Appearance & playback | Blocked tags
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_appearance_and_playback(ui, style, state, is_desktop, true, &mut action);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_blocked_tags(ui, style, state, blocked_tag_input, tag_suggestions, &mut action);
            });
        });

        ui.add_space(gap);

        // Row 1: Downloads | Host clearances
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_downloads(ui, style, state, &mut action);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_host_clearances(ui, style, state, &mut action);
            });
        });

        ui.add_space(gap);

        // Row 2: Cross-device sync | Encrypted backup
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_cross_device_sync(ui, style, &mut action);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_encrypted_backup(ui, style, &mut action);
            });
        });

        ui.add_space(gap);
        draw_about(ui, style, &mut action);
    } else {
        draw_appearance_and_playback(ui, style, state, is_desktop, false, &mut action);
        ui.add_space(gap);
        draw_blocked_tags(ui, style, state, blocked_tag_input, tag_suggestions, &mut action);
        ui.add_space(gap);
        draw_downloads(ui, style, state, &mut action);
        ui.add_space(gap);
        draw_host_clearances(ui, style, state, &mut action);
        ui.add_space(gap);
        draw_cross_device_sync(ui, style, &mut action);
        ui.add_space(gap);
        draw_encrypted_backup(ui, style, &mut action);
        ui.add_space(gap);
        draw_about(ui, style, &mut action);
    }

    action
}

fn draw_appearance_and_playback(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    is_desktop: bool,
    wide_layout: bool,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, Icon::Palette, "Appearance & playback", |ui| {
        let total_w = ui.available_width();
        let card_gap = 8.0;
        let opt_w = ((total_w - card_gap) * 0.5).max(110.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, option) in [AppTheme::Pink, AppTheme::Saikou].into_iter().enumerate() {
                if i > 0 {
                    ui.add_space(card_gap);
                }
                let selected = state.theme == option;
                let (label, short_desc) = match option {
                    AppTheme::Pink => ("Classic Pink", "Material 3"),
                    AppTheme::Saikou => ("Saikou", "Charcoal & pink"),
                };
                if theme_option_card(ui, style, option, label, short_desc, selected, wide_layout, opt_w) {
                    action.set_theme = Some(option);
                }
            }
        });

        section_hairline(ui, style);

        let media_desc = if state.media_session_service_enabled {
            "Enabled · Background & lock screen"
        } else {
            "Disabled · Foreground only"
        };
        if switch_row(
            ui,
            style,
            "media_session",
            "Media session service",
            media_desc,
            state.media_session_service_enabled,
        ) {
            action.toggle_media_session = true;
        }

        if is_desktop {
            section_hairline(ui, style);
            let inv_desc = if state.inverse_desktop_scroll {
                "Natural scrolling reversed"
            } else {
                "Standard mouse wheel direction"
            };
            if switch_row(
                ui,
                style,
                "inverse_scroll",
                "Invert scroll direction",
                inv_desc,
                state.inverse_desktop_scroll,
            ) {
                action.toggle_inverse_scroll = true;
            }
        }
    });
}

fn draw_blocked_tags(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    blocked_tag_input: &mut String,
    tag_suggestions: &[dawngasm_core::TagSuggestion],
    action: &mut SettingsAction,
) {
    settings_card(ui, style, Icon::Tag, "Blocked tags", |ui| {
        ui.label(
            egui::RichText::new("Posts carrying these tags are hidden by the index.")
                .font(TypeScale::body_small())
                .color(style.colors.on_surface_variant),
        );
        ui.add_space(10.0);

        if !state.blocked_tags.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for tag in &state.blocked_tags {
                    let chip_label = format!("  {tag}  ×  ");
                    let chip = egui::Button::new(
                        egui::RichText::new(chip_label)
                            .font(TypeScale::label_large())
                            .color(style.colors.on_primary_container),
                    )
                    .corner_radius(CornerRadius::same(16))
                    .fill(style.colors.primary_container)
                    .stroke(Stroke::NONE)
                    .min_size(vec2(0.0, 32.0));
                    if ui.add(chip).clicked() {
                        action.remove_blocked_tag = Some(tag.clone());
                    }
                }
            });
            ui.add_space(10.0);
        }

        let avail = ui.available_width();
        let add_w = 72.0;
        let btn_gap = 8.0;
        let input_w = (avail - add_w - btn_gap).max(100.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let resp = pill_text_input(ui, style, blocked_tag_input, "Type a tag, e.g. incest", input_w);
            ui.add_space(btn_gap);
            let add_clicked = primary_pill_button(ui, style, "Add", add_w);
            if add_clicked || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                let t = blocked_tag_input.trim().to_string();
                if !t.is_empty() {
                    action.add_blocked_tag = Some(t);
                    blocked_tag_input.clear();
                }
            }
        });

        if !tag_suggestions.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for s in tag_suggestions.iter().take(6) {
                    let label = if s.count > 0 {
                        format!("+ {} ({})", s.tag, dawngasm_core::compact_score(s.count))
                    } else {
                        format!("+ {}", s.tag)
                    };
                    let chip = egui::Button::new(
                        egui::RichText::new(label)
                            .font(TypeScale::label_medium())
                            .color(style.colors.on_secondary_container),
                    )
                    .corner_radius(CornerRadius::same(14))
                    .fill(style.colors.secondary_container)
                    .stroke(Stroke::new(1.0_f32, style.colors.outline_variant))
                    .min_size(vec2(0.0, 28.0));
                    if ui.add(chip).clicked() {
                        action.add_blocked_tag = Some(s.tag.clone());
                        blocked_tag_input.clear();
                    }
                }
            });
        }
    });
}

fn draw_downloads(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, Icon::FolderOpen, "Downloads", |ui| {
        ui.label(
            egui::RichText::new("Downloads are written here with the system document picker.")
                .font(TypeScale::body_small())
                .color(style.colors.on_surface_variant),
        );
        ui.add_space(10.0);

        let pill_w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(pill_w, 44.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(22), style.colors.surface_container_high);
        draw_icon(
            ui.painter(),
            Icon::FolderOpen,
            pos2(rect.left() + 22.0, rect.center().y),
            18.0,
            style.colors.primary,
        );
        let label = if state.download_folder_label.is_empty() {
            "App storage (Music/Dawngasm)"
        } else {
            &state.download_folder_label
        };
        ui.painter().text(
            pos2(rect.left() + 42.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            TypeScale::body_medium(),
            style.colors.on_surface,
        );

        ui.add_space(10.0);
        let _ = primary_pill_button(ui, style, "Choose folder", 142.0);
        ui.add_space(8.0);
        if outlined_pill_button(ui, style, Some(Icon::Delete), "Remove downloaded entries") {
            action.clear_downloads = true;
        }
    });
}

fn draw_host_clearances(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, Icon::Lock, "Host clearances", |ui| {
        if clearance_row(ui, style, "Hotaudio", state.hotaudio_connected) {
            action.clear_hotaudio = true;
        }
        section_hairline(ui, style);
        if clearance_row(ui, style, "Audiochan", state.audiochan_connected) {
            action.clear_audiochan = true;
        }
    });
}

fn clearance_row(ui: &mut Ui, style: &VisualStyle, host: &str, connected: bool) -> bool {
    let mut cleared = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let status = if connected {
            "Connected"
        } else {
            "Not connected"
        };
        let btn_w = if connected { 74.0 } else { 0.0 };
        let text_w = (ui.available_width() - btn_w - if connected { 8.0 } else { 0.0 }).max(80.0);
        ui.allocate_ui_with_layout(
            vec2(text_w, 34.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(
                    egui::RichText::new(host)
                        .font(TypeScale::body_medium())
                        .color(style.colors.on_surface),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(status)
                        .font(TypeScale::label_medium())
                        .color(if connected {
                            style.colors.primary
                        } else {
                            style.colors.on_surface_variant
                        }),
                );
            },
        );
        if connected {
            ui.add_space(8.0);
            if mini_outlined_button(ui, style, "Clear", btn_w) {
                cleared = true;
            }
        }
    });
    cleared
}

fn mini_outlined_button(ui: &mut Ui, style: &VisualStyle, label: &str, width: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    let bg = if resp.hovered() {
        style.colors.on_surface.linear_multiply(0.06)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(16), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(1.0_f32, style.colors.outline),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        TypeScale::label_medium(),
        style.colors.on_surface,
    );
    resp.clicked()
}

fn draw_cross_device_sync(ui: &mut Ui, style: &VisualStyle, action: &mut SettingsAction) {
    settings_card(ui, style, Icon::Sync, "Cross-device sync", |ui| {
        ui.label(
            egui::RichText::new("Zero-knowledge sync via GitHub Gist or WebDAV with LWW CRDT merge.")
                .font(TypeScale::body_small())
                .color(style.colors.on_surface_variant),
        );
        ui.add_space(12.0);
        if outlined_pill_button(ui, style, Some(Icon::Sync), "Configure sync") {
            action.open_sync = true;
        }
    });
}

fn draw_encrypted_backup(ui: &mut Ui, style: &VisualStyle, action: &mut SettingsAction) {
    settings_card(ui, style, Icon::Lock, "Encrypted backup", |ui| {
        ui.label(
            egui::RichText::new("Export or import DAWNGASM-ENC-V1 archives (Argon2id + XChaCha20-Poly1305).")
                .font(TypeScale::body_small())
                .color(style.colors.on_surface_variant),
        );
        ui.add_space(12.0);
        if outlined_pill_button(ui, style, Some(Icon::Lock), "Manage backup") {
            action.open_backup = true;
        }
    });
}

fn draw_about(ui: &mut Ui, style: &VisualStyle, action: &mut SettingsAction) {
    settings_card(ui, style, Icon::Info, "About", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Dawngasm v2.4.0 · Pure Rust")
                    .font(TypeScale::body_medium())
                    .color(style.colors.on_surface_variant),
            );
            ui.add_space(12.0);
            if outlined_pill_button(ui, style, None, "Check for updates") {
                action.check_updates = true;
            }
            ui.add_space(8.0);
            if outlined_pill_button(ui, style, None, "Refresh feed") {
                action.refresh_feed = true;
            }
        });
    });
}

fn settings_card(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Icon,
    title: &str,
    content: impl FnOnce(&mut Ui),
) {
    let w = ui.available_width();
    let frame = egui::Frame::NONE
        .fill(style.colors.surface_container_low)
        .corner_radius(CornerRadius::same(28))
        .stroke(if style.is_prototype {
            Stroke::new(1.0_f32, style.border_subtle)
        } else {
            Stroke::NONE
        })
        .inner_margin(egui::Margin::symmetric(18, 16));
    frame.show(ui, |ui| {
        ui.set_min_width((w - 36.0).max(160.0));
        ui.set_max_width((w - 36.0).max(160.0));
        ui.horizontal(|ui| {
            let (badge, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
            ui.painter()
                .circle_filled(badge.center(), 19.0, style.colors.primary_container);
            draw_icon(
                ui.painter(),
                icon,
                badge.center(),
                18.0,
                style.colors.on_primary_container,
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(title)
                    .font(TypeScale::title_medium())
                    .color(style.colors.on_surface),
            );
        });
        ui.add_space(10.0);
        content(ui);
    });
}

fn theme_option_card(
    ui: &mut Ui,
    style: &VisualStyle,
    option: AppTheme,
    label: &str,
    desc: &str,
    selected: bool,
    wide_layout: bool,
    width: f32,
) -> bool {
    let h = 62.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    // Press-scale spring for expressive M3 feel (stops repainting when settled).
    let dt = ui.input(|i| i.stable_dt);
    let scale_id = egui::Id::new(("theme_opt_scale", option as u8));
    let mut scale_anim = ui
        .ctx()
        .data_mut(|d| d.get_temp::<crate::anim::SpringValue>(scale_id))
        .unwrap_or_else(|| crate::anim::SpringValue::new(1.0));
    let target_scale = if resp.is_pointer_button_down_on() {
        0.965
    } else {
        1.0
    };
    if scale_anim.value != target_scale || scale_anim.velocity != 0.0 {
        if scale_anim.animate_to(target_scale, crate::anim::SpringSpec::CARD_PRESS, dt) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(scale_id, scale_anim));
    }
    let rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale_anim.value);

    let bg = if selected {
        style.colors.surface_container_high
    } else {
        style.colors.surface_container
    };
    let border_col = if selected {
        style.colors.primary
    } else if style.is_prototype {
        style.border_subtle
    } else {
        style.colors.outline_variant.linear_multiply(0.5)
    };
    let border_w = if selected { 1.5_f32 } else { 1.0_f32 };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(border_w, border_col),
        egui::StrokeKind::Inside,
    );

    // ThemeSwatch (two-tone circle matching SettingsScreen.kt)
    let sw_center = pos2(rect.left() + 26.0, rect.center().y);
    let (sw_bg, sw_accent) = match option {
        AppTheme::Pink => (hex(0xFFF0F3), hex(0xB01E5B)),
        AppTheme::Saikou => (hex(0x0E0C0C), hex(0xF58FBA)),
    };
    painter.circle_filled(sw_center, 13.0, sw_bg);
    painter.circle_filled(pos2(sw_center.x + 4.0, sw_center.y - 3.0), 6.0, sw_accent);
    painter.circle_stroke(sw_center, 13.0, Stroke::new(1.0_f32, style.colors.outline_variant));

    let text_x = rect.left() + 48.0;
    painter.text(
        pos2(text_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        label,
        TypeScale::title_small(),
        style.colors.on_surface,
    );
    painter.text(
        pos2(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        desc,
        TypeScale::body_small(),
        style.colors.on_surface_variant,
    );

    if selected && wide_layout && width > 180.0 {
        let badge_galley = painter.layout_no_wrap(
            "Active".to_string(),
            egui::FontId::proportional(11.0),
            style.colors.on_primary,
        );
        let bw = badge_galley.size().x + 14.0;
        let bh = 20.0;
        let brect = egui::Rect::from_center_size(
            pos2(rect.right() - bw * 0.5 - 10.0, rect.center().y),
            vec2(bw, bh),
        );
        painter.rect_filled(brect, CornerRadius::same(10), style.colors.primary);
        painter.galley(
            brect.center() - badge_galley.size() * 0.5,
            badge_galley,
            style.colors.on_primary,
        );
    }

    resp.clicked()
}

fn switch_row(
    ui: &mut Ui,
    style: &VisualStyle,
    id_key: &str,
    title: &str,
    subtitle: &str,
    checked: bool,
) -> bool {
    let w = ui.available_width();
    let h = 44.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());

    // Expressive spring slide + thumb morph (0 CPU when settled).
    let dt = ui.input(|i| i.stable_dt);
    let anim_id = egui::Id::new(("m3_switch", id_key));
    let target = if checked { 1.0 } else { 0.0 };
    let mut anim = ui
        .ctx()
        .data_mut(|d| d.get_temp::<crate::anim::SpringValue>(anim_id))
        .unwrap_or_else(|| crate::anim::SpringValue::new(target));
    if anim.value != target || anim.velocity != 0.0 {
        if anim.animate_to(target, crate::anim::SpringSpec::new(0.65, 300.0), dt) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(anim_id, anim));
    }
    let t = anim.value.clamp(0.0, 1.0);

    let painter = ui.painter();
    painter.text(
        pos2(rect.left(), rect.center().y - 8.5),
        Align2::LEFT_CENTER,
        title,
        TypeScale::body_medium(),
        style.colors.on_surface,
    );
    painter.text(
        pos2(rect.left(), rect.center().y + 9.5),
        Align2::LEFT_CENTER,
        subtitle,
        TypeScale::body_small(),
        style.colors.on_surface_variant,
    );

    let track_rect = egui::Rect::from_center_size(
        pos2(rect.right() - 26.0, rect.center().y),
        vec2(48.0, 28.0),
    );
    let track_bg = crate::anim::lerp_color(
        style.colors.surface_container_highest,
        style.colors.primary,
        t,
    );
    painter.rect_filled(track_rect, CornerRadius::same(14), track_bg);
    if t < 0.99 {
        let border_col = crate::anim::lerp_color(
            style.colors.outline,
            Color32::TRANSPARENT,
            t,
        );
        painter.rect_stroke(
            track_rect,
            CornerRadius::same(14),
            Stroke::new(1.5_f32, border_col),
            egui::StrokeKind::Inside,
        );
    }
    let knob_x = (track_rect.left() + 14.0) + (track_rect.width() - 28.0) * anim.value.clamp(-0.08, 1.08);
    let knob_r = 7.5 + 3.0 * t + if resp.is_pointer_button_down_on() { 1.5 } else { 0.0 };
    let knob_col = crate::anim::lerp_color(style.colors.outline, style.colors.on_primary, t);
    painter.circle_filled(pos2(knob_x, track_rect.center().y), knob_r, knob_col);

    resp.clicked()
}

fn section_hairline(ui: &mut Ui, style: &VisualStyle) {
    ui.add_space(10.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(
        line,
        0.0,
        style.colors.outline_variant.linear_multiply(0.55),
    );
    ui.add_space(10.0);
}

fn pill_text_input(
    ui: &mut Ui,
    style: &VisualStyle,
    text: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    egui::Frame::NONE
        .fill(Color32::TRANSPARENT)
        .corner_radius(CornerRadius::same(22))
        .stroke(Stroke::new(1.0_f32, style.colors.outline))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width((width - 28.0).max(60.0));
            ui.set_max_width((width - 28.0).max(60.0));
            ui.add(
                egui::TextEdit::singleline(text)
                    .frame(false)
                    .clip_text(true)
                    .font(TypeScale::body_medium())
                    .text_color(style.colors.on_surface)
                    .hint_text(
                        egui::RichText::new(hint)
                            .font(TypeScale::body_medium())
                            .color(style.colors.on_surface_variant),
                    )
                    .desired_width((width - 28.0).max(60.0)),
            )
        })
        .inner
}

fn primary_pill_button(ui: &mut Ui, style: &VisualStyle, label: &str, min_w: f32) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.on_primary);
    let w = (galley.size().x + 36.0).max(min_w).min(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
    let fill = if resp.hovered() {
        crate::anim::lerp_color(style.colors.primary, style.colors.on_primary, 0.08)
    } else {
        style.colors.primary
    };
    ui.painter().rect_filled(rect, CornerRadius::same(20), fill);
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        style.colors.on_primary,
    );
    resp.clicked()
}

fn outlined_pill_button(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Option<Icon>,
    label: &str,
) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.on_surface);
    let icon_space = if icon.is_some() { 24.0 } else { 0.0 };
    let w = (galley.size().x + icon_space + 32.0).min(ui.available_width()).max(96.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
    let bg = if resp.hovered() {
        style.colors.on_surface.linear_multiply(0.06)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(20), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0_f32, style.colors.outline),
        egui::StrokeKind::Inside,
    );
    let total_w = icon_space + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    if let Some(ic) = icon {
        draw_icon(
            ui.painter(),
            ic,
            pos2(start_x + 8.0, rect.center().y),
            16.0,
            style.colors.on_surface,
        );
    }
    ui.painter().galley(
        pos2(start_x + icon_space, rect.center().y - galley.size().y * 0.5),
        galley,
        style.colors.on_surface,
    );
    resp.clicked()
}
