//! Exact Rust port of the Dawngasm Android/Desktop Settings screen matching
//! `SettingsScreen.kt` and the live v2.3.0 screenshots (`mnun3b.png`, `pd9afl.png`).

use crate::icons::{draw_icon, Icon};
use crate::theme::{hex, TypeScale, VisualStyle};
use dawngasm_core::{AppTheme, AppUiState, SyncBackendType, TagSuggestion};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, Ui};

#[derive(Default)]
pub struct SettingsAction {
    pub set_theme: Option<AppTheme>,
    pub toggle_media_session: bool,
    pub toggle_inverse_scroll: bool,
    pub toggle_auto_update: bool,
    pub add_blocked_tag: Option<String>,
    pub remove_blocked_tag: Option<String>,
    pub clear_downloads: bool,
    pub clear_hotaudio: bool,
    pub clear_audiochan: bool,
    pub verify_hotaudio: bool,
    pub verify_audiochan: bool,
    pub open_sync: bool,
    pub sync_now: bool,
    pub disable_sync: bool,
    pub set_sync_backend: Option<SyncBackendType>,
    pub open_backup: bool,
    pub export_backup: bool,
    pub import_backup: bool,
    pub copy_backup: bool,
    pub check_updates: bool,
    pub refresh_feed: bool,
    pub notify: Option<String>,
}

pub struct SettingsUiState<'a> {
    pub blocked_tag_input: &'a mut String,
    pub blocked_tags_expanded: &'a mut bool,
    pub tag_suggestions: &'a [TagSuggestion],
    pub backup_is_import: &'a mut bool,
    pub backup_password: &'a mut String,
    pub sync_backend: SyncBackendType,
    pub sync_enabled: bool,
    pub auto_update_enabled: bool,
}

