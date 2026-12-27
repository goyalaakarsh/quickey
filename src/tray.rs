use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Show,
    TogglePause,
    Reload,
    Quit,
}

pub struct AppTray {
    _tray: TrayIcon,
    id_show: tray_icon::menu::MenuId,
    id_pause: tray_icon::menu::MenuId,
    id_reload: tray_icon::menu::MenuId,
    id_quit: tray_icon::menu::MenuId,
}

impl AppTray {
    pub fn new() -> Option<Self> {
        let menu = Menu::new();
        let show = MenuItem::new("Show Quickey", true, None);
        let pause = MenuItem::new("Pause / Resume All Hotkeys", true, None);
        let reload = MenuItem::new("Reload Hotkeys", true, None);
        let quit = MenuItem::new("Quit Quickey", true, None);

        let id_show = show.id().clone();
        let id_pause = pause.id().clone();
        let id_reload = reload.id().clone();
        let id_quit = quit.id().clone();

        let _ = menu.append(&show);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&pause);
        let _ = menu.append(&reload);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit);

        let icon = load_icon().ok()?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Quickey Global Hotkeys")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            _tray: tray,
            id_show,
            id_pause,
            id_reload,
            id_quit,
        })
    }

    pub fn poll(&self) -> Option<TrayAction> {
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.id_show {
                return Some(TrayAction::Show);
            } else if event.id == self.id_pause {
                return Some(TrayAction::TogglePause);
            } else if event.id == self.id_reload {
                return Some(TrayAction::Reload);
            } else if event.id == self.id_quit {
                return Some(TrayAction::Quit);
            }
        }
        if let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if matches!(ev, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }) {
                return Some(TrayAction::Show);
            }
        }
        None
    }
}

fn load_icon() -> Result<Icon, String> {
    let bytes = include_bytes!("../assets/icon.ico");
    Icon::from_path("assets/icon.ico", None)
        .or_else(|_| Icon::from_rgba(decode_fallback(bytes), 32, 32))
        .map_err(|e| format!("{e}"))
}

fn decode_fallback(_bytes: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32u32 {
        for x in 0..32u32 {
            let border = x < 2 || x >= 30 || y < 2 || y >= 30;
            if border {
                rgba.extend_from_slice(&[5, 168, 100, 255]);
            } else {
                rgba.extend_from_slice(&[15, 16, 15, 255]);
            }
        }
    }
    rgba
}
