#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod config;
mod hotkeys;
mod os_shortcuts;
mod tray;

use actions::{execute_action, set_autostart};
use config::{
    config_path, format_hotkey, ActionKind, AppConfig, Category, HotkeyEntry, SystemActionKind,
    MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};
use eframe::egui;
use hotkeys::{HotkeyEngine, HotkeyEvent};
use os_shortcuts::{find_os_conflict, OS_CATEGORIES, WINDOWS_SHORTCUTS};
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tray::{AppTray, TrayAction};

const BG_CANVAS: egui::Color32 = egui::Color32::from_rgb(15, 16, 15);
const BG_SURFACE: egui::Color32 = egui::Color32::from_rgb(22, 24, 22);
const BG_ELEVATED: egui::Color32 = egui::Color32::from_rgb(30, 33, 30);
const BORDER_HAIR: egui::Color32 = egui::Color32::from_rgb(34, 38, 34);
const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(237, 241, 237);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(142, 150, 142);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(5, 168, 100);
const ACCENT_BRIGHT: egui::Color32 = egui::Color32::from_rgb(15, 191, 117);
const DANGER: egui::Color32 = egui::Color32::from_rgb(244, 63, 94);
const WARN: egui::Color32 = egui::Color32::from_rgb(245, 158, 11);

fn ensure_single_instance() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\Quickey_SingleInstance_v1"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let _h = CreateMutexW(None, false, PCWSTR(name.as_ptr()));
        return GetLastError() != ERROR_ALREADY_EXISTS;
    }
    #[cfg(not(windows))]
    true
}

fn main() -> eframe::Result {
    if !ensure_single_instance() {
        return Ok(());
    }
    let cfg = AppConfig::load();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut vp = egui::ViewportBuilder::default()
        .with_title("Quickey")
        .with_inner_size([
            cfg.window_width.unwrap_or(1040.0).max(760.0),
            cfg.window_height.unwrap_or(680.0).max(480.0),
        ])
        .with_min_inner_size([760.0, 480.0]);
    if let (Some(x), Some(y)) = (cfg.window_x, cfg.window_y) {
        if x > -3000.0 && y > -3000.0 && x < 8000.0 && y < 8000.0 {
            vp = vp.with_position([x, y]);
        }
    }
    if cfg.window_maximized {
        vp = vp.with_maximized(true);
    }
    if let Some(ic) = icon {
        vp = vp.with_icon(ic);
    }
    let options = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };

    eframe::run_native(
        "Quickey",
        options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "instrument_sans".to_owned(),
                std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                    "../assets/InstrumentSans.ttf"
                ))),
            );
            fonts.font_data.insert(
                "geist_mono".to_owned(),
                std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                    "../assets/GeistMono.ttf"
                ))),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "instrument_sans".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "geist_mono".to_owned());
            cc.egui_ctx.set_fonts(fonts);

            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = BG_CANVAS;
            visuals.window_fill = BG_SURFACE;
            visuals.extreme_bg_color = egui::Color32::from_rgb(11, 12, 11);
            visuals.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(5, 168, 100, 75);
            visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT_BRIGHT);
            visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER_HAIR);
            visuals.widgets.inactive.bg_fill = BG_ELEVATED;
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(40, 45, 40);
            visuals.widgets.active.bg_fill = ACCENT;
            visuals.hyperlink_color = ACCENT_BRIGHT;
            cc.egui_ctx.set_visuals(visuals);
            cc.egui_ctx.set_zoom_factor(cfg.zoom.clamp(0.7, 1.8));

            Ok(Box::new(QuickeyApp::new(cfg)))
        }),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Hotkeys,
    OsShortcuts,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionTypeChoice {
    App,
    Url,
    Folder,
    Command,
    Snippet,
    System,
}

struct EditorState {
    editing_id: Option<u32>,
    name: String,
    modifiers: u32,
    vk: u32,
    recording: bool,
    category: Category,
    enabled: bool,
    notes: String,
    action_type: ActionTypeChoice,
    app_path: String,
    app_args: String,
    app_focus: bool,
    url: String,
    folder_path: String,
    command: String,
    cmd_hidden: bool,
    snippet: String,
    sys_kind: SystemActionKind,
    error: Option<String>,
}

impl EditorState {
    fn new_blank() -> Self {
        Self {
            editing_id: None,
            name: String::new(),
            modifiers: MOD_CONTROL | MOD_ALT,
            vk: 0,
            recording: true,
            category: Category::Apps,
            enabled: true,
            notes: String::new(),
            action_type: ActionTypeChoice::App,
            app_path: String::new(),
            app_args: String::new(),
            app_focus: true,
            url: "https://".into(),
            folder_path: "E:\\Projects".into(),
            command: String::new(),
            cmd_hidden: true,
            snippet: String::new(),
            sys_kind: SystemActionKind::MuteToggle,
            error: None,
        }
    }

