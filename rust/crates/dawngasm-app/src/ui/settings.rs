//! Exact 1-to-1 Rust port of `SettingsScreen.kt` matching `settings.png`:
//! standalone 28dp rounded cards, 40dp circular primaryContainer icon badge,
//! bold title, subtitle description, thin divider, and pill controls.

use crate::icons::{draw_icon, Icon};
use crate::theme::{TypeScale, VisualStyle};
use dawngasm_core::{AppTheme, AppUiState};
use egui::{vec2, Color32, CornerRadius, Stroke, Ui};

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

    // 1. Blocked tags (exact top card in settings.png)
    settings_card(
        ui,
        style,
        Icon::Tag,
        "Blocked tags",
        "Posts carrying these tags are hidden by the index.",
        |ui| {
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
            let w = ui.available_width();
            let resp = pill_text_input(ui, style, blocked_tag_input, "Type a tag, e.g. incest", w);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let t = blocked_tag_input.trim().to_string();
                if !t.is_empty() {
                    action.add_blocked_tag = Some(t);
                    blocked_tag_input.clear();
                }
            }
        },
    );

    ui.add_space(14.0);

    // 2. Download location (exact second card in settings.png)
    settings_card(
        ui,
        style,
        Icon::FolderOpen,
        "Download location",
        "Downloads are written here with the system document picker.",
        |ui| {
            let pill_w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(pill_w, 46.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(23), style.colors.surface_container_high);
            draw_icon(
                ui.painter(),
                Icon::FolderOpen,
                egui::pos2(rect.left() + 24.0, rect.center().y),
                19.0,
                style.colors.primary,
            );
            ui.painter().text(
                egui::pos2(rect.left() + 44.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                &state.download_folder_label,
                TypeScale::body_medium(),
                style.colors.on_surface,
            );
            ui.add_space(12.0);
            if primary_pill_button(ui, style, "Choose folder", 148.0) {
                action.refresh_feed = false;
            }
        },
    );

    ui.add_space(14.0);

    // 3. Downloaded entries (exact third card in settings.png)
    settings_card(
        ui,
        style,
        Icon::Delete,
        "Downloaded entries",
        "Remove the library entries. Files already on disk are left alone.",
        |ui| {
            if outlined_pill_button(ui, style, Some(Icon::Delete), "Remove downloaded entries") {
                action.clear_downloads = true;
            }
        },
    );

    ui.add_space(14.0);

    // 4. Appearance (Classic Pink / Saikou switcher)
    settings_card(
        ui,
        style,
        Icon::Palette,
        "Theme",
        "Choose between Classic Pink and Saikou.",
        |ui| {
            for (i, theme) in AppTheme::ALL.into_iter().enumerate() {
                if i > 0 {
                    ui.add_space(8.0);
                }
                let selected = state.theme == theme;
                let border = if selected {
                    Stroke::new(1.5_f32, style.colors.primary)
                } else {
                    Stroke::new(1.0_f32, style.colors.outline_variant)
                };
                let bg = if selected {
                    style.colors.primary_container.linear_multiply(0.35)
                } else {
                    style.colors.surface_container
                };
                let w = ui.available_width();
                let resp = egui::Frame::NONE
                    .fill(bg)
                    .corner_radius(CornerRadius::same(18))
                    .stroke(border)
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_min_width((w - 28.0).max(80.0));
                        ui.set_max_width((w - 28.0).max(80.0));
                        ui.horizontal(|ui| {
                            let tw = (ui.available_width() - 32.0).max(60.0);
                            ui.allocate_ui_with_layout(
                                vec2(tw, 0.0),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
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
                    })
                    .response;
                if resp.clicked() {
                    action.set_theme = Some(theme);
                }
            }
        },
    );

    ui.add_space(14.0);

    // 5. Playback & Controls
    settings_card(
        ui,
        style,
        Icon::Settings,
        "Playback & controls",
        "Media session controls and desktop scrolling preferences.",
        |ui| {
            let mut enabled = state.media_session_service_enabled;
            if ui
                .checkbox(&mut enabled, "System media controls & notification session")
                .changed()
            {
                action.toggle_media_session = true;
            }
            ui.add_space(6.0);
            let mut inv = state.inverse_desktop_scroll;
            if ui
                .checkbox(&mut inv, "Inverse desktop scroll direction")
                .changed()
            {
                action.toggle_inverse_scroll = true;
            }
        },
    );

    ui.add_space(14.0);

    // 6. Host clearance
    settings_card(
        ui,
        style,
        Icon::Lock,
        "Host clearance",
        &format!(
            "Hotaudio: {} · Audiochan: {}",
            if state.hotaudio_connected { "Connected" } else { "Not connected" },
            if state.audiochan_connected { "Connected" } else { "Not connected" }
        ),
        |ui| {
            ui.horizontal(|ui| {
                let _ = outlined_pill_button(ui, style, None, "Hotaudio");
                ui.add_space(8.0);
                let _ = outlined_pill_button(ui, style, None, "Audiochan");
            });
        },
    );

    ui.add_space(14.0);

    // 7. Backup & Sync
    settings_card(
        ui,
        style,
        Icon::Sync,
        "Backup & sync",
        "End-to-end encrypted backups (Argon2id + XChaCha20-Poly1305) and cloud sync.",
        |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_pill_button(ui, style, "Encrypted backup", 156.0) {
                    action.open_backup = true;
                }
                ui.add_space(8.0);
                if outlined_pill_button(ui, style, None, "Configure sync") {
                    action.open_sync = true;
                }
            });
        },
    );

    ui.add_space(14.0);

    // 8. About & Updates
    settings_card(
        ui,
        style,
        Icon::Info,
        "About",
        "Dawngasm 2.4.0 · Pure Rust native build for Windows, Linux, macOS, iOS, and Android.",
        |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_pill_button(ui, style, "Check updates", 142.0) {
                    action.check_updates = true;
                }
                ui.add_space(8.0);
                if outlined_pill_button(ui, style, None, "Refresh feed") {
                    action.refresh_feed = true;
                }
            });
        },
    );

    action
}