pub fn settings_screen(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    ui_state: &mut SettingsUiState<'_>,
    is_desktop: bool,
    wide_layout: bool,
) -> SettingsAction {
    let mut action = SettingsAction::default();
    let gap = if wide_layout { 16.0 } else { 12.0 };

    if wide_layout {
        let total_w = ui.available_width().max(480.0);
        let col_w = ((total_w - gap) * 0.5).max(220.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_appearance_and_playback(ui, style, state, is_desktop, true, &mut action);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_blocked_tags(ui, style, state, ui_state, &mut action);
            });
        });

        ui.add_space(gap);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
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

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_cross_device_sync(ui, style, ui_state, &mut action);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                draw_encrypted_backup(ui, style, ui_state, &mut action);
            });
        });

        ui.add_space(gap);
        draw_about(ui, style, ui_state.auto_update_enabled, &mut action);
    } else {
        draw_appearance_and_playback(ui, style, state, is_desktop, false, &mut action);
        ui.add_space(gap);
        draw_blocked_tags(ui, style, state, ui_state, &mut action);
        ui.add_space(gap);
        draw_downloads(ui, style, state, &mut action);
        ui.add_space(gap);
        draw_host_clearances(ui, style, state, &mut action);
        ui.add_space(gap);
        draw_cross_device_sync(ui, style, ui_state, &mut action);
        ui.add_space(gap);
        draw_encrypted_backup(ui, style, ui_state, &mut action);
        ui.add_space(gap);
        draw_about(ui, style, ui_state.auto_update_enabled, &mut action);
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
    settings_card(ui, style, |ui| {
        card_header(ui, style, Icon::Palette, "Appearance & playback", None, None);
        ui.add_space(12.0);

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
                if theme_option_card(
                    ui,
                    style,
                    option,
                    label,
                    short_desc,
                    selected,
                    wide_layout,
                    opt_w,
                ) {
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
    ui_state: &mut SettingsUiState<'_>,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, |ui| {
        let count_str = state.blocked_tags.len().to_string();
        card_header(
            ui,
            style,
            Icon::Tag,
            "Blocked tags",
            Some("Hidden from feed and search."),
            Some(HeaderTrailing::Count(&count_str)),
        );
        ui.add_space(10.0);

        if !state.blocked_tags.is_empty() {
            let max_collapsed = 12usize;
            let show_all = *ui_state.blocked_tags_expanded || state.blocked_tags.len() <= max_collapsed;
            let visible = if show_all {
                state.blocked_tags.as_slice()
            } else {
                &state.blocked_tags[..max_collapsed]
            };
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for tag in visible {
                    if tag_chip(ui, style, tag) {
                        action.remove_blocked_tag = Some(tag.clone());
                    }
                }
                if state.blocked_tags.len() > max_collapsed {
                    let toggle_lbl = if *ui_state.blocked_tags_expanded {
                        "Show less  ^"
                    } else {
                        "Show more  v"
                    };
                    if outlined_small_chip(ui, style, toggle_lbl) {
                        *ui_state.blocked_tags_expanded = !*ui_state.blocked_tags_expanded;
                    }
                }
            });
            ui.add_space(10.0);
        }

        // Full-width pill input (matches mnun3b.png — press Enter or tap a suggestion).
        let w = ui.available_width();
        let resp = pill_text_input(
            ui,
            style,
            ui_state.blocked_tag_input,
            "Add tag, e.g. incest",
            w,
        );
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let t = ui_state.blocked_tag_input.trim().to_string();
            if !t.is_empty() {
                action.add_blocked_tag = Some(t);
                ui_state.blocked_tag_input.clear();
            }
        }

        if !ui_state.tag_suggestions.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for s in ui_state.tag_suggestions.iter().take(6) {
                    let label = if s.count > 0 {
                        format!("+ {} ({})", s.tag, dawngasm_core::compact_score(s.count))
                    } else {
                        format!("+ {}", s.tag)
                    };
                    if secondary_chip(ui, style, &label) {
                        action.add_blocked_tag = Some(s.tag.clone());
                        ui_state.blocked_tag_input.clear();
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
    settings_card(ui, style, |ui| {
        card_header(
            ui,
            style,
            Icon::FolderOpen,
            "Downloads",
            Some("Saved with the system document picker."),
            None,
        );
        ui.add_space(12.0);

        // Single inline row: [folder pill] [Choose]
        let avail = ui.available_width();
        let choose_w = 88.0;
        let row_gap = 8.0;
        let pill_w = (avail - choose_w - row_gap).max(120.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (rect, _) = ui.allocate_exact_size(vec2(pill_w, 40.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(20), style.colors.surface_container_high);
            draw_icon(
                ui.painter(),
                Icon::FolderOpen,
                pos2(rect.left() + 20.0, rect.center().y),
                17.0,
                style.colors.primary,
            );
            let label = if state.download_folder_label.is_empty() {
                "App storage (Music/Dawngasm)"
            } else {
                &state.download_folder_label
            };
            let mut job = egui::text::LayoutJob::default();
            job.wrap = egui::text::TextWrapping {
                max_width: (pill_w - 48.0).max(40.0),
                max_rows: 1,
                break_anywhere: false,
                overflow_character: Some('…'),
            };
            job.append(
                label,
                0.0,
                egui::TextFormat::simple(TypeScale::body_small(), style.colors.on_surface),
            );
            let g = ui.painter().layout_job(job);
            ui.painter().galley(
                pos2(rect.left() + 38.0, rect.center().y - g.size().y * 0.5),
                g,
                style.colors.on_surface,
            );

            ui.add_space(row_gap);
            if primary_pill_button(ui, style, "Choose", choose_w, 40.0) {
                action.notify = Some("System folder picker opens on Android/desktop".into());
            }
        });

        section_hairline(ui, style);

        // Single inline row: Downloaded entries / Removes library entries only | [trash Clear]
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let clear_w = 88.0;
            let text_w = (ui.available_width() - clear_w - 8.0).max(100.0);
            ui.allocate_ui_with_layout(
                vec2(text_w, 38.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.label(
                        egui::RichText::new("Downloaded entries")
                            .font(TypeScale::body_medium())
                            .color(style.colors.on_surface),
                    );
                    ui.label(
                        egui::RichText::new("Removes library entries only")
                            .font(TypeScale::body_small())
                            .color(style.colors.on_surface_variant),
                    );
                },
            );
            ui.add_space(8.0);
            if outlined_pill_button(ui, style, Some(Icon::Delete), "Clear", clear_w) {
                action.clear_downloads = true;
            }
        });
    });
}