    fn from_entry(e: &HotkeyEntry) -> Self {
        let mut s = Self::new_blank();
        s.editing_id = Some(e.id);
        s.name = e.name.clone();
        s.modifiers = e.modifiers;
        s.vk = e.vk;
        s.recording = false;
        s.category = e.category.clone();
        s.enabled = e.enabled;
        s.notes = e.notes.clone();
        match &e.action {
            ActionKind::LaunchApp {
                path,
                args,
                focus_existing,
            } => {
                s.action_type = ActionTypeChoice::App;
                s.app_path = path.clone();
                s.app_args = args.clone();
                s.app_focus = *focus_existing;
            }
            ActionKind::OpenUrl { url } => {
                s.action_type = ActionTypeChoice::Url;
                s.url = url.clone();
            }
            ActionKind::OpenFolder { path } => {
                s.action_type = ActionTypeChoice::Folder;
                s.folder_path = path.clone();
            }
            ActionKind::RunCommand { command, hidden } => {
                s.action_type = ActionTypeChoice::Command;
                s.command = command.clone();
                s.cmd_hidden = *hidden;
            }
            ActionKind::PasteSnippet { text } => {
                s.action_type = ActionTypeChoice::Snippet;
                s.snippet = text.clone();
            }
            ActionKind::SystemAction { kind } => {
                s.action_type = ActionTypeChoice::System;
                s.sys_kind = kind.clone();
            }
        }
        s
    }

    fn build_action(&self) -> Result<ActionKind, String> {
        match self.action_type {
            ActionTypeChoice::App => {
                if self.app_path.trim().is_empty() {
                    return Err("App executable path is required".into());
                }
                Ok(ActionKind::LaunchApp {
                    path: self.app_path.trim().to_string(),
                    args: self.app_args.trim().to_string(),
                    focus_existing: self.app_focus,
                })
            }
            ActionTypeChoice::Url => {
                if self.url.trim().is_empty() || self.url.trim() == "https://" {
                    return Err("Website URL is required".into());
                }
                Ok(ActionKind::OpenUrl {
                    url: self.url.trim().to_string(),
                })
            }
            ActionTypeChoice::Folder => {
                if self.folder_path.trim().is_empty() {
                    return Err("Folder or file path is required".into());
                }
                Ok(ActionKind::OpenFolder {
                    path: self.folder_path.trim().to_string(),
                })
            }
            ActionTypeChoice::Command => {
                if self.command.trim().is_empty() {
                    return Err("Command is required".into());
                }
                Ok(ActionKind::RunCommand {
                    command: self.command.trim().to_string(),
                    hidden: self.cmd_hidden,
                })
            }
            ActionTypeChoice::Snippet => {
                if self.snippet.is_empty() {
                    return Err("Snippet text is required".into());
                }
                Ok(ActionKind::PasteSnippet {
                    text: self.snippet.clone(),
                })
            }
            ActionTypeChoice::System => Ok(ActionKind::SystemAction {
                kind: self.sys_kind.clone(),
            }),
        }
    }
}

struct QuickeyApp {
    cfg: AppConfig,
    engine: HotkeyEngine,
    tray: Option<AppTray>,
    statuses: HashMap<u32, Result<(), String>>,
    tab: Tab,
    search: String,
    cat_filter: Option<Category>,
    os_search: String,
    os_cat: &'static str,
    editor: Option<EditorState>,
    toast: Option<(String, Instant)>,
    hidden_to_tray: bool,
}

