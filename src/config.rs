use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Category {
    Apps,
    Web,
    Folders,
    Dev,
    Snippets,
    System,
}

impl Category {
    pub const ALL: &'static [Category] = &[
        Category::Apps,
        Category::Web,
        Category::Folders,
        Category::Dev,
        Category::Snippets,
        Category::System,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Category::Apps => "Apps",
            Category::Web => "Web",
            Category::Folders => "Folders",
            Category::Dev => "Dev",
            Category::Snippets => "Snippets",
            Category::System => "System",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SystemActionKind {
    LockScreen,
    MuteToggle,
    VolumeUp,
    VolumeDown,
    MediaPlayPause,
    MediaNext,
    MediaPrev,
    TaskManager,
    WindowsSettings,
    EmptyRecycleBin,
    OpenEmojiPicker,
    ShowDesktop,
    CloseWindow,
}

impl SystemActionKind {
    pub const ALL: &'static [SystemActionKind] = &[
        SystemActionKind::LockScreen,
        SystemActionKind::MuteToggle,
        SystemActionKind::VolumeUp,
        SystemActionKind::VolumeDown,
        SystemActionKind::MediaPlayPause,
        SystemActionKind::MediaNext,
        SystemActionKind::MediaPrev,
        SystemActionKind::TaskManager,
        SystemActionKind::WindowsSettings,
        SystemActionKind::EmptyRecycleBin,
        SystemActionKind::ShowDesktop,
        SystemActionKind::CloseWindow,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SystemActionKind::LockScreen => "Lock PC",
            SystemActionKind::MuteToggle => "Mute / Unmute Audio",
            SystemActionKind::VolumeUp => "Volume Up",
            SystemActionKind::VolumeDown => "Volume Down",
            SystemActionKind::MediaPlayPause => "Media Play / Pause",
            SystemActionKind::MediaNext => "Media Next Track",
            SystemActionKind::MediaPrev => "Media Previous Track",
            SystemActionKind::TaskManager => "Open Task Manager",
            SystemActionKind::WindowsSettings => "Open Windows Settings",
            SystemActionKind::EmptyRecycleBin => "Empty Recycle Bin",
            SystemActionKind::OpenEmojiPicker => "Emoji Picker",
            SystemActionKind::ShowDesktop => "Show Desktop",
            SystemActionKind::CloseWindow => "Close Active Window",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionKind {
    LaunchApp {
        path: String,
        #[serde(default)]
        args: String,
        #[serde(default = "default_true")]
        focus_existing: bool,
    },
    OpenUrl {
        url: String,
    },
    OpenFolder {
        path: String,
    },
    RunCommand {
        command: String,
        #[serde(default = "default_true")]
        hidden: bool,
    },
    PasteSnippet {
        text: String,
    },
    SystemAction {
        kind: SystemActionKind,
    },
}

fn default_true() -> bool {
    true
}

impl ActionKind {
    pub fn kind_label(&self) -> &'static str {
        match self {
            ActionKind::LaunchApp { .. } => "App",
            ActionKind::OpenUrl { .. } => "URL",
            ActionKind::OpenFolder { .. } => "Folder",
            ActionKind::RunCommand { .. } => "Command",
            ActionKind::PasteSnippet { .. } => "Snippet",
            ActionKind::SystemAction { .. } => "System",
        }
    }