fn draw_host_clearances(
    ui: &mut Ui,
    style: &VisualStyle,
    state: &AppUiState,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, |ui| {
        card_header(ui, style, Icon::Lock, "Host clearances", None, None);
        ui.add_space(10.0);
        if clearance_row(ui, style, "hotaudio", state.hotaudio_connected) {
            if state.hotaudio_connected {
                action.clear_hotaudio = true;
            } else {
                action.verify_hotaudio = true;
            }
        }
        section_hairline(ui, style);
        if clearance_row(ui, style, "audiochan", state.audiochan_connected) {
            if state.audiochan_connected {
                action.clear_audiochan = true;
            } else {
                action.verify_audiochan = true;
            }
        }
    });
}

fn clearance_row(ui: &mut Ui, style: &VisualStyle, host: &str, connected: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let btn_w = 78.0;
        let text_w = (ui.available_width() - btn_w - 8.0).max(100.0);
        ui.allocate_ui_with_layout(
            vec2(text_w, 38.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.label(
                    egui::RichText::new(host)
                        .font(TypeScale::body_medium())
                        .color(style.colors.on_surface),
                );
                ui.label(
                    egui::RichText::new(if connected {
                        "Clearance saved"
                    } else {
                        "No clearance saved"
                    })
                    .font(TypeScale::body_small())
                    .color(if connected {
                        style.colors.primary
                    } else {
                        style.colors.on_surface_variant
                    }),
                );
            },
        );
        ui.add_space(8.0);
        if connected {
            if outlined_pill_button(ui, style, None, "Clear", btn_w) {
                clicked = true;
            }
        } else if primary_pill_button(ui, style, "Verify", btn_w, 36.0) {
            clicked = true;
        }
    });
    clicked
}

fn draw_cross_device_sync(
    ui: &mut Ui,
    style: &VisualStyle,
    ui_state: &mut SettingsUiState<'_>,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, |ui| {
        let subtitle = if ui_state.sync_enabled {
            match ui_state.sync_backend {
                SyncBackendType::GitHubGist => "Enabled · GitHub Gist",
                SyncBackendType::WebDav => "Enabled · HTTP / WebDAV",
                SyncBackendType::None => "Not configured",
            }
        } else {
            "Not configured"
        };
        if card_header(
            ui,
            style,
            Icon::Sync,
            "Cross-device sync",
            Some(subtitle),
            Some(HeaderTrailing::TextLink("Configure")),
        ) {
            action.open_sync = true;
        }

        section_hairline(ui, style);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            let is_gist = ui_state.sync_backend == SyncBackendType::GitHubGist;
            if selectable_pill(ui, style, "GitHub Gist", is_gist) {
                action.set_sync_backend = Some(SyncBackendType::GitHubGist);
            }
            if selectable_pill(ui, style, "HTTP / WebDAV", !is_gist) {
                action.set_sync_backend = Some(SyncBackendType::WebDav);
            }
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if outlined_pill_button(ui, style, None, "Sync now", 104.0) {
                action.sync_now = true;
            }
            if ui_state.sync_enabled {
                ui.add_space(14.0);
                if text_link_button(ui, style, "Disable") {
                    action.disable_sync = true;
                }
            }
        });
    });
}

