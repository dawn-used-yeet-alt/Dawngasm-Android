pub mod dialogs;
pub mod mini_player;
pub mod morphing_button;
pub mod pill_tabs;
pub mod search_ui;
pub mod settings;
pub mod track_card;

use crate::anim::lerp_color;
use crate::icons::{draw_icon, Icon};
use crate::theme::{CardGroupPosition, Dimens, TypeScale, VisualStyle};
use dawngasm_audio::NativeAudioEngine;
use dawngasm_core::{
    check_latest_release, default_download_dir, download_resolved_audio, AppPreferences,
    AppUiState, AudioResolver, BackupKdfParams, DawngasmApi, DawngasmBackup, LibrarySubTab,
    NavigationTab, ResolvedAudio, SearchDraft, SearchPage, SearchRequest, SearchSyntax,
    SyncRemoteClient, Track, UiMessage, UpdateInfo,
};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, Ui};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

enum BgEvent {
    FeedLoaded(Result<SearchPage, String>),
    SimilarLoaded(Result<Vec<Track>, String>),
    AudioResolved(Track, Result<ResolvedAudio, String>),
    DownloadProgress(String, f32),
    DownloadFinished(String, Result<PathBuf, String>),
    UpdateChecked(Result<Option<UpdateInfo>, String>),
    SyncFinished(Result<DawngasmBackup, String>),
    TagSuggestionsLoaded(String, Vec<dawngasm_core::TagSuggestion>),
}

/// Complete cross-platform Dawngasm application shell in Rust.
pub struct DawngasmApp {
    state: AppUiState,
    prefs: AppPreferences,
    api: Arc<DawngasmApi>,
    resolver: Arc<AudioResolver>,
    audio: NativeAudioEngine,
    selected_tab: NavigationTab,
    library_tab: LibrarySubTab,
    mini_player_expanded: bool,
    search_open: bool,
    search_draft: SearchDraft,
    blocked_tag_input: String,
    backup_dialog: dialogs::BackupDialogState,
    sync_dialog: dialogs::SyncDialogState,
    update_prompt: Option<UpdateInfo>,
    tx: Sender<BgEvent>,
    rx: Receiver<BgEvent>,
    cancel_flags: std::collections::HashMap<String, Arc<AtomicBool>>,
    toast_until: f64,
    home_scrolled: bool,
    library_scrolled: bool,
    dark_mode: bool,
    last_visuals_key: Option<(dawngasm_core::AppTheme, bool)>,
    prev_tab: NavigationTab,
    tab_dir: f32,
    tab_anim: crate::anim::SpringValue,
    tag_suggestions: Vec<dawngasm_core::TagSuggestion>,
    last_tag_prefix: String,
    tag_query_due: Option<f64>,
    scroll_offsets: [f32; 3],
    scroll_vel: f32,
    scroll_vel_ema: f32,
    scroll_dragging: bool,
    scroll_max: [f32; 3],
    blocked_tags_expanded: bool,
    backup_is_import: bool,
    auto_update_enabled: bool,
    last_ime_visible: bool,
}