    pub fn summary(&self) -> String {
        match self {
            ActionKind::LaunchApp { path, focus_existing, .. } => {
                let name = Path::new(path)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.clone());
                if *focus_existing {
                    format!("Focus/Launch {name}")
                } else {
                    format!("Launch {name}")
                }
            }
            ActionKind::OpenUrl { url } => url.clone(),
            ActionKind::OpenFolder { path } => path.clone(),
            ActionKind::RunCommand { command, .. } => command.clone(),
            ActionKind::PasteSnippet { text } => {
                let one_line = text.replace('\n', " ");
                if one_line.len() > 48 {
                    format!("{}...", &one_line[..48])
                } else {
                    one_line
                }
            }
            ActionKind::SystemAction { kind } => kind.label().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyEntry {
    pub id: u32,
    pub name: String,
    pub hotkey_label: String,
    pub modifiers: u32, // Win32 MOD_ALT=1, MOD_CONTROL=2, MOD_SHIFT=4, MOD_WIN=8
    pub vk: u32,        // Win32 virtual key code
    pub category: Category,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub action: ActionKind,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub hit_count: u64,
    #[serde(default)]
    pub last_used_ts: Option<u64>,
}

// Win32 modifier constants
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;

pub fn format_hotkey(modifiers: u32, vk: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    if modifiers & MOD_CONTROL != 0 {
        parts.push("Ctrl".into());
    }
    if modifiers & MOD_ALT != 0 {
        parts.push("Alt".into());
    }
    if modifiers & MOD_SHIFT != 0 {
        parts.push("Shift".into());
    }
    if modifiers & MOD_WIN != 0 {
        parts.push("Win".into());
    }
    parts.push(vk_to_name(vk));
    parts.join("+")
}

pub fn vk_to_name(vk: u32) -> String {
    match vk {
        0x08 => "Backspace".into(),
        0x09 => "Tab".into(),
        0x0D => "Enter".into(),
        0x1B => "Esc".into(),
        0x20 => "Space".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        _ => format!("VK_{vk:02X}"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub next_id: u32,
    pub hotkeys: Vec<HotkeyEntry>,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "default_true_cfg")]
    pub close_to_tray: bool,
    #[serde(default = "default_zoom")]
    pub zoom: f32,
    #[serde(default)]
    pub window_width: Option<f32>,
    #[serde(default)]
    pub window_height: Option<f32>,
    #[serde(default)]
    pub window_x: Option<f32>,
    #[serde(default)]
    pub window_y: Option<f32>,
    #[serde(default)]
    pub window_maximized: bool,
}

fn default_zoom() -> f32 {
    1.0
}

fn default_true_cfg() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut id = 1u32;
        let mut mk = |name: &str, m: u32, vk: u32, cat: Category, action: ActionKind, notes: &str| {
            let entry = HotkeyEntry {
                id,
                name: name.into(),
                hotkey_label: format_hotkey(m, vk),
                modifiers: m,
                vk,
                category: cat,
                enabled: true,
                action,
                notes: notes.into(),
                hit_count: 0,
                last_used_ts: None,
            };
            id += 1;
            entry
        };

        let hotkeys = vec![
            mk(
                "Terminal (PowerShell)",
                MOD_CONTROL | MOD_ALT,
                0x54, // T
                Category::Dev,
                ActionKind::LaunchApp {
                    path: "wt.exe".into(),
                    args: String::new(),
                    focus_existing: true,
                },
                "Focus Windows Terminal or launch it",
            ),
            mk(
                "Projects Folder",
                MOD_CONTROL | MOD_ALT,
                0x50, // P
                Category::Folders,
                ActionKind::OpenFolder {
                    path: "E:\\Projects".into(),
                },
                "Open E:\\Projects in Explorer",
            ),
            mk(
                "GitHub Dashboard",
                MOD_CONTROL | MOD_ALT,
                0x47, // G
                Category::Web,
                ActionKind::OpenUrl {
                    url: "https://github.com".into(),
                },
                "Open GitHub in default browser",
            ),
            mk(
                "PushPull",
                MOD_CONTROL | MOD_ALT,
                0x4B, // K
                Category::Dev,
                ActionKind::LaunchApp {
                    path: "E:\\Projects\\built-apps\\PushPull.exe".into(),
                    args: String::new(),
                    focus_existing: true,
                },
                "Focus or launch PushPull Git client",
            ),
            mk(
                "Audio Mute Toggle",
                MOD_CONTROL | MOD_ALT,
                0x4D, // M
                Category::System,
                ActionKind::SystemAction {
                    kind: SystemActionKind::MuteToggle,
                },
                "Quickly mute or unmute system audio",
            ),
            mk(
                "Downloads Folder",
                MOD_CONTROL | MOD_ALT,
                0x44, // D
                Category::Folders,
                ActionKind::OpenFolder {
                    path: dirs::download_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "C:\\Users".into()),
                },
                "Open Downloads folder",
            ),
        ];

        Self {
            next_id: id,
            hotkeys,
            paused: false,
            start_with_windows: false,
            start_minimized: false,
            close_to_tray: true,
            zoom: 1.0,
            window_width: None,
            window_height: None,
            window_x: None,
            window_y: None,
            window_maximized: false,
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("quickey").join("config.json"))
}

impl AppConfig {
    pub fn load() -> Self {
        let Some(p) = config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(&p) else {
            let def = Self::default();
            let _ = def.save();
            return def;
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(p) = config_path() else {
            return Err("Config directory unavailable".into());
        };
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = p.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        if p.exists() {
            let _ = fs::remove_file(&p);
        }
        fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hotkeys_consistently() {
        assert_eq!(format_hotkey(MOD_CONTROL | MOD_ALT, 0x54), "Ctrl+Alt+T");
        assert_eq!(format_hotkey(MOD_WIN | MOD_SHIFT, 0x53), "Shift+Win+S");
        assert_eq!(format_hotkey(MOD_CONTROL, 0x70), "Ctrl+F1");
    }

    #[test]
    fn default_config_has_unique_ids() {
        let cfg = AppConfig::default();
        let mut seen = std::collections::HashSet::new();
        for h in &cfg.hotkeys {
            assert!(seen.insert(h.id));
        }
    }
}