fn draw_encrypted_backup(
    ui: &mut Ui,
    style: &VisualStyle,
    ui_state: &mut SettingsUiState<'_>,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let seg_w = 122.0;
            let left_w = (ui.available_width() - seg_w - 8.0).max(120.0);
            ui.allocate_ui_with_layout(
                vec2(left_w, 40.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (badge, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                    ui.painter()
                        .circle_filled(badge.center(), 19.0, style.colors.primary_container);
                    draw_icon(
                        ui.painter(),
                        Icon::Lock,
                        badge.center(),
                        18.0,
                        style.colors.on_primary_container,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            egui::RichText::new("Encrypted backup")
                                .font(TypeScale::title_medium())
                                .color(style.colors.on_surface),
                        );
                        ui.label(
                            egui::RichText::new("Tracks, history & tags.")
                                .font(TypeScale::body_small())
                                .color(style.colors.on_surface_variant),
                        );
                    });
                },
            );
            ui.add_space(8.0);
            // Export | Import segmented pill toggle (exact match to pd9afl.png)
            let (seg_rect, _) = ui.allocate_exact_size(vec2(seg_w, 32.0), Sense::hover());
            ui.painter()
                .rect_filled(seg_rect, CornerRadius::same(16), style.colors.surface_container_high);
            let half = seg_w * 0.5;
            let exp_rect = Rect::from_min_size(seg_rect.min, vec2(half, 32.0));
            let imp_rect = Rect::from_min_size(pos2(seg_rect.left() + half, seg_rect.top()), vec2(half, 32.0));
            let exp_resp = ui.interact(exp_rect, egui::Id::new("bk_exp"), Sense::click());
            let imp_resp = ui.interact(imp_rect, egui::Id::new("bk_imp"), Sense::click());
            let active_rect = if *ui_state.backup_is_import { imp_rect } else { exp_rect };
            ui.painter()
                .rect_filled(active_rect.shrink(2.0), CornerRadius::same(14), style.colors.primary);
            ui.painter().text(
                exp_rect.center(),
                Align2::CENTER_CENTER,
                "Export",
                TypeScale::label_medium(),
                if !*ui_state.backup_is_import {
                    style.colors.on_primary
                } else {
                    style.colors.on_surface_variant
                },
            );
            ui.painter().text(
                imp_rect.center(),
                Align2::CENTER_CENTER,
                "Import",
                TypeScale::label_medium(),
                if *ui_state.backup_is_import {
                    style.colors.on_primary
                } else {
                    style.colors.on_surface_variant
                },
            );
            if exp_resp.clicked() {
                *ui_state.backup_is_import = false;
            }
            if imp_resp.clicked() {
                *ui_state.backup_is_import = true;
            }
        });

        ui.add_space(12.0);
        let w = ui.available_width();
        pill_text_input(ui, style, ui_state.backup_password, "Backup password", w);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let primary_lbl = if *ui_state.backup_is_import {
                "Import"
            } else {
                "Save file"
            };
            if primary_pill_button(ui, style, primary_lbl, 94.0, 38.0) {
                if *ui_state.backup_is_import {
                    action.import_backup = true;
                } else {
                    action.export_backup = true;
                }
            }
            ui.add_space(8.0);
            if outlined_pill_button(ui, style, None, "Copy text", 94.0) {
                action.copy_backup = true;
            }
        });
    });
}

fn draw_about(
    ui: &mut Ui,
    style: &VisualStyle,
    auto_update_enabled: bool,
    action: &mut SettingsAction,
) {
    settings_card(ui, style, |ui| {
        if card_header(
            ui,
            style,
            Icon::Info,
            "Dawngasm",
            Some("Version 2.4.0"),
            Some(HeaderTrailing::OutlinedButton("Check updates")),
        ) {
            action.check_updates = true;
        }
        section_hairline(ui, style);
        if switch_row(
            ui,
            style,
            "auto_updates",
            "Check for updates on launch",
            if auto_update_enabled {
                "Enabled · GitHub releases"
            } else {
                "Disabled · Manual only"
            },
            auto_update_enabled,
        ) {
            action.toggle_auto_update = true;
        }
    });
}