impl QuickeyApp {
    fn new(cfg: AppConfig) -> Self {
        let enabled_count = cfg.hotkeys.iter().filter(|h| h.enabled).count();
        let engine = HotkeyEngine::start(cfg.hotkeys.clone(), cfg.paused);
        let tray = AppTray::new(enabled_count, cfg.paused);
        Self {
            cfg,
            engine,
            tray,
            statuses: HashMap::new(),
            tab: Tab::Hotkeys,
            search: String::new(),
            cat_filter: None,
            os_search: String::new(),
            os_cat: "All",
            editor: None,
            toast: None,
            hidden_to_tray: false,
        }
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn sync_and_save(&mut self) {
        let _ = self.cfg.save();
        self.engine.sync(self.cfg.hotkeys.clone(), self.cfg.paused);
        if let Some(tray) = &self.tray {
            let active_n = self.cfg.hotkeys.iter().filter(|h| h.enabled).count();
            tray.update_state(active_n, self.cfg.paused);
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        let mut changed = false;
        while let Ok(evt) = self.engine.rx.try_recv() {
            match evt {
                HotkeyEvent::Triggered(id) => {
                    // Action already fired directly in the WM_HOTKEY thread (<0.1ms)!
                    // Here we only update hit statistics.
                    if let Some(entry) = self.cfg.hotkeys.iter_mut().find(|h| h.id == id) {
                        entry.hit_count += 1;
                        entry.last_used_ts = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .ok()
                            .map(|d| d.as_secs());
                        changed = true;
                    }
                }
                HotkeyEvent::Statuses(map) => {
                    let active_n = map.values().filter(|r| r.is_ok()).count();
                    self.statuses = map;
                    if let Some(tray) = &self.tray {
                        tray.update_state(active_n, self.cfg.paused);
                    }
                }
            }
        }
        if changed {
            let _ = self.cfg.save();
        }

        let mut tray_actions = Vec::new();
        if let Some(tray) = &self.tray {
            while let Some(action) = tray.poll() {
                tray_actions.push(action);
            }
        }
        for action in tray_actions {
            match action {
                TrayAction::Show => {
                    self.hidden_to_tray = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::TogglePause => {
                    self.cfg.paused = !self.cfg.paused;
                    let msg = if self.cfg.paused {
                        "All hotkeys paused"
                    } else {
                        "All hotkeys resumed"
                    };
                    self.sync_and_save();
                    self.notify(msg);
                }
                TrayAction::Reload => {
                    self.engine.sync(self.cfg.hotkeys.clone(), self.cfg.paused);
                    self.notify("Reloaded all global hotkeys");
                }
                TrayAction::Quit => {
                    self.persist_window_state(ctx);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    std::process::exit(0);
                }
            }
        }
    }

    fn persist_window_state(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            let vp = i.viewport();
            let maximized = vp.maximized.unwrap_or(false);
            self.cfg.window_maximized = maximized;
            if !maximized {
                if let Some(rect) = vp.inner_rect {
                    if rect.width() >= 600.0 && rect.height() >= 400.0 {
                        self.cfg.window_width = Some(rect.width());
                        self.cfg.window_height = Some(rect.height());
                    }
                }
                if let Some(outer) = vp.outer_rect {
                    if outer.min.x > -3000.0 && outer.min.y > -3000.0 {
                        self.cfg.window_x = Some(outer.min.x);
                        self.cfg.window_y = Some(outer.min.y);
                    }
                }
            }
        });
        let _ = self.cfg.save();
    }

    fn handle_zoom(&mut self, ctx: &egui::Context) {
        let mut delta = 0.0f32;
        let mut reset = false;
        ctx.input(|i| {
            if i.modifiers.ctrl || i.modifiers.mac_cmd {
                if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                    delta += 0.1;
                }
                if i.key_pressed(egui::Key::Minus) {
                    delta -= 0.1;
                }
                if i.key_pressed(egui::Key::Num0) {
                    reset = true;
                }
                if i.smooth_scroll_delta.y.abs() > 0.5 && i.modifiers.ctrl {
                    delta += if i.smooth_scroll_delta.y > 0.0 { 0.08 } else { -0.08 };
                }
            }
        });
        if reset || delta.abs() > 0.001 {
            let next = if reset {
                1.0
            } else {
                (self.cfg.zoom + delta).clamp(0.7, 1.8)
            };
            self.cfg.zoom = (next * 100.0).round() / 100.0;
            ctx.set_zoom_factor(self.cfg.zoom);
            let _ = self.cfg.save();
        }
    }

    fn capture_recorded_key(&mut self, ctx: &egui::Context) {
        let Some(ed) = self.editor.as_mut() else {
            return;
        };
        if !ed.recording {
            return;
        }
        ctx.input(|i| {
            let mut mods = 0u32;
            if i.modifiers.ctrl {
                mods |= MOD_CONTROL;
            }
            if i.modifiers.alt {
                mods |= MOD_ALT;
            }
            if i.modifiers.shift {
                mods |= MOD_SHIFT;
            }
            if i.modifiers.mac_cmd || i.modifiers.command && !i.modifiers.ctrl {
                mods |= MOD_WIN;
            }
            for ev in &i.events {
                if let egui::Event::Key {
                    key, pressed: true, repeat: false, ..
                } = ev
                {
                    if *key == egui::Key::Escape && mods == 0 {
                        ed.recording = false;
                        return;
                    }
                    if let Some(vk) = egui_key_to_vk(*key) {
                        ed.modifiers = mods;
                        ed.vk = vk;
                        ed.recording = false;
                        ed.error = None;
                        return;
                    }
                }
            }
        });
    }
}