impl DawngasmApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let prefs = AppPreferences::load();
        let mut state = AppUiState::sample();
        // Start with live feed & real persisted library instead of mock sample data.
        state.tracks.clear();
        state.history.clear();
        state.saved.clear();
        state.downloads.clear();
        state.player.current_track = None;
        state.player.is_playing = false;
        state.player.is_loading = false;
        state.progress = Default::default();
        state.is_loading = true;
        state.has_more = false;
        state.page = 0;

        state.theme = prefs.theme;
        state.blocked_tags = prefs.blocked_tags.clone();
        state.media_session_service_enabled = prefs.media_session_service_enabled;
        state.inverse_desktop_scroll = prefs.inverse_desktop_scroll;
        if !prefs.saved.is_empty() {
            state.saved = prefs.saved.clone();
        }
        if !prefs.history.is_empty() {
            state.history = prefs.history.clone();
        }
        if !prefs.downloads.is_empty() {
            state.downloads = prefs.downloads.clone();
        }

        crate::theme::install_fonts(&cc.egui_ctx);
        crate::icons::ensure_icon_atlas(&cc.egui_ctx);

        let dark_mode = cc
            .egui_ctx
            .system_theme()
            .map(|t| t == egui::Theme::Dark)
            .unwrap_or(false);

        let (tx, rx) = channel();
        let mut app = Self {
            state,
            prefs,
            api: Arc::new(DawngasmApi::default()),
            resolver: Arc::new(AudioResolver::new()),
            audio: NativeAudioEngine::new(),
            selected_tab: NavigationTab::Home,
            library_tab: LibrarySubTab::History,
            mini_player_expanded: false,
            search_open: false,
            search_draft: SearchDraft::default(),
            blocked_tag_input: String::new(),
            backup_dialog: dialogs::BackupDialogState::default(),
            sync_dialog: dialogs::SyncDialogState::default(),
            update_prompt: None,
            tx,
            rx,
            cancel_flags: std::collections::HashMap::new(),
            toast_until: 0.0,
            home_scrolled: false,
            library_scrolled: false,
            dark_mode,
            last_visuals_key: None,
            prev_tab: NavigationTab::Home,
            tab_dir: 1.0,
            tab_anim: crate::anim::SpringValue::new(1.0),
            tag_suggestions: Vec::new(),
            last_tag_prefix: String::new(),
            tag_query_due: None,
            scroll_offsets: [0.0; 3],
            scroll_vel: 0.0,
            scroll_vel_ema: 0.0,
            scroll_dragging: false,
            scroll_max: [0.0; 3],
            blocked_tags_expanded: false,
            backup_is_import: false,
            auto_update_enabled: true,
            last_ime_visible: false,
        };
        let req = app.state.search_request();
        app.spawn_search(req, 0);
        app
    }

    fn show_toast(&mut self, ctx: &egui::Context, text: impl Into<String>, is_error: bool) {
        self.state.message = Some(UiMessage {
            text: text.into(),
            is_error,
        });
        self.toast_until = ctx.input(|i| i.time) + 3.2;
    }

    fn persist_prefs(&mut self) {
        self.prefs.theme = self.state.theme;
        self.prefs.blocked_tags = self.state.blocked_tags.clone();
        self.prefs.saved = self.state.saved.clone();
        self.prefs.history = self.state.history.clone();
        self.prefs.downloads = self.state.downloads.clone();
        self.prefs.media_session_service_enabled = self.state.media_session_service_enabled;
        self.prefs.inverse_desktop_scroll = self.state.inverse_desktop_scroll;
        self.prefs.save();
    }

    fn spawn_search(&mut self, req: SearchRequest, page: usize) {
        let api = Arc::clone(&self.api);
        let tx = self.tx.clone();
        self.state.is_loading = true;
        self.state.error = None;
        thread::spawn(move || {
            let res = api.search(&req, page, 30).map_err(|e| e.to_string());
            let _ = tx.send(BgEvent::FeedLoaded(res));
        });
    }

    fn spawn_similar(&mut self, track: Track) {
        let api = Arc::clone(&self.api);
        let tx = self.tx.clone();
        self.state.similar_source_track = Some(track.clone());
        self.state.can_go_back = true;
        self.state.is_loading = true;
        thread::spawn(move || {
            let res = api.similar(&track.id, 30).map_err(|e| e.to_string());
            let _ = tx.send(BgEvent::SimilarLoaded(res));
        });
    }

    fn spawn_update_check(&mut self) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = check_latest_release("2.4.0").map_err(|e| e.to_string());
            let _ = tx.send(BgEvent::UpdateChecked(res));
        });
    }

    fn spawn_sync(&mut self) {
        let backend = self.sync_dialog.backend;
        let url = self.sync_dialog.remote_url.clone();
        let token = if self.sync_dialog.auth_token.trim().is_empty() {
            None
        } else {
            Some(self.sync_dialog.auth_token.clone())
        };
        let filename = self.sync_dialog.gist_filename.clone();
        let password = self.sync_dialog.password.clone();
        let local = DawngasmBackup::from_library(
            &self.state.saved,
            &self.state.history,
            &self.state.blocked_tags,
            &self.state.sort,
            &self.state.window,
        );
        let tx = self.tx.clone();
        self.sync_dialog.status = Some("Syncing...".into());
        self.sync_dialog.is_error = false;
        thread::spawn(move || {
            let client = SyncRemoteClient::new();
            let result = (|| -> Result<DawngasmBackup, String> {
                let remote_opt = client
                    .fetch_remote(backend, &url, token.as_deref(), &filename)
                    .map_err(|e| e.to_string())?;
                let merged = if let Some(enc) = remote_opt.filter(|s| !s.trim().is_empty()) {
                    let remote = DawngasmBackup::from_encrypted(&enc, &password)
                        .map_err(|e| e.to_string())?;
                    local.merge_with(&remote)
                } else {
                    local
                };
                let enc_out = merged
                    .to_encrypted(&password, BackupKdfParams::default())
                    .map_err(|e| e.to_string())?;
                client
                    .push_remote(backend, &url, token.as_deref(), &filename, &enc_out)
                    .map_err(|e| e.to_string())?;
                Ok(merged)
            })();
            let _ = tx.send(BgEvent::SyncFinished(result));
        });
    }

    fn poll_bg(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                BgEvent::FeedLoaded(Ok(page)) => {
                    self.state.is_loading = false;
                    self.state.is_loading_more = false;
                    if page.page > 0 {
                        for t in page.tracks {
                            if !self.state.tracks.iter().any(|existing| existing.id == t.id) {
                                self.state.tracks.push(t);
                            }
                        }
                    } else {
                        self.state.tracks = page.tracks;
                    }
                    self.state.has_more = page.has_more;
                    self.state.page = page.page;
                }
                BgEvent::FeedLoaded(Err(e)) => {
                    self.state.is_loading = false;
                    self.state.is_loading_more = false;
                    self.state.error = Some(e.clone());
                    self.show_toast(ctx, format!("Feed error: {e}"), true);
                }
                BgEvent::SimilarLoaded(Ok(tracks)) => {
                    self.state.is_loading = false;
                    self.state.tracks = tracks;
                }
                BgEvent::SimilarLoaded(Err(e)) => {
                    self.state.is_loading = false;
                    self.show_toast(ctx, format!("Similar lookup failed: {e}"), true);
                }
                BgEvent::AudioResolved(track, Ok(resolved)) => {
                    if let Err(e) = self.audio.load_resolved(track, &resolved) {
                        self.audio.set_loading(false);
                        self.show_toast(ctx, format!("Playback error: {e}"), true);
                    }
                }
                BgEvent::AudioResolved(track, Err(e)) => {
                    // Fall back to keeping the track loaded in player state with notification.
                    self.audio.set_loading(false);
                    let _ = self.audio.load_and_play(track);
                    self.show_toast(ctx, format!("Resolve warning: {e}"), true);
                }
                BgEvent::DownloadProgress(id, p) => {
                    self.state.download_progress.insert(id, p);
                    ctx.request_repaint();
                }
                BgEvent::DownloadFinished(id, Ok(path)) => {
                    self.state.downloading_ids.remove(&id);
                    self.state.download_progress.remove(&id);
                    self.cancel_flags.remove(&id);
                    if let Some(t) = self.state.downloads.iter_mut().find(|x| x.id == id) {
                        t.local_uri = Some(path.to_string_lossy().to_string());
                    } else if let Some(mut t) = self.state.tracks.iter().find(|x| x.id == id).cloned() {
                        t.local_uri = Some(path.to_string_lossy().to_string());
                        self.state.downloads.insert(0, t);
                    }
                    self.persist_prefs();
                    self.show_toast(ctx, "Download complete", false);
                }
                BgEvent::DownloadFinished(id, Err(e)) => {
                    self.state.downloading_ids.remove(&id);
                    self.state.download_progress.remove(&id);
                    self.cancel_flags.remove(&id);
                    self.show_toast(ctx, format!("Download failed: {e}"), true);
                }
                BgEvent::UpdateChecked(Ok(Some(info))) => {
                    self.update_prompt = Some(info);
                }
                BgEvent::UpdateChecked(Ok(None)) => {
                    self.show_toast(ctx, "You're up to date (v2.4.0)", false);
                }
                BgEvent::UpdateChecked(Err(e)) => {
                    self.show_toast(ctx, format!("Update check failed: {e}"), true);
                }
                BgEvent::SyncFinished(Ok(merged)) => {
                    self.state.saved = merged.active_saved_tracks();
                    self.state.history = merged.active_history_tracks();
                    self.state.blocked_tags = merged.active_blocked_tags();
                    self.persist_prefs();
                    self.sync_dialog.status = Some("Synced & merged successfully".into());
                    self.sync_dialog.is_error = false;
                }
                BgEvent::SyncFinished(Err(e)) => {
                    self.sync_dialog.status = Some(e);
                    self.sync_dialog.is_error = true;
                }
                BgEvent::TagSuggestionsLoaded(prefix, items) => {
                    if prefix == self.blocked_tag_input.trim().to_ascii_lowercase() {
                        let blocked: std::collections::HashSet<String> = self
                            .state
                            .blocked_tags
                            .iter()
                            .map(|t| t.to_ascii_lowercase())
                            .collect();
                        self.tag_suggestions = items
                            .into_iter()
                            .filter(|s| !blocked.contains(&s.tag.to_ascii_lowercase()))
                            .collect();
                    }
                }
            }
        }
        if self.state.message.is_some() && ctx.input(|i| i.time) > self.toast_until {
            self.state.message = None;
        }
    }

    fn play_track(&mut self, track: Track) {
        self.state.player.current_track = Some(track.clone());
        self.state.player.is_playing = true;
        self.state.player.is_loading = true;
        self.audio.set_loading(true);
        self.state.history.retain(|t| t.id != track.id);
        self.state.history.insert(0, track.clone());
        if self.state.history.len() > 200 {
            self.state.history.truncate(200);
        }
        self.persist_prefs();

        let resolver = Arc::clone(&self.resolver);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = resolver.resolve(&track).map_err(|e| e.to_string());
            let _ = tx.send(BgEvent::AudioResolved(track, res));
        });
    }

    fn toggle_save(&mut self, track: &Track) {
        if let Some(pos) = self.state.saved.iter().position(|t| t.id == track.id) {
            self.state.saved.remove(pos);
        } else {
            self.state.saved.insert(0, track.clone());
        }
        self.persist_prefs();
    }

    fn toggle_download(&mut self, track: &Track) {
        if let Some(pos) = self.state.downloads.iter().position(|t| t.id == track.id) {
            self.state.downloads.remove(pos);
            self.persist_prefs();
            return;
        }
        if let Some(flag) = self.cancel_flags.remove(&track.id) {
            flag.store(true, Ordering::Relaxed);
            self.state.downloading_ids.remove(&track.id);
            self.state.download_progress.remove(&track.id);
            return;
        }
        let id = track.id.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel_flags.insert(id.clone(), Arc::clone(&cancel));
        self.state.downloading_ids.insert(id.clone());
        self.state.download_progress.insert(id.clone(), 0.0);

        let resolver = Arc::clone(&self.resolver);
        let tx = self.tx.clone();
        let track_owned = track.clone();
        let dir = default_download_dir();
        thread::spawn(move || {
            let res = resolver
                .resolve(&track_owned)
                .map_err(|e| e.to_string())
                .and_then(|resolved| {
                    let tx_p = tx.clone();
                    let id_p = id.clone();
                    download_resolved_audio(&track_owned, &resolved, &dir, cancel, move |p| {
                        let _ = tx_p.send(BgEvent::DownloadProgress(id_p.clone(), p));
                    })
                    .map_err(|e| e.to_string())
                });
            let _ = tx.send(BgEvent::DownloadFinished(id, res));
        });
    }

    fn next_track(&mut self) {
        let Some(ref cur) = self.state.player.current_track else {
            return;
        };
        let list = &self.state.tracks;
        if list.is_empty() {
            return;
        }
        let next_idx = list
            .iter()
            .position(|t| t.id == cur.id)
            .map(|i| (i + 1) % list.len())
            .unwrap_or(0);
        let next = list[next_idx].clone();
        self.play_track(next);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::K) && (i.modifiers.ctrl || i.modifiers.command)) {
            self.search_draft = SearchDraft::from_state(&self.state);
            self.search_open = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.search_open = false;
            self.backup_dialog.open = false;
            self.sync_dialog.open = false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space))
            && !self.search_open
            && !self.backup_dialog.open
            && !self.sync_dialog.open
        {
            self.audio.toggle_play_pause();
        }
    }

    fn draw_desktop_top_bar(&mut self, ui: &mut Ui, style: &VisualStyle) {
        ui.add_space(Dimens::DESKTOP_TOP_BAR_TOP_PADDING);
        ui.horizontal(|ui| {
            ui.add_space(Dimens::DESKTOP_HORIZONTAL_PADDING);
            let nav_w = 340.0;
            let leading_w = (ui.available_width()
                - Dimens::DESKTOP_HORIZONTAL_PADDING
                - nav_w
                - Dimens::DESKTOP_NAV_GAP)
                .max(160.0);

            ui.allocate_ui_with_layout(
                vec2(leading_w, Dimens::DESKTOP_TOP_BAR_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| match self.selected_tab {
                    NavigationTab::Home => {
                        let res = search_ui::search_row(
                            ui,
                            style,
                            &self.state.search_summary(),
                            Some("Ctrl+K"),
                            Dimens::DESKTOP_TOP_BAR_HEIGHT,
                            self.home_scrolled,
                        );
                        if res.clicked {
                            self.search_draft = SearchDraft::from_state(&self.state);
                            self.search_open = true;
                        }
                        if res.cleared {
                            self.state.query.clear();
                            self.state.include_tags.clear();
                            self.state.exclude_tags.clear();
                            self.state.authors.clear();
                            self.state.similar_source_track = None;
                            self.state.can_go_back = false;
                        }
                    }
                    NavigationTab::Library => {
                        if let Some(tab) = pill_tabs::pill_tabs(
                            ui,
                            style,
                            self.library_tab,
                            self.library_scrolled,
                        ) {
                            self.library_tab = tab;
                        }
                    }
                    NavigationTab::Settings => {
                        ui.label(
                            egui::RichText::new("Settings")
                                .font(TypeScale::headline_medium())
                                .color(style.colors.on_surface),
                        );
                    }
                },
            );

            ui.add_space(Dimens::DESKTOP_NAV_GAP);
            self.draw_desktop_nav(ui, style);
        });
        ui.add_space(Dimens::DESKTOP_TOP_BAR_BOTTOM_PADDING);
    }

    fn draw_desktop_nav(&mut self, ui: &mut Ui, style: &VisualStyle) {
        let items = [
            (NavigationTab::Home, "Home", Icon::HomeFilled, Icon::Home),
            (
                NavigationTab::Library,
                "Library",
                Icon::LibraryFilled,
                Icon::Library,
            ),
            (
                NavigationTab::Settings,
                "Settings",
                Icon::SettingsFilled,
                Icon::Settings,
            ),
        ];
        for (tab, label, sel_icon, unsel_icon) in items {
            let selected = self.selected_tab == tab;
            let galley = ui.painter().layout_no_wrap(
                label.to_string(),
                TypeScale::title_small(),
                if selected {
                    style.colors.on_secondary_container
                } else {
                    style.colors.on_surface_variant
                },
            );
            let item_w = Dimens::DESKTOP_NAV_ITEM_PADDING * 2.0 + 21.0 + 9.0 + galley.size().x;
            let (rect, resp) =
                ui.allocate_exact_size(vec2(item_w, Dimens::DESKTOP_NAV_ITEM_HEIGHT), Sense::click());
            let rounding = CornerRadius::same((Dimens::DESKTOP_NAV_ITEM_HEIGHT * 0.5) as u8);
            if selected {
                let bg = if style.is_prototype {
                    style.colors.secondary_container
                } else {
                    style.colors.secondary_container.linear_multiply(0.55)
                };
                ui.painter().rect_filled(rect, rounding, bg);
                if style.is_prototype {
                    ui.painter().rect_stroke(
                        rect,
                        rounding,
                        Stroke::new(1.0_f32, style.nav_active_indicator_border),
                        egui::StrokeKind::Inside,
                    );
                }
            } else if resp.hovered() {
                ui.painter().rect_filled(
                    rect,
                    rounding,
                    lerp_color(Color32::TRANSPARENT, style.colors.surface_container_highest, 0.45),
                );
            }
            let icon_col = if selected {
                style.colors.on_secondary_container
            } else {
                style.colors.on_surface_variant
            };
            let icon_x = rect.left() + Dimens::DESKTOP_NAV_ITEM_PADDING + 10.5;
            draw_icon(
                ui.painter(),
                if selected { sel_icon } else { unsel_icon },
                pos2(icon_x, rect.center().y),
                20.0,
                icon_col,
            );
            ui.painter().galley(
                pos2(icon_x + 19.5, rect.center().y - galley.size().y * 0.5),
                galley,
                icon_col,
            );
            if resp.clicked() {
                self.selected_tab = tab;
            }
            ui.add_space(2.0);
        }
    }

    fn draw_mobile_nav_bar(&mut self, ui: &mut Ui, style: &VisualStyle) {
        let bottom_inset = if cfg!(target_os = "android") {
            22.0
        } else {
            0.0
        };
        if style.is_prototype {
            let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(sep, 0.0, style.border_subtle);
        }
        let bar_h = 80.0;
        let (total_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), bar_h + bottom_inset), Sense::hover());
        ui.painter()
            .rect_filled(total_rect, 0.0, style.colors.surface_container);
        let bar_rect = Rect::from_min_size(total_rect.min, vec2(total_rect.width(), bar_h));

        let items = [
            (NavigationTab::Home, "Home", Icon::HomeFilled, Icon::Home),
            (
                NavigationTab::Library,
                "Library",
                Icon::LibraryFilled,
                Icon::Library,
            ),
            (
                NavigationTab::Settings,
                "Settings",
                Icon::SettingsFilled,
                Icon::Settings,
            ),
        ];
        let tab_w = bar_rect.width() / 3.0;
        for (i, (tab, label, sel_icon, unsel_icon)) in items.into_iter().enumerate() {
            let selected = self.selected_tab == tab;
            let cell = Rect::from_min_size(
                pos2(bar_rect.left() + tab_w * i as f32, bar_rect.top()),
                vec2(tab_w, bar_h),
            );
            let resp = ui.interact(cell, Id::new(("mob_nav", i)), Sense::click());
            let icon_center = pos2(cell.center().x, cell.top() + 26.0);
            if selected {
                let pill = Rect::from_center_size(icon_center, vec2(64.0, 32.0));
                ui.painter()
                    .rect_filled(pill, 16.0, style.colors.secondary_container);
            }
            draw_icon(
                ui.painter(),
                if selected { sel_icon } else { unsel_icon },
                icon_center,
                22.0,
                if selected {
                    style.colors.on_secondary_container
                } else {
                    style.colors.on_surface_variant
                },
            );
            ui.painter().text(
                pos2(cell.center().x, cell.top() + 54.0),
                Align2::CENTER_CENTER,
                label,
                TypeScale::label_medium(),
                if selected {
                    style.colors.on_surface
                } else {
                    style.colors.on_surface_variant
                },
            );
            if resp.clicked() {
                self.selected_tab = tab;
            }
        }
    }

    fn draw_track_list(
        &mut self,
        ui: &mut Ui,
        style: &VisualStyle,
        tracks: Vec<Track>,
        show_save: bool,
        show_similar: bool,
    ) {
        let now_s = dawngasm_core::formatting::now_epoch_seconds();
        let blocked = self.state.blocked_tags.clone();
        let filtered: Vec<Track> = tracks
            .into_iter()
            .filter(|t| {
                let lower = t.title.to_ascii_lowercase();
                !blocked
                    .iter()
                    .any(|b| lower.contains(&format!("[{}]", b.to_ascii_lowercase())))
            })
            .collect();

        if filtered.is_empty() {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("No audios here yet")
                        .font(TypeScale::title_medium())
                        .color(style.colors.on_surface_variant),
                );
            });
            return;
        }

        let count = filtered.len();
        let clip_rect = ui.clip_rect().expand2(vec2(0.0, 120.0));
        let est_h = 84.0;
        let row_w = ui.available_width().max(260.0);
        // Zero egui's default item_spacing.y so CARD_CONNECTED_GAP (3dp) isn't doubled to 6dp.
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, track) in filtered.iter().enumerate() {
            let next_top = ui.cursor().top();
            let est_rect = Rect::from_min_size(pos2(ui.cursor().left(), next_top), vec2(row_w, est_h));
            if !clip_rect.intersects(est_rect) {
                ui.allocate_space(vec2(row_w, est_h));
                ui.add_space(Dimens::CARD_CONNECTED_GAP);
                continue;
            }
            let pos = CardGroupPosition::for_index(i, count);
            let is_playing = self
                .state
                .player
                .current_track
                .as_ref()
                .map(|c| c.id == track.id)
                .unwrap_or(false);
            let act = track_card::track_card(
                ui,
                style,
                track,
                pos,
                self.state.is_saved(&track.id),
                self.state.is_downloaded(&track.id),
                self.state.is_downloading(&track.id),
                self.state
                    .download_progress
                    .get(&track.id)
                    .copied()
                    .unwrap_or(0.0),
                is_playing,
                show_save,
                show_similar,
                now_s,
            );
            if act.clicked {
                self.play_track(track.clone());
            }
            if act.toggle_save {
                self.toggle_save(track);
            }
            if act.toggle_download {
                self.toggle_download(track);
            }
            if act.similar {
                self.spawn_similar(track.clone());
            }
            ui.add_space(Dimens::CARD_CONNECTED_GAP);
        }
    }
}

