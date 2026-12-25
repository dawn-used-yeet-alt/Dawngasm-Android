//! Settings screen matching Dawngasm's grouped card layout and options,
//! strictly bounded to the viewport width so text wraps cleanly and trailing
//! controls never overflow off-screen on narrow phones.

use crate::icons::{draw_icon, Icon};
use crate::theme::{CardGroupPosition, Dimens, TypeScale, VisualStyle};
use dawngasm_core::{AppTheme, AppUiState};
use egui::{vec2, CornerRadius, Stroke, Ui};

pub struct SettingsAction {
    pub set_theme: Option<AppTheme>,
    pub toggle_media_session: bool,
    pub toggle_inverse_scroll: bool,
    pub add_blocked_tag: Option<String>,
    pub remove_blocked_tag: Option<String>,
    pub clear_downloads: bool,
    pub refresh_feed: bool,
    pub open_backup: bool,
    pub open_sync: bool,
    pub check_updates: bool,
}

pub fn settings_screen(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    blocked_tag_input: &mut String,
) -> SettingsAction {
    let mut action = SettingsAction {
        set_theme: None,
        toggle_media_session: false,
        toggle_inverse_scroll: false,
        add_blocked_tag: None,
        remove_blocked_tag: None,
        clear_downloads: false,
        refresh_feed: false,
        open_backup: false,
        open_sync: false,
        check_updates: false,
    };

    section_header(ui, style, "Appearance");
    for (i, theme) in AppTheme::ALL.into_iter().enumerate() {
        let pos = CardGroupPosition::for_index(i, AppTheme::ALL.len());
        let selected = state.theme == theme;
        card_frame(ui, style, pos, selected, |ui| {
            let text_w = (ui.available_width() - 28.0 - 32.0 - 16.0).max(80.0);
            ui.horizontal(|ui| {
                let (icon_r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
                draw_icon(
                    ui.painter(),
                    Icon::Palette,
                    icon_r.center(),
                    20.0,
                    if selected {
                        style.colors.primary
                    } else {
                        style.colors.on_surface_variant
                    },
                );
                ui.add_space(6.0);
                ui.allocate_ui_with_layout(
                    vec2(text_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_max_width(text_w);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(theme.label())
                                    .font(TypeScale::title_small())
                                    .color(style.colors.on_surface),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(theme.description())
                                    .font(TypeScale::body_small())
                                    .color(style.colors.on_surface_variant),
                            )
                            .wrap(),
                        );
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.radio(selected, "").clicked() {
                        action.set_theme = Some(theme);
                    }
                });
            });
        });
        ui.add_space(Dimens::CARD_CONNECTED_GAP);
    }

    ui.add_space(Dimens::CARD_GROUP_GAP);
    section_header(ui, style, "Blocked tags");
    card_frame(ui, style, CardGroupPosition::Standalone, false, |ui| {
        let input_w = (ui.available_width() - 64.0).max(100.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(blocked_tag_input)
                    .hint_text("Add tag to hide (e.g. incest)")
                    .desired_width(input_w),
            );
            if ui.button("Add").clicked() {
                let t = blocked_tag_input.trim().to_string();
                if !t.is_empty() {
                    action.add_blocked_tag = Some(t);
                    blocked_tag_input.clear();
                }
            }
        });
        if !state.blocked_tags.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for tag in &state.blocked_tags {
                    let chip = egui::Button::new(format!("[{tag}] ×"))
                        .corner_radius(CornerRadius::same(14))
                        .fill(style.colors.surface_container_highest);
                    if ui.add(chip).clicked() {
                        action.remove_blocked_tag = Some(tag.clone());
                    }
                }
            });
        }
    });

    ui.add_space(Dimens::CARD_GROUP_GAP);
    section_header(ui, style, "Playback & Controls");
    card_frame(ui, style, CardGroupPosition::First, false, |ui| {
        let mut enabled = state.media_session_service_enabled;
        ui.horizontal_wrapped(|ui| {
            if ui
                .checkbox(&mut enabled, "System media controls & notification session")
                .changed()
            {
                action.toggle_media_session = true;
            }
        });
    });
    ui.add_space(Dimens::CARD_CONNECTED_GAP);
    card_frame(ui, style, CardGroupPosition::Last, false, |ui| {
        let mut inv = state.inverse_desktop_scroll;
        ui.horizontal_wrapped(|ui| {
            if ui
                .checkbox(&mut inv, "Inverse desktop scroll direction")
                .changed()
            {
                action.toggle_inverse_scroll = true;
            }
        });
    });

    ui.add_space(Dimens::CARD_GROUP_GAP);
    section_header(ui, style, "Downloads");
    card_frame(ui, style, CardGroupPosition::Standalone, false, |ui| {
        if action_row(
            ui,
            style,
            Icon::FolderOpen,
            style.colors.on_surface_variant,
            "Download folder",
            &state.download_folder_label,
            "Clear all",
        ) {
            action.clear_downloads = true;
        }
    });

    ui.add_space(Dimens::CARD_GROUP_GAP);
    section_header(ui, style, "Host clearance & Sync");
    card_frame(ui, style, CardGroupPosition::First, false, |ui| {
        let status = format!(
            "Hotaudio: {} · Audiochan: {}",
            if state.hotaudio_connected { "Connected" } else { "Not connected" },
            if state.audiochan_connected { "Connected" } else { "Not connected" }
        );
        let text_w = (ui.available_width() - 34.0).max(80.0);
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
            draw_icon(ui.painter(), Icon::Lock, ir.center(), 20.0, style.colors.on_surface_variant);
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(
                vec2(text_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(text_w);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new("Cloudflare clearance")
                                .font(TypeScale::title_small())
                                .color(style.colors.on_surface),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(status)
                                .font(TypeScale::body_small())
                                .color(style.colors.on_surface_variant),
                        )
                        .wrap(),
                    );
                },
            );
        });
    });
    ui.add_space(Dimens::CARD_CONNECTED_GAP);
    card_frame(ui, style, CardGroupPosition::Middle, false, |ui| {
        if action_row(
            ui,
            style,
            Icon::Sync,
            style.colors.on_surface_variant,
            "Encrypted Backup",
            "Argon2id + XChaCha20-Poly1305 (DGE1)",
            "Manage",
        ) {
            action.open_backup = true;
        }
    });
    ui.add_space(Dimens::CARD_CONNECTED_GAP);
    card_frame(ui, style, CardGroupPosition::Last, false, |ui| {
        if action_row(
            ui,
            style,
            Icon::Sync,
            style.colors.primary,
            "Cloud Sync",
            "GitHub Gist / WebDAV",
            "Configure",
        ) {
            action.open_sync = true;
        }
    });

    ui.add_space(Dimens::CARD_GROUP_GAP);
    section_header(ui, style, "About");
    card_frame(ui, style, CardGroupPosition::Standalone, false, |ui| {
        let text_w = (ui.available_width() - 34.0).max(80.0);
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
            draw_icon(ui.painter(), Icon::Info, ir.center(), 20.0, style.colors.primary);
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(
                vec2(text_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(text_w);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new("Dawngasm 2.4.0 (Rust Native)")
                                .font(TypeScale::title_small())
                                .color(style.colors.on_surface),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new("GPU-accelerated build · Windows, Linux, macOS, iOS, Android")
                                .font(TypeScale::body_small())
                                .color(style.colors.on_surface_variant),
                        )
                        .wrap(),
                    );
                },
            );
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Refresh feed").clicked() {
                action.refresh_feed = true;
            }
            if ui.button("Check updates").clicked() {
                action.check_updates = true;
            }
        });
    });

    action
}