impl eframe::App for QuickeyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_events(&ctx);
        self.handle_zoom(&ctx);
        if ctx.input(|i| i.viewport().close_requested()) {
            self.persist_window_state(&ctx);
            if self.cfg.close_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.hidden_to_tray = true;
            }
        }
        self.capture_recorded_key(&ctx);

        // Direct WM_HOTKEY dispatch handles triggers immediately (<0.1ms), so the UI only
        // polls lightly for stats and tray clicks -> true ~0% idle CPU!
        let poll_ms = if self.hidden_to_tray { 500 } else { 250 };
        ctx.request_repaint_after(Duration::from_millis(poll_ms));

        // Top Header Bar
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .stroke(egui::Stroke::new(1.0, BORDER_HAIR)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Quickey")
                            .size(16.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    let active_count = self
                        .cfg
                        .hotkeys
                        .iter()
                        .filter(|h| !self.cfg.paused && h.enabled && matches!(self.statuses.get(&h.id), Some(Ok(()))))
                        .count();
                    let pill_color = if self.cfg.paused { WARN } else { ACCENT_BRIGHT };
                    let pill_txt = if self.cfg.paused {
                        "PAUSED".into()
                    } else {
                        format!("{active_count} ACTIVE")
                    };
                    egui::Frame::new()
                        .fill(pill_color.linear_multiply(0.14))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(pill_txt)
                                    .size(10.0)
                                    .strong()
                                    .color(pill_color),
                            );
                        });

                    ui.add_space(16.0);
                    for (t, label) in [
                        (Tab::Hotkeys, "My Hotkeys"),
                        (Tab::OsShortcuts, "Windows OS Shortcuts"),
                        (Tab::Settings, "Settings"),
                    ] {
                        let selected = self.tab == t;
                        let btn = egui::Button::new(
                            egui::RichText::new(label)
                                .size(12.5)
                                .color(if selected { TEXT_PRIMARY } else { TEXT_MUTED }),
                        )
                        .fill(if selected { BG_ELEVATED } else { egui::Color32::TRANSPARENT })
                        .stroke(if selected {
                            egui::Stroke::new(1.0, ACCENT)
                        } else {
                            egui::Stroke::NONE
                        })
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui.add(btn).clicked() {
                            self.tab = t;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let add_btn = egui::Button::new(
                            egui::RichText::new("+ New Hotkey")
                                .size(12.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(ACCENT)
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui.add(add_btn).clicked() {
                            self.editor = Some(EditorState::new_blank());
                        }

                        let pause_txt = if self.cfg.paused { "Resume" } else { "Pause All" };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(pause_txt).size(11.5).color(TEXT_MUTED),
                                )
                                .fill(BG_ELEVATED)
                                .corner_radius(egui::CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            self.cfg.paused = !self.cfg.paused;
                            let m = if self.cfg.paused {
                                "Paused all hotkeys"
                            } else {
                                "Resumed all hotkeys"
                            };
                            self.sync_and_save();
                            self.notify(m);
                        }
                    });
                });
            });

        // Bottom Toast Bar
        if let Some((msg, at)) = &self.toast {
            if at.elapsed() < Duration::from_secs(3) {
                egui::Panel::bottom("toast")
                    .frame(
                        egui::Frame::new()
                            .fill(BG_SURFACE)
                            .inner_margin(egui::Margin::symmetric(16, 6))
                            .stroke(egui::Stroke::new(1.0, ACCENT)),
                    )
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(msg).size(11.5).color(ACCENT_BRIGHT));
                    });
            } else {
                self.toast = None;
            }
        }

        // Main Content
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_CANVAS)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| match self.tab {
                Tab::Hotkeys => self.render_hotkeys_tab(ui),
                Tab::OsShortcuts => self.render_os_tab(ui),
                Tab::Settings => self.render_settings_tab(ui),
            });

        // Add/Edit Modal
        self.render_editor_modal(&ctx);
    }
}