impl eframe::App for DawngasmApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_bg(ctx);
        self.handle_shortcuts(ctx);

        let snap = self.audio.snapshot();
        self.state.player.is_playing = snap.is_playing;
        self.state.player.is_loading = snap.is_loading;
        self.state.progress = snap.progress;
        if snap.is_playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        let style = VisualStyle::for_theme(self.state.theme, self.dark_mode);
        let screen = ctx.screen_rect();
        let is_desktop = screen.width() >= 840.0;

        let visuals_key = (self.state.theme, self.dark_mode);
        if self.last_visuals_key != Some(visuals_key) {
            let mut visuals = if style.is_prototype || self.dark_mode {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            visuals.panel_fill = style.colors.background;
            visuals.window_fill = style.colors.surface_container_high;
            ctx.set_visuals(visuals);
            self.last_visuals_key = Some(visuals_key);
        }

        if is_desktop {
            egui::TopBottomPanel::top("desktop_top_bar")
                .frame(egui::Frame::NONE.fill(style.colors.background))
                .show_separator_line(false)
                .show(ctx, |ui| {
                    self.draw_desktop_top_bar(ui, &style);
                });
        } else {
            egui::TopBottomPanel::bottom("mobile_nav_bar")
                .frame(egui::Frame::NONE.fill(style.colors.surface_container))
                .show_separator_line(false)
                .show(ctx, |ui| {
                    self.draw_mobile_nav_bar(ui, &style);
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(style.colors.background))
            .show(ctx, |ui| {
                let top_inset = if cfg!(target_os = "android") && !is_desktop {
                    44.0
                } else {
                    0.0
                };
                let pad_x = if is_desktop {
                    Dimens::DESKTOP_HORIZONTAL_PADDING
                } else {
                    Dimens::SCREEN_HORIZONTAL_PADDING
                };
                let max_w = if is_desktop {
                    Dimens::DESKTOP_MAX_CONTENT_WIDTH
                } else {
                    screen.width()
                };
                let content_w = (screen.width() - pad_x * 2.0).min(max_w).max(240.0);
                let left_margin = ((screen.width() - content_w) * 0.5).max(0.0);

                if top_inset > 0.0 {
                    ui.add_space(top_inset);
                }

                // Direction-aware Material 3 Expressive tab transition (0 CPU when settled).
                let tab_idx = match self.selected_tab {
                    NavigationTab::Home => 0usize,
                    NavigationTab::Library => 1usize,
                    NavigationTab::Settings => 2usize,
                };
                if self.selected_tab != self.prev_tab {
                    let ord = |t: NavigationTab| match t {
                        NavigationTab::Home => 0i32,
                        NavigationTab::Library => 1i32,
                        NavigationTab::Settings => 2i32,
                    };
                    self.tab_dir = if ord(self.selected_tab) > ord(self.prev_tab) {
                        1.0
                    } else {
                        -1.0
                    };
                    self.prev_tab = self.selected_tab;
                    self.tab_anim = crate::anim::SpringValue::new(0.0);
                    self.scroll_vel = 0.0;
                    self.scroll_vel_ema = 0.0;
                    self.scroll_dragging = false;
                }
                let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
                if self.tab_anim.value != 1.0 || self.tab_anim.velocity != 0.0 {
                    if self.tab_anim.animate_to(1.0, crate::anim::SpringSpec::LOW_BOUNCY_MED_LOW, dt) {
                        ctx.request_repaint();
                    }
                }
                let tab_t = self.tab_anim.value.clamp(0.0, 1.0);
                let tab_slide_x = (1.0 - self.tab_anim.value) * self.tab_dir * 34.0;

                // Kinetic fling momentum scrolling (Android/iOS OverScroller feel, 0 CPU when stopped).
                let overlay_open = self.search_open
                    || self.backup_dialog.open
                    || self.sync_dialog.open
                    || self.update_prompt.is_some();
                let scroll_viewport = ui.available_rect_before_wrap();
                let max_off_prev = self.scroll_max[tab_idx];
                if !overlay_open {
                    let (primary_pressed, primary_down, primary_released, pos_opt, delta, wheel_y) =
                        ctx.input(|i| {
                            (
                                i.pointer.primary_pressed(),
                                i.pointer.primary_down(),
                                i.pointer.primary_released(),
                                i.pointer.interact_pos(),
                                i.pointer.delta(),
                                i.smooth_scroll_delta.y,
                            )
                        });
                    let inside = pos_opt
                        .map(|p| scroll_viewport.contains(p))
                        .unwrap_or(false);

                    // Tap-to-stop active fling immediately.
                    if primary_pressed && inside {
                        self.scroll_vel = 0.0;
                        self.scroll_vel_ema = 0.0;
                        self.scroll_dragging = true;
                    }
                    if primary_down && self.scroll_dragging {
                        if delta.y.abs() > 0.1 {
                            self.scroll_offsets[tab_idx] -= delta.y;
                            let inst_vel = -delta.y / dt;
                            self.scroll_vel_ema = self.scroll_vel_ema * 0.40 + inst_vel * 0.60;
                            ctx.request_repaint();
                        } else {
                            // Decay velocity if finger rests before lifting.
                            self.scroll_vel_ema *= (-14.0 * dt).exp();
                        }
                    } else if primary_released && self.scroll_dragging {
                        self.scroll_dragging = false;
                        let mut v = self.scroll_vel_ema.clamp(-5200.0, 5200.0);
                        if v.abs() > 260.0 {
                            v = (v * 1.15).clamp(-5600.0, 5600.0);
                        }
                        self.scroll_vel = if v.abs() > 80.0 { v } else { 0.0 };
                        self.scroll_vel_ema = 0.0;
                    } else if !primary_down {
                        self.scroll_dragging = false;
                    }

                    // Smooth mouse wheel input on desktop (respects Invert scroll direction).
                    if wheel_y.abs() > 0.01 && inside {
                        let sign = if is_desktop && self.state.inverse_desktop_scroll {
                            1.0
                        } else {
                            -1.0
                        };
                        self.scroll_vel = (self.scroll_vel * 0.35 + wheel_y * sign * 14.0)
                            .clamp(-4800.0, 4800.0);
                        ctx.request_repaint();
                    }
                } else {
                    self.scroll_dragging = false;
                    self.scroll_vel = 0.0;
                    self.scroll_vel_ema = 0.0;
                }

                // Coast with smooth exponential deceleration until stopped.
                if !self.scroll_dragging && self.scroll_vel.abs() > 8.0 {
                    self.scroll_offsets[tab_idx] += self.scroll_vel * dt;
                    self.scroll_vel *= (-3.4 * dt).exp();
                    ctx.request_repaint();
                } else if !self.scroll_dragging {
                    self.scroll_vel = 0.0;
                }

                if max_off_prev > 0.0 {
                    let clamped = self.scroll_offsets[tab_idx].clamp(0.0, max_off_prev);
                    if (clamped - self.scroll_offsets[tab_idx]).abs() > 0.01 {
                        self.scroll_offsets[tab_idx] = clamped;
                        self.scroll_vel = 0.0;
                    }
                } else if self.scroll_offsets[tab_idx] < 0.0 {
                    self.scroll_offsets[tab_idx] = 0.0;
                    self.scroll_vel = 0.0;
                }

                let scroll_out = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .enable_scrolling(false)
                    .vertical_scroll_offset(self.scroll_offsets[tab_idx])
                    .show(ui, |ui| {
                        ui.set_max_width(screen.width());
                        ui.set_opacity(tab_t.max(0.25));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space((left_margin + tab_slide_x).max(0.0));
                            ui.vertical(|ui| {
                                ui.set_min_width(content_w);
                                ui.set_max_width(content_w);
                                match self.selected_tab {
                                    NavigationTab::Home => {
                                        if !is_desktop {
                                            let res = search_ui::search_row(
                                                ui,
                                                &style,
                                                &self.state.search_summary(),
                                                None,
                                                Dimens::SEARCH_ROW_HEIGHT,
                                                self.home_scrolled,
                                            );
                                            if res.clicked {
                                                self.search_draft =
                                                    SearchDraft::from_state(&self.state);
                                                self.search_open = true;
                                            }
                                            if res.cleared {
                                                self.state.query.clear();
                                                self.state.include_tags.clear();
                                                self.state.exclude_tags.clear();
                                                self.state.authors.clear();
                                                let req = self.state.search_request();
                                                self.spawn_search(req, 0);
                                            }
                                            ui.add_space(12.0);
                                        }
                                        if self.state.can_go_back {
                                            if ui.button("← Back to feed").clicked() {
                                                self.state.similar_source_track = None;
                                                self.state.can_go_back = false;
                                                let req = self.state.search_request();
                                                self.spawn_search(req, 0);
                                            }
                                            ui.add_space(8.0);
                                        }
                                        if self.state.is_loading && self.state.tracks.is_empty() {
                                            let t = ui.input(|i| i.time) as f32;
                                            let phase = (t / 1.8) % 1.0;
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            let skel_count = 6usize;
                                            for i in 0..skel_count {
                                                track_card::track_skeleton(
                                                    ui,
                                                    &style,
                                                    CardGroupPosition::for_index(i, skel_count),
                                                    phase,
                                                );
                                                if i + 1 < skel_count {
                                                    ui.add_space(Dimens::CARD_CONNECTED_GAP);
                                                }
                                            }
                                            ui.ctx().request_repaint();
                                        } else if self.state.tracks.is_empty() && self.state.error.is_some() {
                                            ui.add_space(28.0);
                                            ui.vertical_centered(|ui| {
                                                ui.label(
                                                    egui::RichText::new("Could not load the feed")
                                                        .font(TypeScale::title_medium())
                                                        .color(style.colors.on_surface),
                                                );
                                                ui.add_space(6.0);
                                                if let Some(ref err) = self.state.error {
                                                    ui.label(
                                                        egui::RichText::new(err)
                                                            .font(TypeScale::body_small())
                                                            .color(style.colors.on_surface_variant),
                                                    );
                                                }
                                                ui.add_space(12.0);
                                                if ui.button("Retry").clicked() {
                                                    let req = self.state.search_request();
                                                    self.spawn_search(req, 0);
                                                }
                                            });
                                        } else {
                                            let tracks = self.state.tracks.clone();
                                            self.draw_track_list(ui, &style, tracks, true, is_desktop);
                                            if self.state.is_loading_more {
                                                ui.add_space(12.0);
                                                ui.vertical_centered(|ui| {
                                                    ui.spinner();
                                                });
                                            }
                                        }
                                    }
                                    NavigationTab::Library => {
                                        if !is_desktop {
                                            if let Some(tab) = pill_tabs::pill_tabs(
                                                ui,
                                                &style,
                                                self.library_tab,
                                                self.library_scrolled,
                                            ) {
                                                self.library_tab = tab;
                                            }
                                            ui.add_space(12.0);
                                        }
                                        let (tracks, empty_icon, empty_title, empty_sub) = match self.library_tab {
                                            LibrarySubTab::History => (
                                                self.state.history.clone(),
                                                Icon::History,
                                                "No listening history",
                                                "Tracks you play will appear here.",
                                            ),
                                            LibrarySubTab::Saved => (
                                                self.state.saved.clone(),
                                                Icon::Heart,
                                                "No saved tracks yet",
                                                "Heart a track on Home to keep it here.",
                                            ),
                                            LibrarySubTab::Downloads => (
                                                self.state.downloads.clone(),
                                                Icon::Download,
                                                "No downloads yet",
                                                "Tap download on any track to listen offline.",
                                            ),
                                        };
                                        if tracks.is_empty() {
                                            ui.add_space((screen.height() * 0.24).max(90.0));
                                            ui.vertical_centered(|ui| {
                                                let (ir, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                                                draw_icon(
                                                    ui.painter(),
                                                    empty_icon,
                                                    ir.center(),
                                                    44.0,
                                                    style.colors.on_surface_variant.linear_multiply(0.8),
                                                );
                                                ui.add_space(10.0);
                                                ui.label(
                                                    egui::RichText::new(empty_title)
                                                        .font(TypeScale::title_medium())
                                                        .color(style.colors.on_surface),
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    egui::RichText::new(empty_sub)
                                                        .font(TypeScale::body_small())
                                                        .color(style.colors.on_surface_variant),
                                                );
                                            });
                                        } else {
                                            self.draw_track_list(ui, &style, tracks, false, is_desktop);
                                        }
                                    }
                                    NavigationTab::Settings => {
                                        if !is_desktop {
                                            ui.label(
                                                egui::RichText::new("Settings")
                                                    .font(TypeScale::headline_medium())
                                                    .color(style.colors.on_surface),
                                            );
                                            ui.add_space(8.0);
                                        }
                                        let prefix = self
                                            .blocked_tag_input
                                            .trim()
                                            .to_ascii_lowercase();
                                        let now_t = ctx.input(|i| i.time);
                                        if prefix != self.last_tag_prefix {
                                            self.last_tag_prefix = prefix.clone();
                                            if prefix.is_empty() {
                                                self.tag_suggestions.clear();
                                                self.tag_query_due = None;
                                            } else {
                                                self.tag_query_due = Some(now_t + 0.22);
                                            }
                                        }
                                        if let Some(due) = self.tag_query_due {
                                            if now_t >= due {
                                                self.tag_query_due = None;
                                                let api = Arc::clone(&self.api);
                                                let tx = self.tx.clone();
                                                let p = prefix.clone();
                                                thread::spawn(move || {
                                                    if let Ok(items) = api.tag_suggestions(&p) {
                                                        let _ = tx.send(
                                                            BgEvent::TagSuggestionsLoaded(p, items),
                                                        );
                                                    }
                                                });
                                            } else {
                                                ctx.request_repaint_after(
                                                    std::time::Duration::from_millis(60),
                                                );
                                            }
                                        }
                                        let mut settings_ui = settings::SettingsUiState {
                                            blocked_tag_input: &mut self.blocked_tag_input,
                                            blocked_tags_expanded: &mut self.blocked_tags_expanded,
                                            tag_suggestions: &self.tag_suggestions,
                                            backup_is_import: &mut self.backup_is_import,
                                            backup_password: &mut self.backup_dialog.password,
                                            sync_backend: self.sync_dialog.backend,
                                            sync_enabled: !self.sync_dialog.remote_url.trim().is_empty(),
                                            auto_update_enabled: self.auto_update_enabled,
                                        };
                                        let act = settings::settings_screen(
                                            ui,
                                            &style,
                                            &self.state,
                                            &mut settings_ui,
                                            is_desktop,
                                            is_desktop,
                                        );
                                        if act.add_blocked_tag.is_some() {
                                            self.tag_suggestions.clear();
                                            self.last_tag_prefix.clear();
                                            self.tag_query_due = None;
                                        }
                                        if let Some(theme) = act.set_theme {
                                            self.state.theme = theme;
                                            self.persist_prefs();
                                        }
                                        if act.toggle_media_session {
                                            self.state.media_session_service_enabled =
                                                !self.state.media_session_service_enabled;
                                            self.persist_prefs();
                                        }
                                        if act.toggle_inverse_scroll {
                                            self.state.inverse_desktop_scroll =
                                                !self.state.inverse_desktop_scroll;
                                            self.persist_prefs();
                                        }
                                        if act.toggle_auto_update {
                                            self.auto_update_enabled = !self.auto_update_enabled;
                                        }
                                        if let Some(tag) = act.add_blocked_tag {
                                            if !self.state.blocked_tags.contains(&tag) {
                                                self.state.blocked_tags.push(tag);
                                                self.persist_prefs();
                                            }
                                        }
                                        if let Some(tag) = act.remove_blocked_tag {
                                            self.state.blocked_tags.retain(|t| t != &tag);
                                            self.persist_prefs();
                                        }
                                        if act.clear_downloads {
                                            self.state.downloads.clear();
                                            self.persist_prefs();
                                        }
                                        if act.clear_hotaudio {
                                            self.state.hotaudio_connected = false;
                                            self.show_toast(ctx, "Cleared Hotaudio clearance", false);
                                        }
                                        if act.clear_audiochan {
                                            self.state.audiochan_connected = false;
                                            self.show_toast(ctx, "Cleared Audiochan clearance", false);
                                        }
                                        if act.verify_hotaudio {
                                            self.show_toast(ctx, "Open a Hotaudio link in browser to verify clearance", false);
                                        }
                                        if act.verify_audiochan {
                                            self.show_toast(ctx, "Open an Audiochan link in browser to verify clearance", false);
                                        }
                                        if let Some(backend) = act.set_sync_backend {
                                            self.sync_dialog.backend = backend;
                                        }
                                        if act.sync_now {
                                            if self.sync_dialog.remote_url.trim().is_empty() {
                                                self.sync_dialog.open = true;
                                            } else {
                                                self.spawn_sync();
                                            }
                                        }
                                        if act.disable_sync {
                                            self.sync_dialog.remote_url.clear();
                                            self.sync_dialog.auth_token.clear();
                                            self.show_toast(ctx, "Sync disabled", false);
                                        }
                                        if act.export_backup || act.copy_backup {
                                            let backup = DawngasmBackup::from_library(
                                                &self.state.saved,
                                                &self.state.history,
                                                &self.state.blocked_tags,
                                                &self.state.sort,
                                                &self.state.window,
                                            );
                                            match backup.to_encrypted(&self.backup_dialog.password, BackupKdfParams::default()) {
                                                Ok(enc) => {
                                                    self.backup_dialog.payload_text = enc.clone();
                                                    if act.copy_backup {
                                                        ctx.copy_text(enc);
                                                        self.show_toast(ctx, "Encrypted backup copied to clipboard", false);
                                                    } else {
                                                        self.backup_dialog.open = true;
                                                    }
                                                }
                                                Err(e) => self.show_toast(ctx, e.to_string(), true),
                                            }
                                        }
                                        if act.import_backup {
                                            self.backup_dialog.open = true;
                                        }
                                        if act.refresh_feed {
                                            let req = self.state.search_request();
                                            self.spawn_search(req, 0);
                                        }
                                        if act.open_backup {
                                            self.backup_dialog.open = true;
                                        }
                                        if act.open_sync {
                                            self.sync_dialog.open = true;
                                        }
                                        if act.check_updates {
                                            self.spawn_update_check();
                                        }
                                        if let Some(msg) = act.notify {
                                            self.show_toast(ctx, msg, false);
                                        }
                                    }
                                }
                                ui.add_space(160.0);
                            });
                        });
                    });

                let max_off = (scroll_out.content_size.y - scroll_out.inner_rect.height()).max(0.0);
                self.scroll_max[tab_idx] = max_off;
                if self.scroll_offsets[tab_idx] > max_off {
                    self.scroll_offsets[tab_idx] = max_off;
                    self.scroll_vel = 0.0;
                }
                // Keep scrollbar-thumb drags in sync.
                if !self.scroll_dragging && self.scroll_vel == 0.0 && (scroll_out.state.offset.y - self.scroll_offsets[tab_idx]).abs() > 1.0 {
                    self.scroll_offsets[tab_idx] = scroll_out.state.offset.y.clamp(0.0, max_off);
                }

                let scrolled = scroll_out.state.offset.y > 8.0;
                match self.selected_tab {
                    NavigationTab::Home => {
                        self.home_scrolled = scrolled;
                        if max_off > 40.0
                            && scroll_out.state.offset.y >= max_off - 280.0
                            && self.state.has_more
                            && !self.state.is_loading
                            && !self.state.is_loading_more
                            && !self.state.can_go_back
                        {
                            let req = self.state.search_request();
                            let next_page = self.state.page + 1;
                            self.spawn_search(req, next_page);
                        }
                    }
                    NavigationTab::Library => self.library_scrolled = scrolled,
                    NavigationTab::Settings => {}
                }

                let avail = ui.max_rect();
                // Soft bottom veil behind floating MiniPlayer so scrolled rows don't peek beneath it.
                if self.state.player.current_track.is_some() {
                    let veil_h = 26.0;
                    let veil_rect = Rect::from_min_max(
                        pos2(avail.left(), avail.bottom() - veil_h),
                        avail.max,
                    );
                    ui.painter().rect_filled(veil_rect, 0.0, style.colors.background);
                }

                let is_saved = self
                    .state
                    .player
                    .current_track
                    .as_ref()
                    .map(|t| self.state.is_saved(&t.id))
                    .unwrap_or(false);
                let mp_action = mini_player::mini_player(
                    ui,
                    &style,
                    &self.state.player,
                    &self.state.progress,
                    is_saved,
                    &mut self.mini_player_expanded,
                    avail,
                );
                if mp_action.toggle_play_pause {
                    self.audio.toggle_play_pause();
                }
                if mp_action.toggle_save {
                    if let Some(cur) = self.state.player.current_track.clone() {
                        self.toggle_save(&cur);
                    }
                }
                if mp_action.next_track {
                    self.next_track();
                }
                if mp_action.dismiss {
                    self.audio.stop();
                    self.state.player.current_track = None;
                    self.mini_player_expanded = false;
                }
                if let Some(ms) = mp_action.seek_ms {
                    self.audio.seek_to(ms);
                }

                if !is_desktop && self.selected_tab == NavigationTab::Home {
                    let mp_offset = if self.state.player.current_track.is_some() {
                        if self.mini_player_expanded {
                            164.0
                        } else {
                            88.0
                        }
                    } else {
                        16.0
                    };
                    let fab_center = pos2(
                        avail.right() - 16.0 - Dimens::FAB_SIZE * 0.5,
                        avail.bottom() - mp_offset - Dimens::FAB_SIZE * 0.5,
                    );
                    if search_ui::search_fab(ui, &style, fab_center) {
                        self.search_draft = SearchDraft::from_state(&self.state);
                        self.search_open = true;
                    }
                }
            });

        match search_ui::search_sheet(
            ctx,
            &style,
            &mut self.search_draft,
            is_desktop,
            screen,
            self.search_open,
        ) {
            search_ui::SearchSheetEvent::None => {}
            search_ui::SearchSheetEvent::Close => self.search_open = false,
            search_ui::SearchSheetEvent::ClearAll => {
                self.search_draft = SearchDraft::default();
                self.search_draft.sort = SearchSyntax::DEFAULT_SORT.to_string();
                self.search_draft.window = SearchSyntax::DEFAULT_WINDOW.to_string();
            }
            search_ui::SearchSheetEvent::Apply => {
                let parsed = SearchSyntax::parse(&self.search_draft.text);
                self.state.query = parsed.text;
                self.state.sort = parsed
                    .sort
                    .unwrap_or_else(|| self.search_draft.sort.clone());
                self.state.window = parsed
                    .window
                    .unwrap_or_else(|| self.search_draft.window.clone());
                self.state.include_tags =
                    SearchSyntax::parse_tag_list(&self.search_draft.include_tags);
                self.state.exclude_tags =
                    SearchSyntax::parse_tag_list(&self.search_draft.exclude_tags);
                self.state.authors =
                    SearchSyntax::parse_author_list(&self.search_draft.authors);
                self.state.hosts = parsed.hosts;
                self.state.exclude_hosts = parsed.exclude_hosts;
                self.state.similar_source_track = None;
                self.state.can_go_back = false;
                self.search_open = false;
                let req = self.state.search_request();
                self.spawn_search(req, 0);
            }
        }

        if self.backup_dialog.open {
            match dialogs::backup_dialog(ctx, &style, &mut self.backup_dialog, screen) {
                dialogs::BackupDialogEvent::None => {}
                dialogs::BackupDialogEvent::Close => self.backup_dialog.open = false,
                dialogs::BackupDialogEvent::Export => {
                    let backup = DawngasmBackup::from_library(
                        &self.state.saved,
                        &self.state.history,
                        &self.state.blocked_tags,
                        &self.state.sort,
                        &self.state.window,
                    );
                    match backup.to_encrypted(&self.backup_dialog.password, BackupKdfParams::default()) {
                        Ok(enc) => {
                            self.backup_dialog.payload_text = enc;
                            self.backup_dialog.status = Some("Encrypted backup generated!".into());
                            self.backup_dialog.is_error = false;
                        }
                        Err(e) => {
                            self.backup_dialog.status = Some(e.to_string());
                            self.backup_dialog.is_error = true;
                        }
                    }
                }
                dialogs::BackupDialogEvent::Import => {
                    match DawngasmBackup::from_encrypted(
                        &self.backup_dialog.payload_text,
                        &self.backup_dialog.password,
                    ) {
                        Ok(remote) => {
                            let local = DawngasmBackup::from_library(
                                &self.state.saved,
                                &self.state.history,
                                &self.state.blocked_tags,
                                &self.state.sort,
                                &self.state.window,
                            );
                            let merged = local.merge_with(&remote);
                            self.state.saved = merged.active_saved_tracks();
                            self.state.history = merged.active_history_tracks();
                            self.state.blocked_tags = merged.active_blocked_tags();
                            self.persist_prefs();
                            self.backup_dialog.status = Some("Backup imported & merged!".into());
                            self.backup_dialog.is_error = false;
                        }
                        Err(e) => {
                            self.backup_dialog.status = Some(e.to_string());
                            self.backup_dialog.is_error = true;
                        }
                    }
                }
            }
        }

        if self.sync_dialog.open {
            match dialogs::sync_dialog(ctx, &style, &mut self.sync_dialog, screen) {
                dialogs::SyncDialogEvent::None => {}
                dialogs::SyncDialogEvent::Close => self.sync_dialog.open = false,
                dialogs::SyncDialogEvent::SyncNow => self.spawn_sync(),
            }
        }

        if let Some(info) = self.update_prompt.clone() {
            match dialogs::update_dialog(ctx, &style, &info, screen) {
                dialogs::UpdateDialogEvent::None => {}
                dialogs::UpdateDialogEvent::Dismiss => self.update_prompt = None,
                dialogs::UpdateDialogEvent::OpenRelease => {
                    ctx.open_url(egui::OpenUrl::new_tab(info.release_url));
                    self.update_prompt = None;
                }
            }
        }

        if let Some(ref msg) = self.state.message {
            dialogs::toast_overlay(ctx, &style, msg, screen);
        }

        // Sync Android soft keyboard with egui TextEdit focus.
        let wants_ime = ctx.wants_keyboard_input() || ctx.output(|o| o.ime.is_some());
        if wants_ime != self.last_ime_visible {
            self.last_ime_visible = wants_ime;
            crate::set_soft_keyboard_visible(wants_ime);
        }
    }
}
