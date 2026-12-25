//! Modal dialogs & toast overlay matching `UpdateDialog.kt`, encrypted backup
//! export/import, and cloud sync settings.

use crate::theme::{Dimens, TypeScale, VisualStyle};
use dawngasm_core::{SyncBackendType, UiMessage, UpdateInfo};
use egui::{pos2, vec2, Align2, CornerRadius, Id, Rect, Sense, Stroke};

#[derive(Default)]
pub struct BackupDialogState {
    pub open: bool,
    pub password: String,
    pub payload_text: String,
    pub status: Option<String>,
    pub is_error: bool,
}

pub enum BackupDialogEvent {
    None,
    Close,
    Export,
    Import,
}

pub fn backup_dialog(
    ctx: &egui::Context,
    style: &VisualStyle,
    dialog: &mut BackupDialogState,
    screen: Rect,
) -> BackupDialogEvent {
    let mut event = BackupDialogEvent::None;
    egui::Area::new(Id::new("backup_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, style.scrim_color);
            if r.clicked() {
                event = BackupDialogEvent::Close;
            }
        });

    let panel_w = 520.0_f32.min(screen.width() - 32.0);
    let pos = pos2(screen.center().x - panel_w * 0.5, screen.top() + 96.0);
    egui::Area::new(Id::new("backup_panel"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(style.colors.surface_container_high)
                .corner_radius(CornerRadius::same(28))
                .stroke(if style.is_prototype {
                    Stroke::new(1.0_f32, style.border_input)
                } else {
                    Stroke::NONE
                })
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(panel_w - 48.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Encrypted Backup (DGE1)")
                                .font(TypeScale::title_large())
                                .color(style.colors.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                event = BackupDialogEvent::Close;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Password (Argon2id + XChaCha20-Poly1305)")
                            .font(TypeScale::label_medium())
                            .color(style.colors.on_surface_variant),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.password)
                            .password(true)
                            .hint_text("Enter backup passphrase")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Encrypted payload (DAWNGASM-ENC-V1:...)")
                            .font(TypeScale::label_medium())
                            .color(style.colors.on_surface_variant),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut dialog.payload_text)
                            .desired_rows(5)
                            .desired_width(f32::INFINITY)
                            .hint_text("Click Export to generate, or paste an existing backup to Import"),
                    );
                    if let Some(ref msg) = dialog.status {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(msg)
                                .font(TypeScale::body_small())
                                .color(if dialog.is_error {
                                    style.colors.error
                                } else {
                                    style.colors.primary
                                }),
                        );
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.button("Import & Merge").clicked() {
                            event = BackupDialogEvent::Import;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn = egui::Button::new(
                                egui::RichText::new("Export Encrypted").color(style.colors.on_primary),
                            )
                            .fill(style.colors.primary)
                            .corner_radius(CornerRadius::same(20));
                            if ui.add_sized(vec2(140.0, 34.0), btn).clicked() {
                                event = BackupDialogEvent::Export;
                            }
                        });
                    });
                });
        });
    event
}

#[derive(Default)]
pub struct SyncDialogState {
    pub open: bool,
    pub backend: SyncBackendType,
    pub remote_url: String,
    pub auth_token: String,
    pub gist_filename: String,
    pub password: String,
    pub status: Option<String>,
    pub is_error: bool,
}

pub enum SyncDialogEvent {
    None,
    Close,
    SyncNow,
}

pub fn sync_dialog(
    ctx: &egui::Context,
    style: &VisualStyle,
    dialog: &mut SyncDialogState,
    screen: Rect,
) -> SyncDialogEvent {
    let mut event = SyncDialogEvent::None;
    egui::Area::new(Id::new("sync_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, style.scrim_color);
            if r.clicked() {
                event = SyncDialogEvent::Close;
            }
        });

    let panel_w = 500.0_f32.min(screen.width() - 32.0);
    let pos = pos2(screen.center().x - panel_w * 0.5, screen.top() + 90.0);
    egui::Area::new(Id::new("sync_panel"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(style.colors.surface_container_high)
                .corner_radius(CornerRadius::same(28))
                .stroke(if style.is_prototype {
                    Stroke::new(1.0_f32, style.border_input)
                } else {
                    Stroke::NONE
                })
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(panel_w - 48.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Cloud Sync")
                                .font(TypeScale::title_large())
                                .color(style.colors.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                event = SyncDialogEvent::Close;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut dialog.backend, SyncBackendType::GitHubGist, "GitHub Gist");
                        ui.selectable_value(&mut dialog.backend, SyncBackendType::WebDav, "WebDAV / HTTP");
                    });
                    ui.add_space(10.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.remote_url)
                            .hint_text("Gist ID/URL or WebDAV endpoint")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(8.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.auth_token)
                            .password(true)
                            .hint_text("Bearer / GitHub token (optional for read)")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(8.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut dialog.password)
                            .password(true)
                            .hint_text("Encryption passphrase")
                            .desired_width(f32::INFINITY),
                    );
                    if let Some(ref msg) = dialog.status {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(msg)
                                .font(TypeScale::body_small())
                                .color(if dialog.is_error {
                                    style.colors.error
                                } else {
                                    style.colors.primary
                                }),
                        );
                    }
                    ui.add_space(14.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new("Sync Now").color(style.colors.on_primary),
                        )
                        .fill(style.colors.primary)
                        .corner_radius(CornerRadius::same(20));
                        if ui.add_sized(vec2(120.0, 34.0), btn).clicked() {
                            event = SyncDialogEvent::SyncNow;
                        }
                    });
                });
        });
    event
}