impl QuickeyApp {
    fn render_hotkeys_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Filter hotkeys, actions, or combos...")
                    .desired_width(280.0),
            );
            ui.add_space(6.0);
            let all_sel = self.cat_filter.is_none();
            if ui
                .selectable_label(all_sel, egui::RichText::new("All").size(11.5))
                .clicked()
            {
                self.cat_filter = None;
            }
            for cat in Category::ALL {
                let sel = self.cat_filter.as_ref() == Some(cat);
                if ui
                    .selectable_label(sel, egui::RichText::new(cat.label()).size(11.5))
                    .clicked()
                {
                    self.cat_filter = Some(cat.clone());
                }
            }
        });
        ui.add_space(10.0);

        let q = self.search.trim().to_lowercase();
        let filtered_indices: Vec<usize> = self
            .cfg
            .hotkeys
            .iter()
            .enumerate()
            .filter(|(_, h)| {
                if let Some(ref c) = self.cat_filter {
                    if &h.category != c {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                h.name.to_lowercase().contains(&q)
                    || h.hotkey_label.to_lowercase().contains(&q)
                    || h.action.summary().to_lowercase().contains(&q)
            })
            .map(|(idx, _)| idx)
            .collect();

        let mut toggle_id: Option<u32> = None;
        let mut edit_entry: Option<HotkeyEntry> = None;
        let mut delete_id: Option<u32> = None;
        let mut test_action: Option<ActionKind> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            if filtered_indices.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("No hotkeys match this filter.")
                            .size(13.0)
                            .color(TEXT_MUTED),
                    );
                });
                return;
            }
            for idx in filtered_indices {
                let entry = &self.cfg.hotkeys[idx];
                let status = self.statuses.get(&entry.id);
                let is_conflict = matches!(status, Some(Err(_)));
                let is_active = !self.cfg.paused && entry.enabled && matches!(status, Some(Ok(())));
                let dot_color = if !entry.enabled || self.cfg.paused {
                    TEXT_MUTED
                } else if is_conflict {
                    DANGER
                } else if is_active {
                    ACCENT_BRIGHT
                } else {
                    WARN
                };

                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if is_conflict {
                            DANGER.linear_multiply(0.55)
                        } else {
                            BORDER_HAIR
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Status dot
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.0, dot_color);

                            // Keycap pill
                            egui::Frame::new()
                                .fill(BG_ELEVATED)
                                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(52, 58, 52)))
                                .corner_radius(egui::CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&entry.hotkey_label)
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5)
                                            .strong()
                                            .color(if entry.enabled {
                                                ACCENT_BRIGHT
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    );
                                });

                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&entry.name)
                                            .size(13.0)
                                            .strong()
                                            .color(if entry.enabled {
                                                TEXT_PRIMARY
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {}",
                                            entry.category.label(),
                                            entry.action.kind_label()
                                        ))
                                        .size(10.5)
                                        .color(TEXT_MUTED),
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(entry.action.summary())
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                                if let Some(Err(msg)) = status {
                                    ui.label(
                                        egui::RichText::new(format!("Conflict: {msg}"))
                                            .size(10.5)
                                            .color(DANGER),
                                    );
                                } else if let Some(os) = find_os_conflict(&entry.hotkey_label) {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Note: Overlaps Windows shortcut ({})",
                                            os.description
                                        ))
                                        .size(10.5)
                                        .color(WARN),
                                    );
                                }
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .small_button(egui::RichText::new("Delete").color(DANGER))
                                    .clicked()
                                {
                                    delete_id = Some(entry.id);
                                }
                                if ui.small_button("Edit").clicked() {
                                    edit_entry = Some(entry.clone());
                                }
                                if ui.small_button("Test").clicked() {
                                    test_action = Some(entry.action.clone());
                                }
                                let toggle_lbl = if entry.enabled { "On" } else { "Off" };
                                let tbtn = egui::Button::new(
                                    egui::RichText::new(toggle_lbl).size(11.0).color(
                                        if entry.enabled {
                                            ACCENT_BRIGHT
                                        } else {
                                            TEXT_MUTED
                                        },
                                    ),
                                )
                                .fill(if entry.enabled {
                                    ACCENT.linear_multiply(0.18)
                                } else {
                                    BG_ELEVATED
                                })
                                .corner_radius(egui::CornerRadius::same(5));
                                if ui.add(tbtn).clicked() {
                                    toggle_id = Some(entry.id);
                                }
                                if entry.hit_count > 0 {
                                    ui.label(
                                        egui::RichText::new(format!("{}x", entry.hit_count))
                                            .family(egui::FontFamily::Monospace)
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                    );
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        });

        if let Some(id) = toggle_id {
            if let Some(h) = self.cfg.hotkeys.iter_mut().find(|x| x.id == id) {
                h.enabled = !h.enabled;
            }
            self.sync_and_save();
        }
        if let Some(e) = edit_entry {
            self.editor = Some(EditorState::from_entry(&e));
        }
        if let Some(id) = delete_id {
            self.cfg.hotkeys.retain(|x| x.id != id);
            self.sync_and_save();
            self.notify("Deleted hotkey");
        }
        if let Some(a) = test_action {
            execute_action(a);
            self.notify("Triggered hotkey action");
        }
    }

    fn render_os_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.os_search)
                    .hint_text("Search 76 built-in Windows 10/11 shortcuts...")
                    .desired_width(300.0),
            );
            ui.add_space(6.0);
            for cat in OS_CATEGORIES {
                if ui
                    .selectable_label(self.os_cat == *cat, egui::RichText::new(*cat).size(11.5))
                    .clicked()
                {
                    self.os_cat = cat;
                }
            }
        });
        ui.add_space(10.0);

        let q = self.os_search.trim().to_lowercase();
        let custom_labels: Vec<String> = self
            .cfg
            .hotkeys
            .iter()
            .filter(|h| h.enabled)
            .map(|h| h.hotkey_label.to_lowercase())
            .collect();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for s in WINDOWS_SHORTCUTS {
                if self.os_cat != "All" && s.category != self.os_cat {
                    continue;
                }
                if !q.is_empty()
                    && !s.keys.to_lowercase().contains(&q)
                    && !s.description.to_lowercase().contains(&q)
                    && !s.category.to_lowercase().contains(&q)
                {
                    continue;
                }
                let overlaps = custom_labels.iter().any(|l| l == &s.keys.to_lowercase());
                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if overlaps { WARN.linear_multiply(0.55) } else { BORDER_HAIR },
                    ))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.allocate_ui(egui::vec2(148.0, 22.0), |ui| {
                                egui::Frame::new()
                                    .fill(BG_ELEVATED)
                                    .corner_radius(egui::CornerRadius::same(4))
                                    .inner_margin(egui::Margin::symmetric(7, 2))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(s.keys)
                                                .family(egui::FontFamily::Monospace)
                                                .size(11.0)
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                    });
                            });
                            ui.label(egui::RichText::new(s.description).size(12.0).color(TEXT_PRIMARY));
                            if overlaps {
                                ui.label(
                                    egui::RichText::new("Used by Quickey")
                                        .size(10.0)
                                        .strong()
                                        .color(WARN),
                                );
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Copy").clicked() {
                                    ui.ctx().copy_text(s.keys.to_string());
                                    self.notify(format!("Copied {}", s.keys));
                                }
                                ui.label(egui::RichText::new(s.category).size(10.5).color(TEXT_MUTED));
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        });
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        let total_hits: u64 = self.cfg.hotkeys.iter().map(|h| h.hit_count).sum();
        let active_n = self.cfg.hotkeys.iter().filter(|h| h.enabled).count();

        egui::Frame::new()
            .fill(BG_SURFACE)
            .stroke(egui::Stroke::new(1.0, BORDER_HAIR))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Startup & Behavior").size(14.0).strong());
                ui.add_space(10.0);

                let mut autostart = self.cfg.start_with_windows;
                if ui
                    .checkbox(&mut autostart, "Launch Quickey automatically when Windows starts")
                    .changed()
                {
                    match set_autostart(autostart) {
                        Ok(()) => {
                            self.cfg.start_with_windows = autostart;
                            let _ = self.cfg.save();
                            self.notify(if autostart {
                                "Enabled Windows startup"
                            } else {
                                "Disabled Windows startup"
                            });
                        }
                        Err(e) => self.notify(format!("Autostart error: {e}")),
                    }
                }
                let mut paused = self.cfg.paused;
                if ui.checkbox(&mut paused, "Pause all global hotkeys").changed() {
                    self.cfg.paused = paused;
                    self.sync_and_save();
                }
                let mut close_tray = self.cfg.close_to_tray;
                if ui
                    .checkbox(&mut close_tray, "Minimize to system tray on close (keeps hotkeys active)")
                    .changed()
                {
                    self.cfg.close_to_tray = close_tray;
                    let _ = self.cfg.save();
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Stats & Storage").size(14.0).strong());
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Configured: {}  |  Enabled: {}  |  Total triggers: {}  |  Zoom: {:.0}%",
                        self.cfg.hotkeys.len(),
                        active_n,
                        total_hits,
                        self.cfg.zoom * 100.0
                    ))
                    .family(egui::FontFamily::Monospace)
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                if let Some(p) = config_path() {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!("Config file: {}", p.display()))
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Open Config Folder").clicked() {
                            if let Some(parent) = p.parent() {
                                execute_action(ActionKind::OpenFolder {
                                    path: parent.to_string_lossy().into_owned(),
                                });
                            }
                        }
                        if ui.button("Reload Hotkeys").clicked() {
                            self.engine.sync(self.cfg.hotkeys.clone(), self.cfg.paused);
                            self.notify("Reloaded all hotkeys with Win32");
                        }
                        if ui.button("Reset Zoom (100%)").clicked() {
                            self.cfg.zoom = 1.0;
                            ui.ctx().set_zoom_factor(1.0);
                            let _ = self.cfg.save();
                        }
                    });
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Quickey v1.0.0 · Built by")
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    ui.hyperlink_to(
                        egui::RichText::new("Aakarsh Goyal").size(11.0).color(TEXT_PRIMARY),
                        "https://aakarshgoyal.in",
                    );
                });
            });
    }

    fn render_editor_modal(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.editor.take() else {
            return;
        };
        let mut keep_open = true;
        let mut save_clicked = false;

        egui::Window::new(if ed.editing_id.is_some() {
            "Edit Hotkey"
        } else {
            "New Hotkey"
        })
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(480.0, 420.0))
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("Name").size(11.5).color(TEXT_MUTED));
            ui.add(
                egui::TextEdit::singleline(&mut ed.name)
                    .hint_text("e.g., Open VS Code")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);

            ui.label(egui::RichText::new("Shortcut").size(11.5).color(TEXT_MUTED));
            ui.horizontal(|ui| {
                let lbl = if ed.recording {
                    "Press any key combination...".to_string()
                } else if ed.vk == 0 {
                    "Click Record".to_string()
                } else {
                    format_hotkey(ed.modifiers, ed.vk)
                };
                let rec_btn = egui::Button::new(
                    egui::RichText::new(lbl)
                        .family(egui::FontFamily::Monospace)
                        .strong()
                        .color(if ed.recording { WARN } else { ACCENT_BRIGHT }),
                )
                .fill(BG_ELEVATED)
                .stroke(egui::Stroke::new(
                    1.0,
                    if ed.recording { WARN } else { ACCENT },
                ))
                .min_size(egui::vec2(260.0, 30.0));
                if ui.add(rec_btn).clicked() {
                    ed.recording = !ed.recording;
                }
                if ed.recording {
                    ui.label(egui::RichText::new("Esc to cancel").size(10.5).color(TEXT_MUTED));
                }
            });

            if ed.vk != 0 {
                let combo = format_hotkey(ed.modifiers, ed.vk);
                if let Some(dup) = self.cfg.hotkeys.iter().find(|h| {
                    Some(h.id) != ed.editing_id && h.hotkey_label.eq_ignore_ascii_case(&combo)
                }) {
                    ui.label(
                        egui::RichText::new(format!(
                            "Duplicate: Already assigned to \"{}\"",
                            dup.name
                        ))
                        .size(10.5)
                        .color(DANGER),
                    );
                } else if let Some(os) = find_os_conflict(&combo) {
                    ui.label(
                        egui::RichText::new(format!(
                            "Warning: Overlaps Windows shortcut ({})",
                            os.description
                        ))
                        .size(10.5)
                        .color(WARN),
                    );
                }
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Category:").size(11.5).color(TEXT_MUTED));
                egui::ComboBox::from_id_salt("cat_combo")
                    .selected_text(ed.category.label())
                    .show_ui(ui, |ui| {
                        for c in Category::ALL {
                            ui.selectable_value(&mut ed.category, c.clone(), c.label());
                        }
                    });
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Action:").size(11.5).color(TEXT_MUTED));
                let cur_lbl = match ed.action_type {
                    ActionTypeChoice::App => "Launch / Focus App",
                    ActionTypeChoice::Url => "Open Website",
                    ActionTypeChoice::Folder => "Open Folder / File",
                    ActionTypeChoice::Command => "Run PowerShell",
                    ActionTypeChoice::Snippet => "Paste Text Snippet",
                    ActionTypeChoice::System => "System Action",
                };
                egui::ComboBox::from_id_salt("act_combo")
                    .selected_text(cur_lbl)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::App, "Launch / Focus App");
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::Url, "Open Website");
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::Folder, "Open Folder / File");
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::Command, "Run PowerShell");
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::Snippet, "Paste Text Snippet");
                        ui.selectable_value(&mut ed.action_type, ActionTypeChoice::System, "System Action");
                    });
            });
            ui.add_space(8.0);

            match ed.action_type {
                ActionTypeChoice::App => {
                    ui.label(egui::RichText::new("Quick presets").size(10.5).color(TEXT_MUTED));
                    ui.horizontal_wrapped(|ui| {
                        for (lbl, exe) in [
                            ("Terminal", "wt.exe"),
                            ("VS Code", "code.exe"),
                            ("Explorer", "explorer.exe"),
                            ("Chrome", "chrome.exe"),
                            ("Notepad", "notepad.exe"),
                            ("PushPull", "E:\\Projects\\built-apps\\PushPull.exe"),
                        ] {
                            if ui.small_button(lbl).clicked() {
                                ed.app_path = exe.to_string();
                                if ed.name.trim().is_empty() {
                                    ed.name = lbl.to_string();
                                }
                            }
                        }
                    });
                    ui.label(egui::RichText::new("Executable path or name").size(11.0).color(TEXT_MUTED));
                    ui.add(
                        egui::TextEdit::singleline(&mut ed.app_path)
                            .hint_text("e.g., code.exe or C:\\Program Files\\...\\app.exe")
                            .desired_width(f32::INFINITY),
                    );
                    ui.label(egui::RichText::new("Optional arguments").size(11.0).color(TEXT_MUTED));
                    ui.add(egui::TextEdit::singleline(&mut ed.app_args).desired_width(f32::INFINITY));
                    ui.checkbox(&mut ed.app_focus, "Focus existing window if already running");
                }
                ActionTypeChoice::Url => {
                    ui.label(egui::RichText::new("Website URL").size(11.0).color(TEXT_MUTED));
                    ui.add(egui::TextEdit::singleline(&mut ed.url).desired_width(f32::INFINITY));
                }
                ActionTypeChoice::Folder => {
                    ui.label(egui::RichText::new("Folder or file path").size(11.0).color(TEXT_MUTED));
                    ui.add(egui::TextEdit::singleline(&mut ed.folder_path).desired_width(f32::INFINITY));
                }
                ActionTypeChoice::Command => {
                    ui.label(egui::RichText::new("PowerShell command").size(11.0).color(TEXT_MUTED));
                    ui.add(
                        egui::TextEdit::multiline(&mut ed.command)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    ui.checkbox(&mut ed.cmd_hidden, "Run silently (no console window flash)");
                }
                ActionTypeChoice::Snippet => {
                    ui.label(egui::RichText::new("Text to copy & paste instantly").size(11.0).color(TEXT_MUTED));
                    ui.add(
                        egui::TextEdit::multiline(&mut ed.snippet)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
                }
                ActionTypeChoice::System => {
                    egui::ComboBox::from_id_salt("sys_combo")
                        .selected_text(ed.sys_kind.label())
                        .show_ui(ui, |ui| {
                            for k in SystemActionKind::ALL {
                                ui.selectable_value(&mut ed.sys_kind, k.clone(), k.label());
                            }
                        });
                }
            }

            if let Some(ref err) = ed.error {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(err).size(11.0).color(DANGER));
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Save Hotkey")
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(ACCENT),
                        )
                        .clicked()
                    {
                        save_clicked = true;
                    }
                    if ui.button("Cancel").clicked() {
                        keep_open = false;
                    }
                });
            });
        });

        if save_clicked {
            if ed.vk == 0 {
                ed.error = Some("Please record a shortcut key first.".into());
            } else if ed.name.trim().is_empty() {
                ed.error = Some("Please enter a name for this hotkey.".into());
            } else {
                match ed.build_action() {
                    Ok(action) => {
                        let label = format_hotkey(ed.modifiers, ed.vk);
                        if let Some(id) = ed.editing_id {
                            if let Some(h) = self.cfg.hotkeys.iter_mut().find(|x| x.id == id) {
                                h.name = ed.name.trim().to_string();
                                h.hotkey_label = label;
                                h.modifiers = ed.modifiers;
                                h.vk = ed.vk;
                                h.category = ed.category.clone();
                                h.enabled = ed.enabled;
                                h.action = action;
                                h.notes = ed.notes.clone();
                            }
                        } else {
                            let id = self.cfg.next_id;
                            self.cfg.next_id += 1;
                            self.cfg.hotkeys.push(HotkeyEntry {
                                id,
                                name: ed.name.trim().to_string(),
                                hotkey_label: label,
                                modifiers: ed.modifiers,
                                vk: ed.vk,
                                category: ed.category.clone(),
                                enabled: ed.enabled,
                                action,
                                notes: ed.notes.clone(),
                                hit_count: 0,
                                last_used_ts: None,
                            });
                        }
                        self.sync_and_save();
                        self.notify("Saved & registered hotkey");
                        keep_open = false;
                    }
                    Err(e) => {
                        ed.error = Some(e);
                    }
                }
            }
        }

        if keep_open {
            self.editor = Some(ed);
        }
    }
}