enum HeaderTrailing<'a> {
    Count(&'a str),
    TextLink(&'a str),
    OutlinedButton(&'a str),
}

fn card_header(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Icon,
    title: &str,
    subtitle: Option<&str>,
    trailing: Option<HeaderTrailing<'_>>,
) -> bool {
    let mut clicked = false;
    let right_w = match trailing {
        Some(HeaderTrailing::Count(_)) => 38.0,
        Some(HeaderTrailing::TextLink(_)) => 76.0,
        Some(HeaderTrailing::OutlinedButton(_)) => 116.0,
        None => 0.0,
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let left_w = (ui.available_width() - right_w - if right_w > 0.0 { 8.0 } else { 0.0 }).max(110.0);
        ui.allocate_ui_with_layout(
            vec2(left_w, 40.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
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
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        egui::RichText::new(title)
                            .font(TypeScale::title_medium())
                            .color(style.colors.on_surface),
                    );
                    if let Some(sub) = subtitle {
                        ui.label(
                            egui::RichText::new(sub)
                                .font(TypeScale::body_small())
                                .color(style.colors.on_surface_variant),
                        );
                    }
                });
            },
        );
        if let Some(tr) = trailing {
            ui.add_space(8.0);
            match tr {
                HeaderTrailing::Count(c) => {
                    let (r, _) = ui.allocate_exact_size(vec2(right_w, 24.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(12), style.colors.surface_container_highest);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        c,
                        TypeScale::label_medium(),
                        style.colors.on_surface_variant,
                    );
                }
                HeaderTrailing::TextLink(lbl) => {
                    if text_link_button(ui, style, lbl) {
                        clicked = true;
                    }
                }
                HeaderTrailing::OutlinedButton(lbl) => {
                    if outlined_pill_button(ui, style, None, lbl, right_w) {
                        clicked = true;
                    }
                }
            }
        }
    });
    clicked
}

fn settings_card(ui: &mut Ui, style: &VisualStyle, content: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    let frame = egui::Frame::NONE
        .fill(style.colors.surface_container_low)
        .corner_radius(CornerRadius::same(26))
        .stroke(if style.is_prototype {
            Stroke::new(1.0_f32, style.border_subtle)
        } else {
            Stroke::NONE
        })
        .inner_margin(egui::Margin::symmetric(16, 14));
    frame.show(ui, |ui| {
        ui.set_min_width((w - 32.0).max(160.0));
        ui.set_max_width((w - 32.0).max(160.0));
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
    let h = 60.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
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
    let rect = Rect::from_center_size(rect.center(), rect.size() * scale_anim.value);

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
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(if selected { 1.5_f32 } else { 1.0_f32 }, border_col),
        egui::StrokeKind::Inside,
    );

    // Exact two-overlapping-circles ThemeSwatch from mnun3b.png!
    let sw_center = pos2(rect.left() + 26.0, rect.center().y);
    let (ring_bg, c1, c2) = match option {
        AppTheme::Pink => (hex(0x22191B), hex(0xFFB1C8), hex(0x8E1B52)),
        AppTheme::Saikou => (hex(0x0E0C0C), hex(0xF58FBA), hex(0xFF007F)),
    };
    painter.circle_filled(sw_center, 14.0, ring_bg);
    painter.circle_filled(pos2(sw_center.x - 4.0, sw_center.y), 6.5, c1);
    painter.circle_filled(pos2(sw_center.x + 4.0, sw_center.y), 6.5, c2);
    painter.circle_stroke(sw_center, 14.0, Stroke::new(1.0_f32, style.colors.outline_variant));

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
        let g = painter.layout_no_wrap(
            "Active".to_string(),
            egui::FontId::proportional(11.0),
            style.colors.on_primary,
        );
        let bw = g.size().x + 14.0;
        let brect = Rect::from_center_size(pos2(rect.right() - bw * 0.5 - 10.0, rect.center().y), vec2(bw, 20.0));
        painter.rect_filled(brect, CornerRadius::same(10), style.colors.primary);
        painter.galley(brect.center() - g.size() * 0.5, g, style.colors.on_primary);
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

    let track_rect = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(48.0, 28.0));
    let track_bg = crate::anim::lerp_color(style.colors.surface_container_highest, style.colors.primary, t);
    painter.rect_filled(track_rect, CornerRadius::same(14), track_bg);
    if t < 0.99 {
        let border_col = crate::anim::lerp_color(style.colors.outline, Color32::TRANSPARENT, t);
        painter.rect_stroke(track_rect, CornerRadius::same(14), Stroke::new(1.5_f32, border_col), egui::StrokeKind::Inside);
    }
    let knob_x = (track_rect.left() + 14.0) + (track_rect.width() - 28.0) * anim.value.clamp(-0.08, 1.08);
    let knob_r = 7.5 + 3.0 * t + if resp.is_pointer_button_down_on() { 1.5 } else { 0.0 };
    let knob_col = crate::anim::lerp_color(style.colors.outline, style.colors.on_primary, t);
    painter.circle_filled(pos2(knob_x, track_rect.center().y), knob_r, knob_col);

    resp.clicked()
}