#[allow(clippy::too_many_arguments)]
fn action_row(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Icon,
    icon_color: egui::Color32,
    title: &str,
    subtitle: &str,
    button_label: &str,
) -> bool {
    let mut clicked = false;
    let btn_reserve = 88.0;
    let text_w = (ui.available_width() - 32.0 - btn_reserve).max(70.0);
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
        draw_icon(ui.painter(), icon, ir.center(), 20.0, icon_color);
        ui.add_space(6.0);
        ui.allocate_ui_with_layout(
            vec2(text_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_max_width(text_w);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(title)
                            .font(TypeScale::title_small())
                            .color(style.colors.on_surface),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(subtitle)
                            .font(TypeScale::body_small())
                            .color(style.colors.on_surface_variant),
                    )
                    .wrap(),
                );
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(button_label).clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

fn section_header(ui: &mut Ui, style: &VisualStyle, title: &str) {
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(title)
            .font(TypeScale::label_large())
            .color(style.colors.primary),
    );
    ui.add_space(6.0);
}

fn card_frame(
    ui: &mut Ui,
    style: &VisualStyle,
    pos: CardGroupPosition,
    highlighted: bool,
    content: impl FnOnce(&mut Ui),
) {
    let rounding = pos.rounding();
    let stroke = if highlighted {
        Stroke::new(1.5_f32, style.colors.primary)
    } else if style.is_prototype {
        Stroke::new(1.0_f32, style.border_subtle)
    } else {
        Stroke::NONE
    };
    let outer_w = ui.available_width();
    egui::Frame::NONE
        .fill(style.colors.surface_container_low)
        .corner_radius(rounding)
        .stroke(stroke)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            let inner_w = (outer_w - 32.0).max(120.0);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            content(ui);
        });
}