fn egui_key_to_vk(key: egui::Key) -> Option<u32> {
    use egui::Key;
    Some(match key {
        Key::A => 0x41, Key::B => 0x42, Key::C => 0x43, Key::D => 0x44, Key::E => 0x45,
        Key::F => 0x46, Key::G => 0x47, Key::H => 0x48, Key::I => 0x49, Key::J => 0x4A,
        Key::K => 0x4B, Key::L => 0x4C, Key::M => 0x4D, Key::N => 0x4E, Key::O => 0x4F,
        Key::P => 0x50, Key::Q => 0x51, Key::R => 0x52, Key::S => 0x53, Key::T => 0x54,
        Key::U => 0x55, Key::V => 0x56, Key::W => 0x57, Key::X => 0x58, Key::Y => 0x59,
        Key::Z => 0x5A,
        Key::Num0 => 0x30, Key::Num1 => 0x31, Key::Num2 => 0x32, Key::Num3 => 0x33,
        Key::Num4 => 0x34, Key::Num5 => 0x35, Key::Num6 => 0x36, Key::Num7 => 0x37,
        Key::Num8 => 0x38, Key::Num9 => 0x39,
        Key::F1 => 0x70, Key::F2 => 0x71, Key::F3 => 0x72, Key::F4 => 0x73,
        Key::F5 => 0x74, Key::F6 => 0x75, Key::F7 => 0x76, Key::F8 => 0x77,
        Key::F9 => 0x78, Key::F10 => 0x79, Key::F11 => 0x7A, Key::F12 => 0x7B,
        Key::Space => 0x20, Key::Enter => 0x0D, Key::Tab => 0x09, Key::Backspace => 0x08,
        Key::Insert => 0x2D, Key::Delete => 0x2E, Key::Home => 0x24, Key::End => 0x23,
        Key::PageUp => 0x21, Key::PageDown => 0x22,
        Key::ArrowLeft => 0x25, Key::ArrowUp => 0x26, Key::ArrowRight => 0x27, Key::ArrowDown => 0x28,
        Key::Semicolon => 0xBA, Key::Equals => 0xBB, Key::Comma => 0xBC, Key::Minus => 0xBD,
        Key::Period => 0xBE, Key::Slash => 0xBF, Key::Backtick => 0xC0,
        Key::OpenBracket => 0xDB, Key::Backslash => 0xDC, Key::CloseBracket => 0xDD, Key::Quote => 0xDE,
        _ => return None,
    })
}