fn settings_card(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Icon,
    title: &str,
    description: &str,
    content: impl FnOnce(&mut Ui),
) {
    let outer_w = ui.available_width();
    let stroke = if style.is_prototype {
        Stroke::new(1.0_f32, style.border_subtle)
    } else {
        Stroke::NONE
    };
    egui::Frame::NONE
        .fill(style.colors.surface_container_low)
        .corner_radius(CornerRadius::same(28))
        .stroke(stroke)
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            let inner_w = (outer_w - 40.0).max(120.0);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);

            // Header row: 40dp circular primaryContainer icon badge + bold title
            ui.horizontal(|ui| {
                let (badge_rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                ui.painter()
                    .circle_filled(badge_rect.center(), 20.0, style.colors.primary_container);
                draw_icon(
                    ui.painter(),
                    icon,
                    badge_rect.center(),
                    20.0,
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
            ui.add(
                egui::Label::new(
                    egui::RichText::new(description)
                        .font(TypeScale::body_medium())
                        .color(style.colors.on_surface_variant),
                )
                .wrap(),
            );

            // Subtle divider matching settings.png
            ui.add_space(12.0);
            let (div_rect, _) = ui.allocate_exact_size(vec2(inner_w, 1.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(div_rect, 0.0, style.colors.outline_variant.linear_multiply(0.55));
            ui.add_space(12.0);

            content(ui);
        });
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
        .corner_radius(CornerRadius::same(28))
        .stroke(Stroke::new(1.0_f32, style.colors.outline))
        .inner_margin(egui::Margin::symmetric(18, 13))
        .show(ui, |ui| {
            ui.set_min_width((width - 36.0).max(80.0));
            ui.set_max_width((width - 36.0).max(80.0));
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
}

fn primary_pill_button(ui: &mut Ui, style: &VisualStyle, label: &str, min_w: f32) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.on_primary);
    let w = (galley.size().x + 48.0).max(min_w).min(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 42.0), egui::Sense::click());
    let fill = if resp.hovered() {
        crate::anim::lerp_color(style.colors.primary, style.colors.on_primary, 0.08)
    } else {
        style.colors.primary
    };
    ui.painter().rect_filled(rect, CornerRadius::same(21), fill);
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
    let icon_space = if icon.is_some() { 26.0 } else { 0.0 };
    let w = (galley.size().x + icon_space + 36.0).min(ui.available_width()).max(110.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 42.0), egui::Sense::click());
    let bg = if resp.hovered() {
        style.colors.on_surface.linear_multiply(0.06)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(21), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(21),
        Stroke::new(1.0_f32, style.colors.outline),
        egui::StrokeKind::Inside,
    );
    let total_w = icon_space + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    if let Some(ic) = icon {
        draw_icon(
            ui.painter(),
            ic,
            egui::pos2(start_x + 9.0, rect.center().y),
            18.0,
            style.colors.on_surface,
        );
    }
    ui.painter().galley(
        egui::pos2(start_x + icon_space, rect.center().y - galley.size().y * 0.5),
        galley,
        style.colors.on_surface,
    );
    resp.clicked()
}