pub enum UpdateDialogEvent {
    None,
    Dismiss,
    OpenRelease,
}

pub fn update_dialog(
    ctx: &egui::Context,
    style: &VisualStyle,
    info: &UpdateInfo,
    screen: Rect,
) -> UpdateDialogEvent {
    let mut event = UpdateDialogEvent::None;
    egui::Area::new(Id::new("update_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, style.scrim_color);
            if r.clicked() {
                event = UpdateDialogEvent::Dismiss;
            }
        });

    let panel_w = 460.0_f32.min(screen.width() - 32.0);
    let pos = pos2(screen.center().x - panel_w * 0.5, screen.top() + 120.0);
    egui::Area::new(Id::new("update_panel"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(style.colors.surface_container_high)
                .corner_radius(CornerRadius::same(28))
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(panel_w - 48.0);
                    ui.label(
                        egui::RichText::new(&info.title)
                            .font(TypeScale::title_large())
                            .color(style.colors.on_surface),
                    );
                    ui.label(
                        egui::RichText::new(format!("Version {} available", info.version))
                            .font(TypeScale::label_medium())
                            .color(style.colors.primary),
                    );
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(&info.release_notes)
                                .font(TypeScale::body_small())
                                .color(style.colors.on_surface_variant),
                        );
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.button("Later").clicked() {
                            event = UpdateDialogEvent::Dismiss;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn = egui::Button::new(
                                egui::RichText::new("Download").color(style.colors.on_primary),
                            )
                            .fill(style.colors.primary)
                            .corner_radius(CornerRadius::same(20));
                            if ui.add_sized(vec2(120.0, 34.0), btn).clicked() {
                                event = UpdateDialogEvent::OpenRelease;
                            }
                        });
                    });
                });
        });
    event
}

pub fn toast_overlay(ctx: &egui::Context, style: &VisualStyle, msg: &UiMessage, screen: Rect) {
    let fg = if msg.is_error {
        style.colors.on_error_container
    } else {
        style.colors.on_primary_container
    };
    let bg = if msg.is_error {
        style.colors.error_container
    } else {
        style.colors.primary_container
    };
    let max_text_w = (screen.width() - 64.0).max(160.0);
    let mut job = egui::text::LayoutJob::default();
    job.wrap = egui::text::TextWrapping {
        max_width: max_text_w,
        max_rows: 3,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    job.halign = egui::Align::Center;
    job.append(
        &msg.text,
        0.0,
        egui::TextFormat::simple(TypeScale::body_medium(), fg),
    );
    let galley = ctx.fonts(|f| f.layout_job(job));
    let w = (galley.size().x + 36.0).min(screen.width() - 32.0).max(120.0);
    let h = (galley.size().y + 20.0).max(40.0);
    let top_y = screen.top()
        + if cfg!(target_os = "android") {
            54.0
        } else {
            Dimens::DESKTOP_TOP_BAR_HEIGHT + 24.0
        };
    let rect = Rect::from_center_size(pos2(screen.center().x, top_y + h * 0.5), vec2(w, h));
    egui::Area::new(Id::new("toast_overlay"))
        .order(egui::Order::Tooltip)
        .fixed_pos(rect.min)
        .interactable(false)
        .show(ctx, |ui| {
            ui.painter().rect_filled(rect, CornerRadius::same(20), bg);
            ui.painter().galley(
                pos2(
                    rect.center().x - galley.size().x * 0.5,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                fg,
            );
        });
}
