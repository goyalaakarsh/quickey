use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Show,
    TogglePause,
    Reload,
    Quit,
}

pub struct AppTray {
    _tray: TrayIcon,
    status_item: MenuItem,
    pause_item: CheckMenuItem,
    id_show: tray_icon::menu::MenuId,
    id_pause: tray_icon::menu::MenuId,
    id_reload: tray_icon::menu::MenuId,
    id_quit: tray_icon::menu::MenuId,
}

impl AppTray {
    pub fn new(initial_active: usize, initial_paused: bool) -> Option<Self> {
        let menu = Menu::new();
        let status_text = if initial_paused {
            "Quickey (Paused)".to_string()
        } else {
            format!("Quickey ({initial_active} active)")
        };
        let status_item = MenuItem::new(status_text, false, None);
        let show = MenuItem::new("Open Quickey", true, None);
        let pause_item = CheckMenuItem::new("Pause All Hotkeys", true, initial_paused, None);
        let reload = MenuItem::new("Reload Hotkeys", true, None);
        let quit = MenuItem::new("Quit Quickey", true, None);

        let id_show = show.id().clone();
        let id_pause = pause_item.id().clone();
        let id_reload = reload.id().clone();
        let id_quit = quit.id().clone();

        let _ = menu.append(&status_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&show);
        let _ = menu.append(&pause_item);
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
            status_item,
            pause_item,
            id_show,
            id_pause,
            id_reload,
            id_quit,
        })
    }

    pub fn update_state(&self, active_count: usize, paused: bool) {
        self.pause_item.set_checked(paused);
        let text = if paused {
            "Quickey (Paused)".to_string()
        } else {
            format!("Quickey ({active_count} active)")
        };
        self.status_item.set_text(text);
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
            if matches!(
                ev,
                TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    ..
                } | TrayIconEvent::DoubleClick { .. }
            ) {
                return Some(TrayAction::Show);
            }
        }
        None
    }
}

fn load_icon() -> Result<Icon, String> {
    let png_bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(png_bytes)
        .map_err(|e| format!("decode icon.png: {e}"))?
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).map_err(|e| format!("tray icon: {e}"))
}