fn tag_chip(ui: &mut Ui, style: &VisualStyle, tag: &str) -> bool {
    let label = format!("  {tag}  ×  ");
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(TypeScale::label_medium())
                .color(style.colors.on_surface),
        )
        .corner_radius(CornerRadius::same(14))
        .fill(style.colors.surface_container_high)
        .stroke(Stroke::NONE)
        .min_size(vec2(0.0, 30.0)),
    )
    .clicked()
}

fn secondary_chip(ui: &mut Ui, style: &VisualStyle, label: &str) -> bool {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(TypeScale::label_medium())
                .color(style.colors.on_secondary_container),
        )
        .corner_radius(CornerRadius::same(14))
        .fill(style.colors.secondary_container)
        .stroke(Stroke::new(1.0_f32, style.colors.outline_variant))
        .min_size(vec2(0.0, 28.0)),
    )
    .clicked()
}

fn outlined_small_chip(ui: &mut Ui, style: &VisualStyle, label: &str) -> bool {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(TypeScale::label_medium())
                .color(style.colors.on_surface_variant),
        )
        .corner_radius(CornerRadius::same(14))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, style.colors.outline_variant))
        .min_size(vec2(0.0, 30.0)),
    )
    .clicked()
}

fn selectable_pill(ui: &mut Ui, style: &VisualStyle, label: &str, selected: bool) -> bool {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(TypeScale::label_medium())
                .color(if selected {
                    style.colors.on_surface
                } else {
                    style.colors.on_surface_variant
                }),
        )
        .corner_radius(CornerRadius::same(16))
        .fill(if selected {
            style.colors.surface_container_high
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                style.colors.outline
            } else {
                style.colors.outline_variant
            },
        ))
        .min_size(vec2(0.0, 32.0)),
    )
    .clicked()
}

fn text_link_button(ui: &mut Ui, style: &VisualStyle, label: &str) -> bool {
    let g = ui.painter().layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.primary);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 8.0, 28.0), Sense::click());
    ui.painter().galley(r.center() - g.size() * 0.5, g, style.colors.primary);
    resp.clicked()
}

fn section_hairline(ui: &mut Ui, style: &VisualStyle) {
    ui.add_space(10.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, style.colors.outline_variant.linear_multiply(0.5));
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

fn primary_pill_button(ui: &mut Ui, style: &VisualStyle, label: &str, min_w: f32, h: f32) -> bool {
    let g = ui.painter().layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.on_primary);
    let w = (g.size().x + 28.0).max(min_w).min(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let fill = if resp.hovered() {
        crate::anim::lerp_color(style.colors.primary, style.colors.on_primary, 0.08)
    } else {
        style.colors.primary
    };
    ui.painter().rect_filled(rect, CornerRadius::same((h * 0.5) as u8), fill);
    ui.painter().galley(rect.center() - g.size() * 0.5, g, style.colors.on_primary);
    resp.clicked()
}

fn outlined_pill_button(
    ui: &mut Ui,
    style: &VisualStyle,
    icon: Option<Icon>,
    label: &str,
    min_w: f32,
) -> bool {
    let g = ui.painter().layout_no_wrap(label.to_string(), TypeScale::label_large(), style.colors.on_surface);
    let icon_space = if icon.is_some() { 22.0 } else { 0.0 };
    let w = (g.size().x + icon_space + 26.0).max(min_w).min(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 38.0), Sense::click());
    let bg = if resp.hovered() {
        style.colors.on_surface.linear_multiply(0.06)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(19), bg);
    ui.painter().rect_stroke(rect, CornerRadius::same(19), Stroke::new(1.0_f32, style.colors.outline), egui::StrokeKind::Inside);
    let total_w = icon_space + g.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    if let Some(ic) = icon {
        draw_icon(ui.painter(), ic, pos2(start_x + 7.0, rect.center().y), 15.0, style.colors.on_surface);
    }
    ui.painter().galley(pos2(start_x + icon_space, rect.center().y - g.size().y * 0.5), g, style.colors.on_surface);
    resp.clicked()
}
